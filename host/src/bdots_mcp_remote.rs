#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/mcpRemote.ts`
//! (Apache 2.0): an app's own MCP server — the sign-in discovery (WWW-Authenticate parameters, the
//! well-known addresses, scopes), the token answers, the JSON or SSE JSON-RPC reply, and the tool
//! pages. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The MCP protocol version this speaks.
pub const PROTOCOL_VERSION: &str = "2025-06-18";

/// A call's time limit.
pub const CALL_TIMEOUT_MS: u64 = 30_000;

/// A tool's own time limit.
pub const TOOL_TIMEOUT_MS: u64 = 3 * 60_000;

/// How long a clock may be off before an expiry counts as passed.
pub const EXPIRY_SKEW_MS: u64 = 60_000;

/// The most of an answer that is kept.
pub const ANSWER_MAX_CHARS: usize = 4_000_000;

/// Pages of `tools/list` read at most.
pub const TOOL_PAGES_MAX: usize = 10;

/// The `Well-known` paths a protected resource's metadata may live at.
pub const RESOURCE_WELL_KNOWN: &str = "/.well-known/oauth-protected-resource";

/// The authorization server's well-known suffixes.
pub const ISSUER_WELL_KNOWN: [&str; 4] = [
    "/.well-known/oauth-authorization-server",
    "/.well-known/openid-configuration",
    "openid-configuration",
    "oauth-authorization-server",
];

/// The `name="value"` parameters of a `WWW-Authenticate` header.
pub fn challenge_params(header: &str) -> Value {
    let mut out = serde_json::Map::new();
    let bytes = header.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        // a parameter is `name="value"`; skip anything else
        let start = at;
        while at < bytes.len() && (bytes[at].is_ascii_alphanumeric() || bytes[at] == b'_' || bytes[at] == b'-') {
            at += 1;
        }
        if at == start || bytes.get(at) != Some(&b'=') || bytes.get(at + 1) != Some(&b'"') {
            at = at.max(start) + 1;
            continue;
        }
        let name = header[start..at].to_lowercase();
        at += 2;
        let value_start = at;
        while at < bytes.len() && bytes[at] != b'"' {
            at += 1;
        }
        out.insert(name, Value::String(header[value_start..at].to_owned()));
        at += 1;
    }
    Value::Object(out)
}

/// The address without its trailing slash and query, for building well-known URLs over it.
fn origin_and_path(url: &str) -> Option<(String, String)> {
    let scheme_end = url.find("://")?;
    let scheme = &url[..scheme_end];
    let rest = &url[scheme_end + 3..];
    let host_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let origin = format!("{scheme}://{}", &rest[..host_end]);
    let path = &rest[host_end..];
    let path = path.split(['?', '#']).next().unwrap_or("");
    let trimmed = if path.len() > 1 { path.trim_end_matches('/') } else { path };
    Some((origin, trimmed.to_owned()))
}

/// Where a server's own description of its sign-in may be, most specific first.
pub fn resource_metadata_urls(url: &str, named: Option<&str>) -> Vec<String> {
    let Some((origin, path)) = origin_and_path(url) else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    let mut push = |value: String| {
        if !value.is_empty() && !out.contains(&value) {
            out.push(value);
        }
    };
    if let Some(named) = named {
        push(named.to_owned());
    }
    push(format!("{origin}{RESOURCE_WELL_KNOWN}{path}"));
    push(format!("{origin}{RESOURCE_WELL_KNOWN}"));
    out
}

/// Where an authorization server's metadata may be (RFC 8414 and OpenID's two spellings).
pub fn issuer_metadata_urls(issuer: &str) -> Vec<String> {
    let Some((origin, path)) = origin_and_path(issuer) else {
        return Vec::new();
    };
    let base = format!("{origin}{path}");
    let mut out: Vec<String> = Vec::new();
    let mut push = |value: String| {
        if !out.contains(&value) {
            out.push(value);
        }
    };
    push(format!("{origin}{}{path}", ISSUER_WELL_KNOWN[0]));
    push(format!("{origin}{}{path}", ISSUER_WELL_KNOWN[1]));
    push(format!("{base}/{}", ISSUER_WELL_KNOWN[2]));
    push(format!("{base}/{}", ISSUER_WELL_KNOWN[3]));
    out
}

