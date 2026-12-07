#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/composioConnect.ts` (Apache 2.0): the person's own
//! Composio account as one MCP server behind standard OAuth (dynamic client registration,
//! PKCE, public client, refresh tokens).
//!
//! The protocol itself (`rpc_answer`, `tokens_of`, `account_of`, `authorize_params`) already
//! lives in [`crate::bdots_mcp_remote`]; this module only adds what is Composio's own: its
//! endpoints, the registration and token forms, the MCP headers and bodies, and how a failed
//! call or an ended session is reported. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The one MCP server a Composio account is reached through.
pub const MCP_URL: &str = "https://connect.composio.dev/mcp";

/// Where the browser signs in.
pub const AUTHORIZE_URL: &str = "https://connect.composio.dev/oauth/authorize";

/// Where a code or a refresh token becomes tokens.
pub const TOKEN_URL: &str = "https://login.composio.dev/oauth2/token";

/// Where the app registers itself as a public client.
pub const REGISTER_URL: &str = "https://login.composio.dev/oauth2/register";

/// The scopes asked for: who signed in, and a refresh token.
pub const SCOPES: &str = "openid profile email offline_access";

/// A tool may run for three minutes on Composio's side, plus the app's own latency.
pub const TOOL_TIMEOUT_MS: u64 = 5 * 60_000;

/// The random bytes behind a PKCE verifier (43 characters once base64url-encoded).
pub const PKCE_BYTES: usize = 32;

/// How many MCP sessions are kept before the oldest goes.
pub const MAX_SESSIONS: usize = 4;

/// The lifetime used when the token answer names none.
pub const DEFAULT_EXPIRES_IN: u64 = 3_600;

/// Percent-encoding for a query or form value (`URLSearchParams`' own rule).
pub fn encode_component(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => out.push(byte as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// The length of a verifier: 32 random bytes, base64url without padding.
pub fn verifier_len() -> usize {
    (PKCE_BYTES * 4 + 2) / 3
}

/// Whether a verifier is the shape RFC 7636 allows (43 to 128 unreserved characters).
pub fn is_verifier(text: &str) -> bool {
    (43..=128).contains(&text.len())
        && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~'))
}

/// The only challenge method used here.
pub fn challenge_method() -> &'static str {
    "S256"
}

/// The body that registers the app as a public client that gets a code and a refresh token.
pub fn register_body(client_name: &str, redirect_uri: &str) -> Value {
    json!({
        "client_name": client_name,
        "redirect_uris": [redirect_uri],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none",
    })
}

/// The parameters of a Composio authorization request (the shared ones, plus its scope and resource).
pub fn authorize_query(client_id: &str, redirect_uri: &str, challenge: &str, state: &str) -> Vec<(String, String)> {
    let scopes: Vec<String> = SCOPES.split_whitespace().map(str::to_owned).collect();
    crate::bdots_mcp_remote::authorize_params(client_id, redirect_uri, challenge, state, MCP_URL, &scopes)
}

/// The authorization address with the parameters in the order they were set.
pub fn authorize_url(params: &[(String, String)]) -> String {
    let query = params
        .iter()
        .map(|(key, value)| format!("{}={}", encode_component(key), encode_component(value)))
        .collect::<Vec<_>>()
        .join("&");
    format!("{AUTHORIZE_URL}?{query}")
}

/// The form that turns a code into tokens.
pub fn exchange_params(client_id: &str, redirect_uri: &str, code: &str, verifier: &str) -> Vec<(String, String)> {
    vec![
        ("grant_type".to_owned(), "authorization_code".to_owned()),
        ("code".to_owned(), code.to_owned()),
        ("redirect_uri".to_owned(), redirect_uri.to_owned()),
        ("client_id".to_owned(), client_id.to_owned()),
        ("code_verifier".to_owned(), verifier.to_owned()),
    ]
}

/// The form that renews tokens from a refresh token.
pub fn refresh_params(client_id: &str, refresh_token: &str) -> Vec<(String, String)> {
    vec![
        ("grant_type".to_owned(), "refresh_token".to_owned()),
        ("refresh_token".to_owned(), refresh_token.to_owned()),
        ("client_id".to_owned(), client_id.to_owned()),
    ]
}

/// A form body, as `URLSearchParams` writes it.
pub fn form_body(params: &[(String, String)]) -> String {
    params
        .iter()
        .map(|(key, value)| format!("{}={}", encode_component(key), encode_component(value)))
        .collect::<Vec<_>>()
        .join("&")
}

/// The headers of an MCP call: JSON in and out (or an event stream), the bearer token, the
/// protocol version, and the session when one is open.
pub fn mcp_headers(token: &str, session: Option<&str>) -> Vec<(String, String)> {
    let mut out = vec![
        ("content-type".to_owned(), "application/json".to_owned()),
        ("accept".to_owned(), "application/json, text/event-stream".to_owned()),
        ("authorization".to_owned(), format!("Bearer {token}")),
        ("mcp-protocol-version".to_owned(), crate::bdots_mcp_remote::PROTOCOL_VERSION.to_owned()),
    ];
    if let Some(session) = session.filter(|value| !value.is_empty()) {
        out.push(("mcp-session-id".to_owned(), session.to_owned()));
    }
    out
}

/// The opening message of an MCP session.
pub fn initialize_body(id: u64, client_name: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "initialize",
        "params": {
            "protocolVersion": crate::bdots_mcp_remote::PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": { "name": client_name, "version": "1" },
        },
    })
}

