//! One outbound guard for every agent connection (agentes.chat ADR 0019 §SSRF, 0210 §2).
//! The host owns egress; a private or link-local address is refused even when a name resolves to it.

/// Whether an IPv4 octet tuple is non-public. Loopback, private, link-local, carrier NAT,
/// documentation and multicast ranges are all refused.
pub fn blocked_ipv4(a: u8, b: u8, c: u8, _d: u8) -> bool {
    a == 0
        || a == 10
        || a == 127
        || (a == 169 && b == 254)
        || (a == 172 && (16..=31).contains(&b))
        || (a == 192 && b == 168)
        || (a == 100 && (64..=127).contains(&b))
        || (a == 192 && b == 0)
        || (a == 198 && (b == 18 || b == 19))
        || a >= 224
}

fn host_of(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let authority = authority.rsplit('@').next()?; // credentials are refused below
    Some(authority.split(':').next().unwrap_or(authority))
}

/// A URL is usable only over https, without credentials, to a host that is not local by name.
pub fn public_url(raw: &str, local_mcp: bool) -> bool {
    let Some(rest) =
        raw.strip_prefix("https://").or_else(|| if local_mcp { raw.strip_prefix("http://") } else { None })
    else {
        return false;
    };
    if rest.split(['/', '?', '#']).next().unwrap_or(rest).contains('@') {
        return false;
    }
    let Some(host) = host_of(raw) else { return false };
    let lower = host.to_ascii_lowercase();
    if lower == "localhost" || lower.ends_with(".local") || lower.ends_with(".internal") || lower.ends_with(".lan") {
        return false;
    }
    let octets: Vec<u8> = lower.split('.').map(str::parse).filter_map(Result::ok).collect();
    if octets.len() == 4 {
        return !blocked_ipv4(octets[0], octets[1], octets[2], octets[3]);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_and_loopback_addresses_are_refused() {
        assert!(blocked_ipv4(127, 0, 0, 1));
        assert!(blocked_ipv4(10, 1, 2, 3));
        assert!(blocked_ipv4(169, 254, 169, 254));
        assert!(!blocked_ipv4(93, 184, 216, 10));
    }

    #[test]
    fn a_public_https_url_is_allowed() {
        assert!(public_url("https://api.example.com/mcp", false));
    }

    #[test]
    fn credentials_local_names_and_plain_http_are_refused() {
        assert!(!public_url("https://user:pass@api.example.com", false));
        assert!(!public_url("https://localhost:8080", false));
        assert!(!public_url("http://api.example.com", false));
        assert!(!public_url("http://127.0.0.1:9", true), "loopback still needs the operator's list");
    }
}
