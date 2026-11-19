//! Live data in an artifact: the page asks its viewer for a URL with `window.codyncFetch(url)`, the
//! viewer asks the host (`artifactFetch`), and the host makes the request under the egress policy.
//! The artifact never reaches the network itself, so what it may load stays the host's decision.
//!
//! GET by default; POST is accepted only when the caller gives it a body (a form the page itself
//! filled). An answer is JSON when it says so and parses, text otherwise, and never more than
//! [`MAX_BYTES`]: a longer one is refused, not cut, so a page never shows half a document.

use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::time::Duration;

pub const METHODS: &[&str] = &["artifactFetch"];

/// The most an answer may be (and the most a request body may carry).
pub const MAX_BYTES: usize = 1024 * 1024;
/// Longest URL an artifact may ask for.
pub const MAX_URL: usize = 2048;
const TIMEOUT: Duration = Duration::from_secs(20);

/// The method a request asks for: `GET` unless it says `POST` with a body.
fn method(for_method: Option<&str>, body: Option<&Value>) -> Result<reqwest::Method> {
    match for_method.map(str::trim).filter(|method| !method.is_empty()).map(str::to_ascii_uppercase) {
        None => Ok(reqwest::Method::GET),
        Some(method) if method == "GET" => Ok(reqwest::Method::GET),
        Some(method) if method == "POST" => {
            ensure!(body.is_some(), "a POST needs a body");
            Ok(reqwest::Method::POST)
        }
        Some(other) => bail!("an artifact may only fetch with GET, or POST with a body, not {other}"),
    }
}

/// The request body, as text: a string as it is, anything else as JSON.
fn body_text(value: Option<&Value>) -> Result<Option<String>> {
    let Some(value) = value.filter(|value| !value.is_null()) else { return Ok(None) };
    let text = match value {
        Value::String(text) => text.clone(),
        other => serde_json::to_string(other)?,
    };
    ensure!(text.len() <= MAX_BYTES, "an artifact's request body is at most {} KB", MAX_BYTES / 1024);
    Ok(Some(text))
}

/// `artifactFetch {botId, url, method?, body?}` → `{status, contentType, json? | text?, bytes}`.
pub async fn call(hub: &Hub, method_name: &str, b: &Value) -> Result<Value> {
    if method_name != "artifactFetch" {
        bail!("unknown live data method {method_name}");
    }
    let bot = b["botId"].as_str().context("`botId` is required")?;
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let url = b["url"].as_str().map(str::trim).filter(|url| !url.is_empty()).context("`url` is required")?;
    ensure!(url.len() <= MAX_URL, "an artifact's address is at most {MAX_URL} bytes");
    let method = method(b["method"].as_str(), b.get("body"))?;
    let body = body_text(b.get("body"))?;
    // Public HTTPS only: an artifact's URL is not a user choice, so it never reaches this computer
    // or its network (the egress policy refuses loopback, LAN and cloud metadata).
    let client = crate::egress::client(crate::egress::Policy::Public, url).await?;
    let mut request = client.request(method.clone(), url).timeout(TIMEOUT);
    if method == reqwest::Method::POST {
        request = request.header("content-type", "application/json").body(body.unwrap_or_default());
    }
    let response = request.send().await.context("the artifact's request failed")?;
    let status = response.status();
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let bytes = crate::egress::body(response, MAX_BYTES).await?;
    let size = bytes.len();
    let mut answer = json!({"status": status.as_u16(), "contentType": content_type, "bytes": size});
    if content_type.to_ascii_lowercase().contains("json") {
        match serde_json::from_slice::<Value>(&bytes) {
            Ok(value) => answer["json"] = value,
            Err(_) => answer["text"] = String::from_utf8_lossy(&bytes).into_owned().into(),
        }
    } else {
        answer["text"] = String::from_utf8_lossy(&bytes).into_owned().into();
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fetch_is_a_get_unless_a_post_brings_a_body() {
        assert_eq!(method(None, None).unwrap(), reqwest::Method::GET);
        assert_eq!(method(Some("get"), None).unwrap(), reqwest::Method::GET);
        assert_eq!(method(Some("POST"), Some(&json!({"q": 1}))).unwrap(), reqwest::Method::POST);
        assert!(method(Some("POST"), None).is_err(), "a POST needs a body");
        for bad in ["DELETE", "PUT", "PATCH", "TRACE"] {
            assert!(method(Some(bad), Some(&json!({}))).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_body_is_text_or_json_and_never_past_the_cap() {
        assert_eq!(body_text(None).unwrap(), None);
        assert_eq!(body_text(Some(&json!("hello"))).unwrap().as_deref(), Some("hello"));
        assert_eq!(body_text(Some(&json!({"q": 1}))).unwrap().as_deref(), Some("{\"q\":1}"));
        assert!(body_text(Some(&json!("x".repeat(MAX_BYTES + 1)))).is_err());
        assert_eq!(MAX_BYTES, 1024 * 1024, "the answer cap is 1 MB");
    }
}