/// The notice that follows an accepted opening message.
pub fn initialized_body() -> Value {
    json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })
}

/// The message that calls one tool.
pub fn call_tool_body(id: u64, name: &str, arguments: &Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments },
    })
}

/// The sentence a failed HTTP answer is reported with: its `error_description`, else its
/// message or error code, cut at 200 characters.
pub fn failure_text(what: &str, status: u16, body: &str) -> String {
    let squeezed = body.split_whitespace().collect::<Vec<_>>().join(" ");
    let detail = serde_json::from_str::<Value>(&squeezed)
        .ok()
        .and_then(|answer| {
            ["error_description", "message", "error"]
                .iter()
                .find_map(|key| answer[key].as_str().filter(|text| !text.is_empty()).map(str::to_owned))
        })
        .unwrap_or(squeezed);
    let detail = detail.split_whitespace().collect::<Vec<_>>().join(" ");
    let detail = crate::bdots_agent_input::clip(&detail, 200);
    if detail.is_empty() { format!("{what} (HTTP {status})") } else { format!("{what} (HTTP {status}): {detail}") }
}

/// A tool's answer: its text parts joined, and whether it reported an error.
pub fn tool_result(result: &Value) -> Value {
    let text = result["content"].as_array().map_or_else(String::new, |parts| {
        parts
            .iter()
            .filter(|part| part["type"].as_str() == Some("text"))
            .filter_map(|part| part["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n")
    });
    json!({ "text": text, "isError": result["isError"].as_bool().unwrap_or(false) })
}

/// Whether the session ended on Composio's side and one more try may open another (once).
pub fn session_should_restart(status: u16, session: Option<&str>, attempt: u32) -> bool {
    matches!(status, 400 | 404) && session.is_some_and(|value| !value.is_empty()) && attempt == 0
}

/// Whether keeping one more session means the oldest goes.
pub fn session_cap_reached(kept: usize) -> bool {
    kept > MAX_SESSIONS
}

/// The tokens of an answer: the shared reading, with Composio's hour when no lifetime is named.
pub fn tokens_of(answer: &Value, now: u64) -> Result<Value, &'static str> {
    let mut filled = answer.clone();
    if filled["expires_in"].as_f64().unwrap_or(0.0) <= 0.0 {
        filled["expires_in"] = json!(DEFAULT_EXPIRES_IN);
    }
    crate::bdots_mcp_remote::tokens_of(&filled, now)
}

/// The person's name from an id token, at most 200 characters.
pub fn clamp_account(id_token: Option<&str>) -> Option<String> {
    crate::bdots_mcp_remote::account_of(id_token?).map(|account| crate::bdots_agent_input::clip(&account, 200))
}

