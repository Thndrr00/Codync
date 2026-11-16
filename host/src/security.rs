//! The hosts a provider endpoint may reach on this computer's own network.
//!
//! A provider (image generation today) runs either on a public endpoint or beside the user, on
//! loopback or the LAN. [`egress`](crate::egress) lets a [`Policy::Provider`] resolve a public
//! host anywhere, but reaches a private or loopback address only for the exact hosts listed here,
//! kept in kv as `egress.allowlist`. Downloads a provider names stay [`Policy::Public`]: a
//! generated image's address never inherits this permission ([`policy`] is handed only to the
//! provider's own endpoint).
//!
//! Only this computer's apps change the list: a paired phone can't widen what this computer reaches.

use crate::LockExt;
use crate::egress::Policy;
use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::Mutex;

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &["securityAllowlist", "setSecurityAllowlist"];

const KV: &str = "egress.allowlist";
/// Enough for a few local providers, not a general bypass list.
pub const MAX: usize = 50;

/// `securityAllowlist` → the exact hosts; `setSecurityAllowlist {hosts}` → what was saved.
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    match method {
        "securityAllowlist" => Ok(json!({"hosts": allowlist(store), "max": MAX})),
        "setSecurityAllowlist" => {
            let hosts = set(store, &b["hosts"])?;
            Ok(json!({"hosts": hosts, "max": MAX}))
        }
        other => bail!("unknown security method {other}"),
    }
}

fn set(store: &Store, value: &Value) -> Result<Vec<String>> {
    let listed = value.as_array().context("`hosts` must be a list of hostnames or IP addresses")?;
    let mut hosts: Vec<String> = Vec::new();
    for item in listed {
        let host = checked(item.as_str().context("each host must be a string")?)?;
        if !hosts.contains(&host) {
            hosts.push(host);
        }
    }
    ensure!(hosts.len() <= MAX, "an allowlist holds at most {MAX} hosts");
    store.kv_set(KV, &serde_json::to_string(&hosts)?)?;
    Ok(hosts)
}

/// The saved hosts, normalized again so a hand-edited store can't slip in a wildcard or a range.
pub fn allowlist(store: &Store) -> Vec<String> {
    let saved: Vec<String> = store
        .kv_get(KV)
        .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
        .unwrap_or_default();
    let mut hosts: Vec<String> = Vec::new();
    for host in saved {
        if let Ok(host) = checked(&host)
            && !hosts.contains(&host)
        {
            hosts.push(host);
        }
    }
    hosts.truncate(MAX);
    hosts
}

/// The egress policy a provider endpoint uses. The list is cached as one leaked slice per distinct
/// content, so the egress client cache key stays the same between calls.
pub fn policy(store: &Store) -> Policy {
    static CACHE: Mutex<Option<(Vec<String>, &'static [&'static str])>> = Mutex::new(None);
    let hosts = allowlist(store);
    let mut cache = CACHE.locked();
    if let Some((known, leaked)) = cache.as_ref()
        && *known == hosts
    {
        return Policy::Provider(*leaked);
    }
    let leaked: Vec<&'static str> = hosts.iter().map(|host| &*Box::leak(host.clone().into_boxed_str())).collect();
    let leaked: &'static [&'static str] = Box::leak(leaked.into_boxed_slice());
    *cache = Some((hosts, leaked));
    Policy::Provider(leaked)
}

/// The HTTP client for a provider endpoint (image generation, speech, a connection test):
/// [`Policy::Provider`] built from this computer's allowlist, with redirects followed only within
/// the endpoint's own origin. A saved key therefore never travels to another host, and a provider
/// on this computer or its LAN must be allowlisted first.
pub async fn client(store: &Store, url: &str) -> Result<reqwest::Client> {
    crate::egress::client(policy(store), url).await
}

