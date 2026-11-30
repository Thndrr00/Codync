#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/authReturn.ts`
//! (Apache 2.0): OAuth loopback returns, address normalization and validation. Only `botInsights`
//! calls this.

use serde_json::{Value, json};

/// Hosts that mean this computer's loopback (LOOPBACK).
pub const LOOPBACK_HOSTS: [&str; 4] = ["localhost", "127.0.0.1", "[::1]", "::1"];

/// Longest address a person can paste.
pub const MAX_ADDRESS: usize = 16_384;

/// Smallest valid port.
pub const MIN_PORT: u16 = 1;

/// Largest valid port.
pub const MAX_PORT: u16 = 65_535;

/// Hosts a return is replayed to, in order (deliverReturn).
pub const DELIVER_HOSTS: [&str; 2] = ["127.0.0.1", "::1"];

/// Percent-decodes `%XX` sequences.
pub fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let high = (bytes[index + 1] as char).to_digit(16);
            let low = (bytes[index + 2] as char).to_digit(16);
            if let (Some(high), Some(low)) = (high, low) {
                out.push((high * 16 + low) as u8);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Authority of a URL (`host:port`), without scheme, path or query.
pub fn authority_of(url: &str) -> Option<&str> {
    let rest = url.split_once("://")?.1;
    Some(rest.split(['/', '?', '#']).next().unwrap_or(rest))
}

/// Host of an authority, without brackets or port.
pub fn host_of(authority: &str) -> &str {
    if let Some(rest) = authority.strip_prefix('[') {
        return rest.split(']').next().unwrap_or(rest);
    }
    authority.split(':').next().unwrap_or(authority)
}

/// Port of an authority, if it has one.
pub fn port_of(authority: &str) -> Option<u16> {
    let port = if authority.starts_with('[') {
        authority.split_once(']')?.1.strip_prefix(':')?
    } else {
        authority.rsplit_once(':')?.1
    };
    port.parse().ok()
}

/// URL without its query or fragment.
pub fn origin_of(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or(url)
}

/// Path of a URL, `/` when empty.
pub fn path_of(url: &str) -> &str {
    let origin = origin_of(url);
    let rest = origin.split_once("://").map_or(origin, |(_, rest)| rest);
    match rest.find('/') {
        Some(at) => &rest[at..],
        None => "/",
    }
}

/// Query string of a URL, empty when there is none.
pub fn query_of(url: &str) -> &str {
    url.split_once('?').map_or("", |(_, query)| query.split('#').next().unwrap_or(query))
}

/// All values of a query parameter, percent-decoded.
pub fn query_all(url: &str, key: &str) -> Vec<String> {
    query_of(url)
        .split('&')
        .filter(|pair| !pair.is_empty())
        .filter_map(|pair| pair.split_once('='))
        .filter(|(name, _)| *name == key)
        .map(|(_, value)| percent_decode(value))
        .collect()
}

/// First value of a query parameter.
pub fn query_param(url: &str, key: &str) -> Option<String> {
    query_all(url, key).into_iter().next()
}

/// Adds `http://` when a pasted address hides it.
pub fn normalize_address(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.contains("://") { trimmed.to_owned() } else { format!("http://{trimmed}") }
}

/// Whether a URL uses HTTPS.
pub fn is_https(url: &str) -> bool {
    url.starts_with("https://")
}

/// Whether a URL uses HTTP.
pub fn is_http(url: &str) -> bool {
    url.starts_with("http://")
}

/// Whether an address carries a user or password.
pub fn has_credentials(url: &str) -> bool {
    authority_of(url).is_some_and(|authority| authority.contains('@'))
}

/// Whether a URL has a fragment.
pub fn has_fragment(url: &str) -> bool {
    url.contains('#')
}

/// Whether a host is this computer's loopback.
pub fn is_loopback_host(host: &str) -> bool {
    LOOPBACK_HOSTS.contains(&host)
}

/// Where an authorize URL returns to, when it is loopback (loopbackReturn).
pub fn loopback_return(auth_url: &str) -> Option<Value> {
    if !is_https(auth_url) {
        return None;
    }
    let redirect = query_param(auth_url, "redirect_uri")?;
    if !is_http(&redirect) {
        return None;
    }
    let authority = authority_of(&redirect)?;
    if has_credentials(&redirect) || !is_loopback_host(host_of(authority)) {
        return None;
    }
    let port = port_of(authority)?;
    if !(MIN_PORT..=MAX_PORT).contains(&port) {
        return None;
    }
    let mut out = json!({"port": port, "path": path_of(&redirect)});
    if let Some(state) = query_param(auth_url, "state") {
        if !state.is_empty() {
            out["state"] = Value::String(state);
        }
    }
    Some(out)
}

/// Why a pasted return does not belong to the sign-in, or `None` when it does (checkReturn).
pub fn check_return(pasted: &str, expected: &Value) -> Option<String> {
    let text = pasted.trim();
    if text.is_empty() || text.len() > MAX_ADDRESS {
        return Some("Paste the whole address the sign-in page ended on.".to_owned());
    }
    let url = normalize_address(text);
    if !is_http(&url) {
        return Some("That isn't an address. Paste the whole address the sign-in page ended on.".to_owned());
    }
    let authority = authority_of(&url)?;
    if has_credentials(&url) || has_fragment(&url) || !is_loopback_host(host_of(authority)) {
        return Some(
            "That address doesn't belong to this sign-in. Start it again and paste the address its last page ended on."
                .to_owned(),
        );
    }
    let expected_port = expected["port"].as_u64().map(|port| port as u16);
    if port_of(authority) != expected_port {
        return Some(
            "That address doesn't belong to this sign-in. Start it again and paste the address its last page ended on."
                .to_owned(),
        );
    }
    if path_of(&url) != expected["path"].as_str().unwrap_or("/") {
        return Some(
            "That address doesn't belong to this sign-in. Start it again and paste the address its last page ended on."
                .to_owned(),
        );
    }
    if let Some(state) = expected["state"].as_str() {
        let states = query_all(&url, "state");
        if states.len() != 1 || states[0] != state {
            return Some("The sign-in state doesn't match. Start it again.".to_owned());
        }
    }
    let codes = query_all(&url, "code");
    let errors = query_all(&url, "error");
    let one_code = codes.len() == 1 && !codes[0].is_empty() && errors.is_empty();
    let one_error = errors.len() == 1 && !errors[0].is_empty() && codes.is_empty();
    if !one_code && !one_error {
        return Some("The address carries no sign-in answer. Start it again.".to_owned());
    }
    None
}

/// Path and query to replay to the agent (deliverReturn).
pub fn request_path(url: &str) -> String {
    let query = query_of(url);
    if query.is_empty() { path_of(url).to_owned() } else { format!("{}?{query}", path_of(url)) }
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(expected: &Value) -> Vec<(&'static str, String)> {
    vec![
        ("hosts", count_label(LOOPBACK_HOSTS.len())),
        ("port", expected["port"].as_u64().unwrap_or(0).to_string()),
        ("path", expected["path"].as_str().unwrap_or("/").to_owned()),
        ("deliver", count_label(DELIVER_HOSTS.len())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auth_url() -> String {
        "https://auth.example/authorize?redirect_uri=http%3A%2F%2Flocalhost%3A4317%2Fcallback&state=abc123".to_owned()
    }

    #[test]
    fn url_parts() {
        assert_eq!(LOOPBACK_HOSTS.len(), 4);
        assert_eq!(MAX_ADDRESS, 16_384);
        assert_eq!(MIN_PORT, 1);
        assert_eq!(MAX_PORT, 65_535);
        assert_eq!(DELIVER_HOSTS.len(), 2);
        assert_eq!(percent_decode("a%20b%2Fc"), "a b/c");
        assert_eq!(percent_decode("plain"), "plain");
        assert_eq!(authority_of("http://localhost:4317/callback?x=1"), Some("localhost:4317"));
        assert_eq!(host_of("localhost:4317"), "localhost");
        assert_eq!(host_of("[::1]:4317"), "::1");
        assert_eq!(port_of("localhost:4317"), Some(4317));
        assert_eq!(port_of("[::1]:4317"), Some(4317));
        assert_eq!(port_of("localhost"), None);
        assert_eq!(path_of("http://localhost:4317/callback?x=1"), "/callback");
        assert_eq!(path_of("http://localhost:4317"), "/");
        assert_eq!(query_of("http://x/cb?a=1&b=2#frag"), "a=1&b=2");
        assert_eq!(query_all("http://x/cb?a=1&a=2&b=3", "a"), ["1", "2"]);
        assert_eq!(query_param("http://x/cb?a=1", "a"), Some("1".to_owned()));
        assert_eq!(normalize_address("localhost:4317/cb"), "http://localhost:4317/cb");
        assert_eq!(normalize_address(" http://x "), "http://x");
        assert!(is_loopback_host("127.0.0.1"));
        assert!(!is_loopback_host("example.com"));
    }

    #[test]
    fn loopback_returns() {
        let expected = loopback_return(&auth_url()).expect("loopback return");
        assert_eq!(expected["port"], 4317);
        assert_eq!(expected["path"], "/callback");
        assert_eq!(expected["state"], "abc123");
        assert!(loopback_return("http://auth.example/?redirect_uri=x").is_none());
        assert!(loopback_return("https://auth.example/?redirect_uri=http%3A%2F%2Fexample.com%3A80%2Fcb").is_none());
        assert!(loopback_return("https://auth.example/?redirect_uri=http%3A%2F%2Flocalhost%3A0%2Fcb").is_none());
        assert!(loopback_return("https://auth.example/").is_none());
    }

    #[test]
    fn checks() {
        let expected = loopback_return(&auth_url()).unwrap();
        assert_eq!(check_return("http://localhost:4317/callback?code=xyz&state=abc123", &expected), None);
        assert_eq!(check_return("localhost:4317/callback?code=xyz&state=abc123", &expected), None);
        assert!(check_return("http://localhost:4317/callback?code=xyz&state=wrong", &expected).is_some());
        assert!(check_return("http://localhost:4317/callback?code=xyz", &expected).is_some());
        assert!(check_return("http://localhost:9999/callback?code=xyz&state=abc123", &expected).is_some());
        assert!(check_return("http://example.com/callback?code=xyz&state=abc123", &expected).is_some());
        assert!(check_return("http://localhost:4317/callback?error=denied&state=abc123", &expected).is_none());
        assert!(check_return("http://user@localhost:4317/callback?code=x&state=abc123", &expected).is_some());
        assert!(check_return("", &expected).is_some());
        assert_eq!(request_path("http://localhost:4317/callback?code=x"), "/callback?code=x");
        assert_eq!(request_path("http://localhost:4317/callback"), "/callback");
    }

    #[test]
    fn presentation() {
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&json!({"port":4317,"path":"/callback"})).len(), 4);
    }
}
