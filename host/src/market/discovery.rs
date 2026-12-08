//! Discovery for remote connector sign-in: whether a server wants it, and where it happens
//! (protected resource metadata, RFC 9728; authorization server metadata, RFC 8414 / `OpenID`).
//! Every endpoint a server names goes through the egress policy (`crate::egress::derived`).

use crate::egress::Policy;
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::time::Duration;

pub(super) const TIMEOUT: Duration = Duration::from_secs(20);
/// Largest OAuth metadata or token answer read.
pub(super) const MAX_METADATA: usize = 1024 * 1024;

async fn get_json(policy: Policy, url: &str) -> Result<Value> {
    let res = crate::egress::client(policy, url)
        .await?
        .get(url)
        .header("accept", "application/json")
        .timeout(TIMEOUT)
        .send()
        .await?;
    if !res.status().is_success() {
        bail!("{url} answered {}", res.status());
    }
    crate::egress::json(res, MAX_METADATA).await
}

/// `true` when the server wants sign-in: an unauthenticated `initialize` gets 401, or the server
/// lets `initialize` through, refuses only tool calls, and says so in its resource metadata.
/// `policy` is what the connector's own URL may reach (`Connector::egress`).
pub(super) async fn required(policy: Policy, url: &str, headers: &std::collections::BTreeMap<String, String>) -> bool {
    let Ok(http) = crate::egress::client(policy, url).await else { return false };
    let mut req = http
        .post(url)
        .header("accept", "application/json, text/event-stream")
        .json(&json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
            "protocolVersion": crate::mcp::PROTOCOL_VERSION, "capabilities": {},
            "clientInfo": {"name": "codync", "version": env!("CARGO_PKG_VERSION")},
        }}))
        .timeout(TIMEOUT);
    for (k, v) in headers {
        req = req.header(k, v);
    }
    let Ok(res) = req.send().await else { return false };
    if res.status() == reqwest::StatusCode::UNAUTHORIZED {
        // OpenBot triage-19923: a server that takes a key and advertises no sign-in only refused the key; asking
        // for sign-in on top would offer a button that cannot help. Only a header the person set counts.
        return !super::verify::set_up_with_a_key(headers.keys()) || advertises_sign_in(policy, url).await;
    }
    if res.status().is_success() {
        // Headers the user gave (an API key) are their way in; don't ask for sign-in on top.
        return headers.is_empty()
            && resource_metadata(policy, url).await["authorization_servers"].as_array().is_some_and(|a| !a.is_empty());
    }
    if !matches!(res.status().as_u16(), 400 | 404 | 405) {
        return false;
    }
    // Not streamable HTTP: ask the older SSE endpoint instead (the stream is dropped unread).
    let mut req = http.get(url).header("accept", "text/event-stream").timeout(TIMEOUT);
    for (k, v) in headers {
        req = req.header(k, v);
    }
    let refused = req.send().await.is_ok_and(|r| r.status() == reqwest::StatusCode::UNAUTHORIZED);
    refused && (!super::verify::set_up_with_a_key(headers.keys()) || advertises_sign_in(policy, url).await)
}

/// Whether the server publishes a sign-in endpoint anywhere OpenBot looks for one (`signInMetadata`): its own
/// resource metadata, the origin's resource metadata, the origin's authorization server metadata, or `OpenID`.
pub(super) async fn advertises_sign_in(policy: Policy, url: &str) -> bool {
    if resource_metadata(policy, url).await["authorization_servers"].as_array().is_some_and(|a| !a.is_empty()) {
        return true;
    }
    let Ok((origin, _)) = split(url) else { return false };
    let policy = crate::egress::derived(policy, url).await;
    for path in [
        "/.well-known/oauth-protected-resource",
        "/.well-known/oauth-authorization-server",
        "/.well-known/openid-configuration",
    ] {
        if get_json(policy, &format!("{origin}{path}")).await.is_ok() {
            return true;
        }
    }
    false
}

/// `resource_metadata="…"` from a `WWW-Authenticate: Bearer …` header.
fn resource_metadata_hint(header: &str) -> Option<String> {
    let (_, rest) = header.split_once("resource_metadata=")?;
    let rest = rest.trim_start_matches('"');
    let end = rest.find(['"', ',', ' ']).unwrap_or(rest.len());
    Some(rest[..end].to_owned()).filter(|s| s.starts_with("https://") || s.starts_with("http://"))
}

/// `https://a.b/x/y` → (`https://a.b`, `/x/y`), without a trailing `/`.
pub(super) fn split(url: &str) -> Result<(String, String)> {
    let u = reqwest::Url::parse(url)?;
    let path = u.path().trim_end_matches('/').to_owned();
    Ok((u.origin().ascii_serialization(), path))
}