/// The non-empty strings of a JSON array.
pub fn strings_of(value: &Value) -> Vec<String> {
    value.as_array().map_or_else(Vec::new, |list| {
        list.iter().filter_map(Value::as_str).filter(|text| !text.is_empty()).map(str::to_owned).collect()
    })
}

/// Whether an address is https, or a loopback http one where that is allowed.
pub fn safe_url(raw: &str, loopback: bool) -> Result<String, &'static str> {
    let lower = raw.to_lowercase();
    if lower.starts_with("https://") {
        return Ok(raw.to_owned());
    }
    if loopback && lower.starts_with("http://") && is_loopback_url(raw) {
        return Ok(raw.to_owned());
    }
    if !lower.contains("://") {
        return Err("not an address");
    }
    Err("not https")
}

/// Whether a URL points at this machine.
pub fn is_loopback_url(raw: &str) -> bool {
    let lower = raw.to_lowercase();
    let Some(host_start) = lower.find("://") else {
        return false;
    };
    let host = &lower[host_start + 3..];
    let host = host.split(['/', '?', '#']).next().unwrap_or("");
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = if host.starts_with('[') {
        match host.find(']') {
            Some(end) => &host[..=end],
            None => host,
        }
    } else {
        host.split(':').next().unwrap_or(host)
    };
    matches!(host, "127.0.0.1" | "localhost" | "::1" | "[::1]")
}

/// The `data:` payloads of a server-sent-events body.
pub fn sse_payloads(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for line in body.split('\n') {
        let line = line.trim_end_matches('\r');
        if let Some(rest) = line.strip_prefix("data:") {
            if !current.is_empty() {
                current.push('\n');
            }
            current.push_str(rest.trim_start());
        } else if line.is_empty() && !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// The JSON-RPC message a reply body carries for `id` (JSON, or SSE where the content type says so).
pub fn rpc_answer(body: &str, content_type: Option<&str>, id: u64) -> Option<Value> {
    let truncated = if body.len() > ANSWER_MAX_CHARS * 2 { &body[..ANSWER_MAX_CHARS * 2] } else { body };
    if content_type.is_some_and(|kind| kind.to_lowercase().contains("text/event-stream")) {
        for payload in sse_payloads(truncated) {
            if let Ok(message) = serde_json::from_str::<Value>(&payload) {
                if message["id"].as_u64() == Some(id) {
                    return Some(message);
                }
            }
        }
        return None;
    }
    let message: Value = serde_json::from_str(truncated).ok()?;
    Some(message)
}

/// The access token, its refresh token, when it expires and whose it is.
pub fn tokens_of(answer: &Value, now: u64) -> Result<Value, &'static str> {
    let access = answer["access_token"].as_str().filter(|token| !token.is_empty()).ok_or("no access token")?;
    let mut out = json!({ "accessToken": access });
    if let Some(refresh) = answer["refresh_token"].as_str().filter(|token| !token.is_empty()) {
        out["refreshToken"] = Value::String(refresh.to_owned());
    }
    let expires_in = answer["expires_in"].as_f64().unwrap_or(0.0);
    if expires_in.is_finite() && expires_in > 0.0 {
        out["expiresAt"] = Value::from(now.saturating_add((expires_in * 1000.0) as u64));
    }
    if let Some(account) = answer["id_token"].as_str().and_then(account_of) {
        out["account"] = Value::String(account);
    }
    Ok(out)
}

/// Whether a token has expired (a minute of slack).
pub fn token_expired(expires_at: Option<u64>, now: u64) -> bool {
    expires_at.is_some_and(|expires| now.saturating_add(EXPIRY_SKEW_MS) >= expires)
}

/// The account an `id_token` names: its email, else its subject.
pub fn account_of(id_token: &str) -> Option<String> {
    let payload = id_token.split('.').nth(1)?;
    let bytes = base64url(payload)?;
    let claims: Value = serde_json::from_slice(&bytes).ok()?;
    claims["email"].as_str().or_else(|| claims["sub"].as_str()).filter(|text| !text.is_empty()).map(str::to_owned)
}

/// Base64url without padding, as a JWT's parts are written.
pub fn base64url(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits = 0u32;
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            b'=' => break,
            _ => return None,
        };
        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
        }
    }
    Some(out)
}

