//! An agent's web traffic may go through one proxy, whose full address is sealed (agentes.chat ADR 0262).
//!
//! The proxy is tested before use and egress fails closed when it is not configured or not healthy.
//! Its address is redacted wherever a conversation could echo it, so a secret never reaches chat history.

use serde_json::{Value, json};

pub const REDACTED: &str = "[sealed]";

/// Keep only the scheme and host; credentials and path never leave the host.
pub fn seal(address: &str) -> String {
    let Some((scheme, rest)) = address.split_once("://") else {
        return REDACTED.to_owned();
    };
    let authority = rest.split('/').next().unwrap_or(rest);
    let host = authority.rsplit('@').next().unwrap_or(authority);
    format!("{scheme}://{host}")
}

/// Fail closed: no proxy, or an untested one, means no traffic through it.
pub fn egress(configured: bool, tested: bool) -> bool {
    configured && tested
}

pub fn redact(text: &str, secret: &str) -> String {
    if secret.is_empty() { text.to_owned() } else { text.replace(secret, REDACTED) }
}

pub fn decision(address: Option<&str>, tested: bool, text: &str) -> Value {
    let configured = address.is_some();
    let secret = address.unwrap_or("");
    json!({
        "useProxy": egress(configured, tested),
        "sealed": address.map(seal),
        "text": redact(text, secret),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_untested_or_missing_proxy_is_not_used() {
        assert!(!egress(false, true));
        assert!(!egress(true, false));
        assert!(egress(true, true));
    }

    #[test]
    fn credentials_and_paths_are_sealed() {
        assert_eq!(seal("http://user:pass@proxy.local:8080/path"), "http://proxy.local:8080");
    }

    #[test]
    fn the_full_address_never_reaches_chat_history() {
        let d = decision(Some("http://user:pass@proxy.local:8080"), true, "via http://user:pass@proxy.local:8080 now");
        assert_eq!(d["useProxy"], true);
        assert_eq!(d["sealed"], "http://proxy.local:8080");
        assert_eq!(d["text"], "via [sealed] now");
    }
}