/// One exact host: a hostname, an IPv4 address or a bracketed IPv6 address, lowercased. Never a
/// pattern, a range or an address with a port.
pub(crate) fn checked(value: &str) -> Result<String> {
    let value = value.trim();
    ensure!(!value.is_empty(), "a host can't be empty");
    ensure!(value.len() <= 253, "a host must be at most 253 characters");
    ensure!(!value.chars().any(char::is_whitespace), "{value} contains a space");
    ensure!(!value.chars().any(char::is_control), "{value} contains a control character");
    ensure!(!value.contains('*'), "wildcards aren't allowed; name each host exactly");
    ensure!(!value.contains('/'), "CIDR ranges and paths aren't allowed; name each host exactly");
    let lower = value.to_ascii_lowercase();
    if let Some(inner) = lower.strip_prefix('[') {
        let ip = inner.strip_suffix(']').with_context(|| format!("{value}: an IPv6 address ends with ]"))?;
        let ip: Ipv6Addr = ip.parse().with_context(|| format!("{value} isn't an IPv6 address"))?;
        return Ok(format!("[{ip}]"));
    }
    ensure!(!lower.contains(':'), "{value}: an IPv6 address goes in brackets, and a port isn't part of a host");
    if let Ok(ip) = lower.parse::<Ipv4Addr>() {
        return Ok(ip.to_string());
    }
    ensure!(lower.split('.').all(is_label), "{value} isn't a hostname or an IP address");
    Ok(lower)
}

/// One DNS label: letters, digits and inner hyphens, 1–63 bytes.
fn is_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= 63
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_exact_hosts_in_lowercase() {
        assert_eq!(checked("  Example.COM ").unwrap(), "example.com");
        assert_eq!(checked("10.0.0.8").unwrap(), "10.0.0.8");
        assert_eq!(checked("[FD00::1]").unwrap(), "[fd00::1]");
        // The canonical IPv6 spelling: a compressed form that the platform resolves the same way.
        assert_eq!(checked("[0:0:0:0:0:0:0:1]").unwrap(), "[::1]");
        assert_eq!(checked("my-nas.local").unwrap(), "my-nas.local");
    }

    #[test]
    fn patterns_ranges_and_addresses_with_ports_are_refused() {
        for bad in [
            "",
            "   ",
            "*.example.com",
            "example.*",
            "10.0.0.0/8",
            "fd00::/8",
            "https://example.com",
            "example.com/v1",
            "example.com:8080",
            "example.com:11434",
            "exa mple.com",
            "exa\nmple.com",
            "::1",
            "[fd00::1",
            "fd00::1]",
            "[not-an-ip]",
            ".example.com",
            "example..com",
            "-example.com",
            "example-.com",
            "example_com",
        ] {
            assert!(checked(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_list_round_trips_without_duplicates_and_stays_capped() {
        let store = crate::store::tests::temp_store();
        let saved = call(
            &store,
            "setSecurityAllowlist",
            &json!({"hosts": ["Loopback", "127.0.0.1", "[::1]", "127.0.0.1"]}),
        )
        .unwrap();
        assert_eq!(saved["hosts"], json!(["loopback", "127.0.0.1", "[::1]"]));
        assert_eq!(call(&store, "securityAllowlist", &json!({})).unwrap()["hosts"], saved["hosts"]);
        assert_eq!(call(&store, "securityAllowlist", &json!({})).unwrap()["max"], json!(MAX));

        let too_many: Vec<String> = (0..=MAX).map(|n| format!("host{n}.test")).collect();
        assert!(call(&store, "setSecurityAllowlist", &json!({"hosts": too_many})).is_err());
        assert_eq!(call(&store, "securityAllowlist", &json!({})).unwrap()["hosts"], saved["hosts"]);

        // A provider endpoint gets exactly these hosts, and nothing from a corrupt store entry.
        const SAVED: Policy = Policy::Provider(&["loopback", "127.0.0.1", "[::1]"]);
        const ONE: Policy = Policy::Provider(&["127.0.0.1"]);
        assert_eq!(policy(&store), SAVED);
        store.kv_set(KV, r#"["*.internal", "127.0.0.1"]"#).unwrap();
        assert_eq!(allowlist(&store), vec!["127.0.0.1"]);
        store.kv_set(KV, r#"["127.0.0.1"]"#).unwrap();
        assert_eq!(policy(&store), ONE);
    }
}