/// The client's auth method from what it registered and whether it got a secret.
pub fn auth_method(has_secret: bool, said: &str) -> &'static str {
    if !has_secret {
        return "none";
    }
    if said == "client_secret_basic" { "client_secret_basic" } else { "client_secret_post" }
}

/// The query parameters of an authorization request, in the order they are set.
pub fn authorize_params(
    client_id: &str,
    redirect_uri: &str,
    challenge: &str,
    state: &str,
    resource: &str,
    scopes: &[String],
) -> Vec<(String, String)> {
    let mut out = vec![
        ("response_type".to_owned(), "code".to_owned()),
        ("client_id".to_owned(), client_id.to_owned()),
        ("redirect_uri".to_owned(), redirect_uri.to_owned()),
        ("code_challenge".to_owned(), challenge.to_owned()),
        ("code_challenge_method".to_owned(), "S256".to_owned()),
        ("state".to_owned(), state.to_owned()),
        ("resource".to_owned(), resource.to_owned()),
    ];
    if !scopes.is_empty() {
        out.push(("scope".to_owned(), scopes.join(" ")));
    }
    out
}

/// The scopes to ask for: what the refusal named, else what the server lists, plus `offline_access` when offered.
pub fn asked_scopes(resource_scopes: &[String], server_scopes: &[String], refusal_scope: Option<&str>) -> Vec<String> {
    let mut scopes: Vec<String> = match refusal_scope {
        Some(scope) => scope.split_whitespace().filter(|part| !part.is_empty()).map(str::to_owned).collect(),
        None => resource_scopes.to_vec(),
    };
    if server_scopes.iter().any(|scope| scope == "offline_access")
        && !scopes.iter().any(|scope| scope == "offline_access")
    {
        scopes.push("offline_access".to_owned());
    }
    scopes
}

/// A `tools/list` page's tools (skipping entries with no name).
pub fn tools_of(page: &Value) -> Vec<Value> {
    page["tools"].as_array().map_or_else(Vec::new, |list| {
        list.iter()
            .filter(|tool| tool["name"].as_str().is_some_and(|name| !name.is_empty()))
            .map(|tool| {
                let mut out = json!({ "name": tool["name"].as_str().unwrap_or("") });
                if let Some(description) = tool["description"].as_str() {
                    out["description"] = Value::String(description.to_owned());
                }
                if tool["inputSchema"].is_object() {
                    out["inputSchema"] = tool["inputSchema"].clone();
                }
                out
            })
            .collect()
    })
}

/// The next page's cursor, if any.
pub fn next_cursor(page: &Value) -> Option<String> {
    page["nextCursor"].as_str().filter(|cursor| !cursor.is_empty()).map(str::to_owned)
}

/// A tool's answer as text: its text parts, else its structured content, cut at the limit.
pub fn tool_text(content: Option<&Value>, structured: Option<&Value>) -> String {
    let mut text = content.and_then(Value::as_array).map_or_else(String::new, |parts| {
        parts
            .iter()
            .filter(|part| part["type"].as_str() == Some("text"))
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n")
    });
    if text.is_empty() {
        if let Some(structured) = structured {
            text = structured.to_string();
        }
    }
    crate::bdots_agent_input::clip(&text, ANSWER_MAX_CHARS)
}