/// The protected resource metadata (RFC 9728): which authorization server, which scopes.
pub(super) async fn resource_metadata(policy: Policy, url: &str) -> Value {
    let Ok(http) = crate::egress::client(policy, url).await else { return Value::Null };
    let hint = http
        .post(url)
        .header("accept", "application/json, text/event-stream")
        .json(&json!({"jsonrpc": "2.0", "id": 0, "method": "ping"}))
        .timeout(TIMEOUT)
        .send()
        .await
        .ok()
        .and_then(|r| r.headers().get("www-authenticate")?.to_str().ok().and_then(resource_metadata_hint));
    let mut tries: Vec<String> = hint.into_iter().collect();
    if let Ok((origin, path)) = split(url) {
        tries.push(format!("{origin}/.well-known/oauth-protected-resource{path}"));
        tries.push(format!("{origin}/.well-known/oauth-protected-resource"));
    }
    let policy = crate::egress::derived(policy, url).await;
    for t in tries {
        if let Ok(v) = get_json(policy, &t).await {
            return v;
        }
    }
    Value::Null
}

/// The authorization server metadata (RFC 8414, then `OpenID` discovery).
pub(super) async fn server_metadata(policy: Policy, issuer: &str) -> Result<Value> {
    let (origin, path) = split(issuer)?;
    for t in [
        format!("{origin}/.well-known/oauth-authorization-server{path}"),
        format!("{origin}/.well-known/openid-configuration{path}"),
        format!("{issuer}/.well-known/openid-configuration"),
    ] {
        if let Ok(v) = get_json(policy, &t).await
            && v["authorization_endpoint"].is_string()
        {
            return Ok(v);
        }
    }
    bail!("{origin} doesn't describe how to sign in")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_resource_metadata_hint() {
        let h = r#"Bearer error="invalid_token", resource_metadata="https://mcp.example.com/.well-known/oauth-protected-resource""#;
        assert_eq!(
            resource_metadata_hint(h).as_deref(),
            Some("https://mcp.example.com/.well-known/oauth-protected-resource")
        );
        assert_eq!(resource_metadata_hint("Bearer realm=\"x\""), None);
        assert_eq!(resource_metadata_hint("Bearer resource_metadata=\"javascript:x\""), None);
    }

    #[test]
    fn splits_origin_and_path() {
        assert_eq!(split("https://mcp.linear.app/mcp/").unwrap(), ("https://mcp.linear.app".into(), "/mcp".into()));
        assert_eq!(split("https://a.b").unwrap(), ("https://a.b".into(), String::new()));
    }

    /// Serves `initialize` with `status`, and protected resource metadata when `metadata`.
    async fn server(status: u16, metadata: bool) -> String {
        use axum::{Json, Router, http::StatusCode, routing};
        let code = StatusCode::from_u16(status).unwrap();
        let mut router = Router::new().route("/mcp", routing::post(move || async move { (code, Json(json!({}))) }));
        if metadata {
            router = router.route(
                "/.well-known/oauth-protected-resource",
                routing::get(|| async { Json(json!({"authorization_servers": ["https://auth.example"]})) }),
            );
        }
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/mcp", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
        url
    }

    #[tokio::test]
    async fn a_key_only_server_is_not_asked_to_sign_in() {
        // OpenBot triage-19923: with the person's own key set, a 401 is the key talking; only a server that
        // publishes a sign-in endpoint gets the sign-in offer on top.
        let key = std::collections::BTreeMap::from([("Authorization".to_owned(), "Bearer k".to_owned())]);
        assert!(!required(Policy::UserChosen, &server(401, false).await, &key).await);
        assert!(required(Policy::UserChosen, &server(401, true).await, &key).await);
        assert!(required(Policy::UserChosen, &server(401, false).await, &std::collections::BTreeMap::new()).await);
    }

    #[tokio::test]
    async fn sign_in_is_required_when_the_server_asks_for_it() {
        let none = std::collections::BTreeMap::new();
        assert!(required(Policy::UserChosen, &server(401, false).await, &none).await);
        assert!(!required(Policy::UserChosen, &server(200, false).await, &none).await);
        // Lets `initialize` through, refuses tool calls, and publishes its metadata.
        let lazy = server(200, true).await;
        assert!(required(Policy::UserChosen, &lazy, &none).await);
        let key = std::collections::BTreeMap::from([("x-api-key".to_owned(), "k".to_owned())]);
        assert!(!required(Policy::UserChosen, &lazy, &key).await);
    }
}
