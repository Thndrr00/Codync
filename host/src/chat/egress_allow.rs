//! Only addresses the operator listed by hand are reachable (agentes.chat ADR 0210b).
//!
//! `https://` to a non-loopback host is normal. `http://` and loopback need an explicit entry in
//! the operator's list, and a loopback address is opened only when it is the single entry: one
//! named address cannot quietly open every local port. The guard fails closed.

fn host_of(address: &str) -> &str {
    let rest = address.split_once("://").map(|(_, rest)| rest).unwrap_or(address);
    let authority = rest.split('/').next().unwrap_or(rest);
    authority.rsplit('@').next().unwrap_or(authority)
}

fn is_loopback(authority: &str) -> bool {
    let host = authority.split(':').next().unwrap_or(authority).trim_matches(['[', ']']);
    host == "localhost" || host == "::1" || host.starts_with("127.")
}

/// Whether this address may be used for a local MCP server.
pub fn allowed(address: &str, listed: &[String]) -> bool {
    let loopback = is_loopback(host_of(address));
    if address.starts_with("https://") && !loopback {
        return true;
    }
    if !listed.iter().any(|entry| entry == address) {
        return false;
    }
    if loopback {
        return listed.len() == 1;
    }
    address.starts_with("http://") || address.starts_with("https://")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn https_to_a_normal_host_needs_no_list() {
        assert!(allowed("https://api.example.com/mcp", &[]));
    }

    #[test]
    fn plain_http_needs_the_operator_to_name_it() {
        assert!(!allowed("http://internal.example.com", &[]));
        assert!(allowed("http://internal.example.com", &["http://internal.example.com".to_owned()]));
    }

    #[test]
    fn loopback_opens_only_when_named_alone() {
        let one = ["http://127.0.0.1:9".to_owned()];
        let two = ["http://127.0.0.1:9".to_owned(), "http://x.example".to_owned()];
        assert!(allowed("http://127.0.0.1:9", &one));
        assert!(!allowed("http://127.0.0.1:9", &two));
    }

    #[test]
    fn an_unlisted_or_unknown_scheme_is_refused() {
        assert!(!allowed("file:///etc/passwd", &["file:///etc/passwd".to_owned()]));
    }
}