/// A server row for the card.
pub fn server_row(url: &str, tools: usize, signed_in: bool) -> Value {
    json!({
        "url": crate::bdots_agent_input::clip(url, 160),
        "tools": tools,
        "signedIn": signed_in,
        "https": url.to_lowercase().starts_with("https://"),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(servers: usize, tools: usize, signed_in: usize) -> Vec<(&'static str, String)> {
    vec![
        ("servers", count_label(servers)),
        ("tools", count_label(tools)),
        ("signedIn", count_label(signed_in)),
        ("pages", count_label(TOOL_PAGES_MAX)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(PROTOCOL_VERSION, "2025-06-18");
        assert_eq!(CALL_TIMEOUT_MS, 30_000);
        assert_eq!(TOOL_TIMEOUT_MS, 180_000);
        assert_eq!(EXPIRY_SKEW_MS, 60_000);
        assert_eq!(ANSWER_MAX_CHARS, 4_000_000);
        assert_eq!(TOOL_PAGES_MAX, 10);
        assert_eq!(RESOURCE_WELL_KNOWN, "/.well-known/oauth-protected-resource");
        assert_eq!(ISSUER_WELL_KNOWN.len(), 4);
    }

    #[test]
    fn challenges() {
        let header = "Bearer resource_metadata=\"https://a/.well-known/x\", scope=\"read write\"";
        let params = challenge_params(header);
        assert_eq!(params["resource_metadata"], "https://a/.well-known/x");
        assert_eq!(params["scope"], "read write");
        assert!(challenge_params("").is_null() || challenge_params("").as_object().unwrap().is_empty());
        assert!(challenge_params("Bearer").as_object().unwrap().is_empty());
    }

    #[test]
    fn addresses() {
        let urls = resource_metadata_urls("https://api.example.com/mcp/", None);
        assert_eq!(urls[0], "https://api.example.com/.well-known/oauth-protected-resource/mcp");
        assert_eq!(urls[1], "https://api.example.com/.well-known/oauth-protected-resource");
        let named = resource_metadata_urls("https://api.example.com/mcp", Some("https://other/meta"));
        assert_eq!(named[0], "https://other/meta");
        assert!(resource_metadata_urls("not a url", None).is_empty());
        let issuer = issuer_metadata_urls("https://auth.example.com/tenant");
        assert_eq!(issuer[0], "https://auth.example.com/.well-known/oauth-authorization-server/tenant");
        assert_eq!(issuer[1], "https://auth.example.com/.well-known/openid-configuration/tenant");
        assert_eq!(issuer[2], "https://auth.example.com/tenant/openid-configuration");
        assert_eq!(issuer[3], "https://auth.example.com/tenant/oauth-authorization-server");
        assert_eq!(strings_of(&json!(["a", "", 3, "b"])), ["a", "b"]);
        assert!(strings_of(&json!({})).is_empty());
    }

    #[test]
    fn urls() {
        assert_eq!(safe_url("https://x/y", false), Ok("https://x/y".to_owned()));
        assert_eq!(safe_url("http://127.0.0.1:9/mcp", true), Ok("http://127.0.0.1:9/mcp".to_owned()));
        assert_eq!(safe_url("http://127.0.0.1:9/mcp", false), Err("not https"));
        assert_eq!(safe_url("http://example.com", true), Err("not https"));
        assert_eq!(safe_url("nonsense", false), Err("not an address"));
        assert!(is_loopback_url("http://localhost:8080/x"));
        assert!(is_loopback_url("https://user@127.0.0.1/x"));
        assert!(is_loopback_url("http://[::1]:9"));
        assert!(!is_loopback_url("https://example.com"));
        assert_eq!(auth_method(false, "client_secret_basic"), "none");
        assert_eq!(auth_method(true, "client_secret_basic"), "client_secret_basic");
        assert_eq!(auth_method(true, ""), "client_secret_post");
        let params = authorize_params("c", "r", "ch", "s", "res", &["a".to_owned(), "b".to_owned()]);
        assert_eq!(params[0], ("response_type".to_owned(), "code".to_owned()));
        assert!(params.contains(&("scope".to_owned(), "a b".to_owned())));
        assert!(params.contains(&("code_challenge_method".to_owned(), "S256".to_owned())));
        assert!(!authorize_params("c", "r", "ch", "s", "res", &[]).iter().any(|(key, _)| key == "scope"));
        assert_eq!(
            asked_scopes(&["read".to_owned()], &["offline_access".to_owned()], None),
            ["read", "offline_access"]
        );
        assert_eq!(
            asked_scopes(&["read".to_owned()], &["offline_access".to_owned()], Some("write")),
            ["write", "offline_access"]
        );
        assert_eq!(asked_scopes(&["read".to_owned()], &[], None), ["read"]);
    }

    #[test]
    fn replies() {
        let json_reply = r#"{"jsonrpc":"2.0","id":7,"result":{"ok":true}}"#;
        let message = rpc_answer(json_reply, Some("application/json"), 7).unwrap();
        assert_eq!(message["result"]["ok"], true);
        assert!(rpc_answer(json_reply, Some("application/json"), 8).is_some());
        let sse = "event: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":7,\"result\":{\"n\":1}}\n\n";
        let message = rpc_answer(sse, Some("text/event-stream"), 7).unwrap();
        assert_eq!(message["result"]["n"], 1);
        assert!(rpc_answer(sse, Some("text/event-stream"), 9).is_none());
        assert_eq!(sse_payloads("data: a\n\ndata: b\n"), ["a", "b"]);
        assert!(sse_payloads("event: x\n").is_empty());
        assert!(rpc_answer("not json", Some("application/json"), 1).is_none());
    }

    #[test]
    fn tokens_and_tools() {
        let now = 1_000_000;
        let tokens = tokens_of(&json!({"access_token":"a","refresh_token":"r","expires_in":60}), now).unwrap();
        assert_eq!(tokens["accessToken"], "a");
        assert_eq!(tokens["refreshToken"], "r");
        assert_eq!(tokens["expiresAt"], now + 60_000);
        assert!(tokens_of(&json!({}), now).is_err());
        assert!(token_expired(Some(now + 30_000), now));
        assert!(!token_expired(Some(now + 120_000), now));
        assert!(!token_expired(None, now));
        // {"sub":"ann"} in base64url
        assert_eq!(account_of("x.eyJzdWIiOiJhbm4ifQ.y"), Some("ann".to_owned()));
        assert_eq!(account_of("nope"), None);
        assert_eq!(base64url("eyJzdWIiOiJhbm4ifQ").unwrap(), br#"{"sub":"ann"}"#.to_vec());
        assert!(base64url("!!").is_none());
        let page = json!({"tools":[{"name":"a","description":"d","inputSchema":{"type":"object"}},{"description":"no name"}],"nextCursor":"c"});
        let tools = tools_of(&page);
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["inputSchema"]["type"], "object");
        assert_eq!(next_cursor(&page).as_deref(), Some("c"));
        assert!(next_cursor(&json!({})).is_none());
        let text = tool_text(Some(&json!([{"type":"text","text":"hi"},{"type":"text","text":"there"}])), None);
        assert_eq!(text, "hi\nthere");
        let structured = tool_text(None, Some(&json!({"a":1})));
        assert_eq!(structured, "{\"a\":1}");
        let row = server_row("https://x/mcp", 3, true);
        assert_eq!(row["https"], true);
        assert_eq!(count_label(1_500), "1k");
        assert_eq!(summary(1, 3, 1).len(), 4);
    }
}