/// Summary rows for the card.
pub fn summary(signed_in: bool, tools: usize, kept: usize) -> Vec<(&'static str, String)> {
    vec![
        ("signedIn", if signed_in { "yes".to_owned() } else { "no".to_owned() }),
        ("tools", crate::bdots_desk::compact_count(tools as u64)),
        ("sessions", crate::bdots_desk::compact_count(kept as u64)),
        ("timeout", crate::bdots_desk::compact_count(TOOL_TIMEOUT_MS)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(MCP_URL, "https://connect.composio.dev/mcp");
        assert_eq!(AUTHORIZE_URL, "https://connect.composio.dev/oauth/authorize");
        assert_eq!(TOKEN_URL, "https://login.composio.dev/oauth2/token");
        assert_eq!(REGISTER_URL, "https://login.composio.dev/oauth2/register");
        assert_eq!(SCOPES.split_whitespace().count(), 4);
        assert_eq!(TOOL_TIMEOUT_MS, 300_000);
        assert_eq!(PKCE_BYTES, 32);
        assert_eq!(MAX_SESSIONS, 4);
        assert_eq!(DEFAULT_EXPIRES_IN, 3_600);
        assert_eq!(verifier_len(), 43);
        assert_eq!(challenge_method(), "S256");
    }

    #[test]
    fn pkce() {
        assert_eq!(encode_component("a b/c?d=e"), "a+b%2Fc%3Fd%3De");
        assert_eq!(encode_component("simple-text_1.0~"), "simple-text_1.0%7E");
        assert!(is_verifier(&"a".repeat(43)));
        assert!(is_verifier(&"a".repeat(128)));
        assert!(!is_verifier(&"a".repeat(42)));
        assert!(!is_verifier(&"a".repeat(129)));
        assert!(!is_verifier(&"a+b".repeat(20)));
    }

    #[test]
    fn registration_and_authorization() {
        let body = register_body("Codync", "codync://auth");
        assert_eq!(body["client_name"], "Codync");
        assert_eq!(body["redirect_uris"][0], "codync://auth");
        assert_eq!(body["grant_types"][1], "refresh_token");
        assert_eq!(body["token_endpoint_auth_method"], "none");

        let params = authorize_query("cid", "codync://auth", "chal", "st");
        assert!(params.contains(&("response_type".to_owned(), "code".to_owned())));
        assert!(params.contains(&("resource".to_owned(), MCP_URL.to_owned())));
        assert!(params.contains(&("scope".to_owned(), SCOPES.to_owned())));
        assert!(params.contains(&("code_challenge_method".to_owned(), "S256".to_owned())));

        let url = authorize_url(&params);
        assert!(url.starts_with(&format!("{AUTHORIZE_URL}?")));
        assert!(url.contains("resource=https%3A%2F%2Fconnect.composio.dev%2Fmcp"));
        assert!(url.contains("scope=openid+profile+email+offline_access"));
    }

    #[test]
    fn token_forms() {
        let exchange = exchange_params("cid", "codync://auth", "code", "verifier");
        assert_eq!(
            form_body(&exchange),
            "grant_type=authorization_code&code=code&redirect_uri=codync%3A%2F%2Fauth&client_id=cid&code_verifier=verifier"
        );
        let refresh = refresh_params("cid", "rt");
        assert_eq!(form_body(&refresh), "grant_type=refresh_token&refresh_token=rt&client_id=cid");
        assert_eq!(form_body(&[]), "");
    }

    #[test]
    fn mcp_messages() {
        let headers = mcp_headers("tok", None);
        assert!(headers.contains(&("authorization".to_owned(), "Bearer tok".to_owned())));
        assert!(headers.iter().all(|(key, _)| key != "mcp-session-id"));
        let with_session = mcp_headers("tok", Some("s1"));
        assert!(with_session.contains(&("mcp-session-id".to_owned(), "s1".to_owned())));
        assert!(!mcp_headers("tok", Some("")).iter().any(|(key, _)| key == "mcp-session-id"));

        let init = initialize_body(1, "Codync");
        assert_eq!(init["method"], "initialize");
        assert_eq!(init["params"]["clientInfo"]["name"], "Codync");
        assert_eq!(init["params"]["protocolVersion"], crate::bdots_mcp_remote::PROTOCOL_VERSION);
        assert_eq!(initialized_body()["method"], "notifications/initialized");
        let call = call_tool_body(2, "search", &json!({"q": "x"}));
        assert_eq!(call["params"]["name"], "search");
        assert_eq!(call["params"]["arguments"]["q"], "x");
    }

    #[test]
    fn failures_and_results() {
        let text = failure_text("Unreachable", 401, "{\"error_description\":\"token expired\"}");
        assert_eq!(text, "Unreachable (HTTP 401): token expired");
        assert_eq!(failure_text("No", 500, "{\"error\":\"boom\"}"), "No (HTTP 500): boom");
        assert_eq!(failure_text("No", 500, "{\"message\":\"bad \\n thing\"}"), "No (HTTP 500): bad thing");
        assert_eq!(failure_text("No", 502, "   "), "No (HTTP 502)");
        assert_eq!(failure_text("No", 400, "plain words"), "No (HTTP 400): plain words");

        let result = tool_result(
            &json!({"content": [{"type": "text", "text": "a"}, {"type": "text", "text": "b"}, {"type": "image"}], "isError": true}),
        );
        assert_eq!(result["text"], "a\nb");
        assert_eq!(result["isError"], true);
        assert_eq!(tool_result(&json!({}))["isError"], false);
    }

    #[test]
    fn sessions_and_tokens() {
        assert!(session_should_restart(404, Some("s1"), 0));
        assert!(session_should_restart(400, Some("s1"), 0));
        assert!(!session_should_restart(404, Some("s1"), 1));
        assert!(!session_should_restart(404, None, 0));
        assert!(!session_should_restart(500, Some("s1"), 0));
        assert!(!session_cap_reached(4));
        assert!(session_cap_reached(5));

        let now = 1_000;
        let tokens = tokens_of(&json!({"access_token": "a"}), now).unwrap();
        assert_eq!(tokens["expiresAt"], now + DEFAULT_EXPIRES_IN * 1_000);
        let named = tokens_of(&json!({"access_token": "a", "expires_in": 60}), now).unwrap();
        assert_eq!(named["expiresAt"], now + 60_000);
        assert!(tokens_of(&json!({}), now).is_err());

        assert_eq!(clamp_account(None), None);
        assert_eq!(clamp_account(Some("nope")), None);
        assert_eq!(clamp_account(Some("x.eyJzdWIiOiJhbm4ifQ.y")), Some("ann".to_owned()));
        assert_eq!(summary(true, 3, 2).len(), 4);
        assert_eq!(summary(false, 0, 0)[0].1, "no");
    }
}
