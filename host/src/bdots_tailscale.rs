#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/tailscale.ts`
//! (Apache 2.0): the CLI's status read as values, which addresses a phone may dial and in what
//! order, and the address tests (loopback, Tailscale's ranges, a private LAN). Only `botInsights` uses this.

use serde_json::{Value, json};

/// A cached status is used this long.
pub const CACHE_MS: u64 = 30_000;

/// A peer's whois answer is kept this long.
pub const WHOIS_MS: u64 = 10 * 60_000;

/// Where the CLI is looked for, before `PATH`.
pub const CANDIDATES: [&str; 3] =
    ["/Applications/Tailscale.app/Contents/MacOS/Tailscale", "/opt/homebrew/bin/tailscale", "/usr/local/bin/tailscale"];

/// A CLI call's time limit.
pub const TIMEOUT_MS: u64 = 4_000;

/// A CLI answer's largest size.
pub const MAX_BUFFER: usize = 8 * 1024 * 1024;

/// The kinds of host a phone may dial.
pub const KINDS: [&str; 3] = ["tailscale", "magicdns", "lan"];

/// The backend state of a running tailnet.
pub const RUNNING: &str = "Running";

/// An answer when a peer names no one.
pub const PEER_NAME: &str = "tailnet-peer";

/// A `::ffff:a.b.c.d` address becomes plain IPv4; a zone suffix (`%en0`) is dropped.
pub fn normalize_ip(ip: Option<&str>) -> String {
    let Some(ip) = ip else {
        return String::new();
    };
    let lower = ip.to_lowercase();
    if let Some(rest) = lower.strip_prefix("::ffff:") {
        if rest.split('.').count() == 4 && rest.split('.').all(|part| part.parse::<u16>().is_ok()) {
            return rest.to_owned();
        }
    }
    match ip.find('%') {
        Some(at) => ip[..at].to_owned(),
        None => ip.to_owned(),
    }
}

/// Whether an address is this computer itself.
pub fn is_loopback(ip: Option<&str>) -> bool {
    let ip = normalize_ip(ip);
    ip == "::1" || ip.starts_with("127.")
}

/// The four octets of an IPv4 address.
fn octets(ip: &str) -> Option<[u8; 4]> {
    let parts: Vec<&str> = ip.split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut out = [0u8; 4];
    for (index, part) in parts.iter().enumerate() {
        out[index] = part.parse().ok()?;
    }
    Some(out)
}

/// Whether an address is in Tailscale's ranges: 100.64.0.0/10, or fd7a:115c:a1e0::/48.
pub fn is_tailscale_ip(ip: Option<&str>) -> bool {
    let ip = normalize_ip(ip).to_lowercase();
    if let Some([a, b, _, _]) = octets(&ip) {
        return a == 100 && (64..=127).contains(&b);
    }
    let parts: Vec<&str> = ip.split(':').collect();
    parts.len() > 2 && parts[0] == "fd7a" && parts[1] == "115c" && parts[2] == "a1e0"
}

/// Whether an IPv4 address is on a private LAN: 10/8, 172.16/12 or 192.168/16.
pub fn is_private_lan(ip: &str) -> bool {
    match octets(&normalize_ip(Some(ip))) {
        Some([10, _, _, _]) => true,
        Some([172, second, _, _]) => (16..=31).contains(&second),
        Some([192, 168, _, _]) => true,
        _ => false,
    }
}

/// Whether an IPv4 address is a self-assigned link-local one (169.254/16).
pub fn is_link_local(ip: &str) -> bool {
    matches!(octets(&normalize_ip(Some(ip))), Some([169, 254, _, _]))
}

/// How early an interface is tried: Wi-Fi and Ethernet first, bridges and tunnels last.
pub fn interface_rank(name: &str) -> u8 {
    if name.starts_with("en") && name[2..].chars().all(|c| c.is_ascii_digit()) && name.len() > 2 {
        return 0;
    }
    for prefix in ["bridge", "utun", "vmnet", "vnic"] {
        if name.starts_with(prefix) {
            return 2;
        }
    }
    1
}

/// The addresses a phone may dial on the local network, best first, each once.
pub fn lan_addresses(interfaces: &[(String, String, bool, bool)]) -> Vec<String> {
    let mut found: Vec<(u8, String)> = Vec::new();
    for (name, address, is_v4, internal) in interfaces {
        if !*is_v4 || *internal {
            continue;
        }
        if is_tailscale_ip(Some(address)) || !is_private_lan(address) || is_link_local(address) {
            continue;
        }
        found.push((interface_rank(name), address.clone()));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let mut out: Vec<String> = Vec::new();
    for (_, ip) in found {
        if !out.contains(&ip) {
            out.push(ip);
        }
    }
    out
}

/// The status a `tailscale status --json` answer describes.
pub fn status_of(raw: &Value, installed: bool) -> Value {
    let self_ = &raw["Self"];
    let ips: Vec<Value> = self_["TailscaleIPs"].as_array().map_or_else(Vec::new, |list| {
        list.iter().filter_map(Value::as_str).map(|ip| Value::String(ip.to_owned())).collect()
    });
    let login = self_["UserID"]
        .as_u64()
        .and_then(|id| raw["User"].get(id.to_string())?.get("LoginName")?.as_str())
        .map(str::to_owned);
    let dns =
        self_["DNSName"].as_str().filter(|name| !name.is_empty()).map(|name| name.trim_end_matches('.').to_owned());
    let tailnet = raw["MagicDNSSuffix"].as_str().filter(|suffix| !suffix.is_empty()).map(str::to_owned);
    let mut out = json!({
        "installed": installed,
        "running": raw["BackendState"].as_str() == Some(RUNNING),
        "ips": ips,
    });
    if let Some(dns) = dns {
        out["dnsName"] = Value::String(dns);
    }
    if let Some(tailnet) = tailnet {
        out["tailnet"] = Value::String(tailnet);
    }
    if let Some(login) = login {
        out["loginName"] = Value::String(login);
    }
    out
}

/// The status when the CLI is missing.
pub fn absent_status() -> Value {
    json!({"installed": false, "running": false, "ips": []})
}

/// Whether a cached answer is still fresh.
pub fn fresh(at: u64, now: u64, window: u64) -> bool {
    now.saturating_sub(at) < window
}

/// The name a `whois --json` answer gives the peer.
pub fn whois_name(raw: &Value) -> String {
    raw["UserProfile"]["LoginName"]
        .as_str()
        .or_else(|| raw["Node"]["Name"].as_str())
        .filter(|name| !name.is_empty())
        .unwrap_or(PEER_NAME)
        .to_owned()
}

/// A split of an address list into IPv4 and IPv6.
pub fn split_family(ips: &[String]) -> (Vec<String>, Vec<String>) {
    let (v6, v4): (Vec<String>, Vec<String>) = ips.iter().cloned().partition(|ip| ip.contains(':'));
    (v4, v6)
}

/// The hosts a phone should know, in the order to try them (Tailscale's first only while it runs).
pub fn host_candidates(status: &Value, lan_ips: &[String]) -> Vec<(String, &'static str)> {
    let ips: Vec<String> = status["ips"]
        .as_array()
        .map_or_else(Vec::new, |list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect());
    let (v4, v6) = split_family(&ips);
    let dns: Vec<String> =
        status["dnsName"].as_str().filter(|name| !name.is_empty()).map(str::to_owned).into_iter().collect();
    let lan: Vec<String> = lan_ips.to_vec();
    let running = status["running"].as_bool() == Some(true);
    let mut list: Vec<(String, &'static str)> = Vec::new();
    let mut push = |hosts: &[String], kind: &'static str| {
        for host in hosts {
            list.push((host.clone(), kind));
        }
    };
    if running {
        push(&v4, "tailscale");
        push(&dns, "magicdns");
        push(&lan, "lan");
        push(&v6, "tailscale");
    } else {
        push(&lan, "lan");
        push(&v4, "tailscale");
        push(&dns, "magicdns");
        push(&v6, "tailscale");
    }
    let mut out: Vec<(String, &'static str)> = Vec::new();
    for (host, kind) in list {
        if !out.iter().any(|(seen, _)| *seen == host) {
            out.push((host, kind));
        }
    }
    out
}

/// The places a `tailscale` command may be, from a `PATH` split by the platform's separator.
pub fn cli_paths(path: &str, separator: char) -> Vec<String> {
    let mut out: Vec<String> = CANDIDATES.iter().map(|candidate| (*candidate).to_owned()).collect();
    for dir in path.split(separator).filter(|dir| !dir.is_empty()) {
        out.push(format!("{dir}/tailscale"));
    }
    out
}

/// A short label for a status.
pub fn status_label(status: &Value) -> &'static str {
    if status["installed"].as_bool() != Some(true) {
        return "Not installed";
    }
    if status["running"].as_bool() == Some(true) { "Running" } else { "Stopped" }
}

/// A host row.
pub fn host_row(host: &str, kind: &str) -> Value {
    json!({"host": host, "kind": kind, "known": KINDS.contains(&kind)})
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(hosts: usize, tailnet: usize, lan: usize) -> Vec<(&'static str, String)> {
    vec![
        ("hosts", count_label(hosts)),
        ("tailnet", count_label(tailnet)),
        ("lan", count_label(lan)),
        ("cache", count_label((CACHE_MS / 1_000) as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert_eq!(CACHE_MS, 30_000);
        assert_eq!(WHOIS_MS, 600_000);
        assert_eq!(CANDIDATES.len(), 3);
        assert_eq!(KINDS.len(), 3);
        assert_eq!(RUNNING, "Running");
        assert_eq!(PEER_NAME, "tailnet-peer");
        assert_eq!(normalize_ip(Some("::ffff:192.168.1.5")), "192.168.1.5");
        assert_eq!(normalize_ip(Some("fe80::1%en0")), "fe80::1");
        assert_eq!(normalize_ip(None), "");
        assert!(is_loopback(Some("127.0.0.1")));
        assert!(is_loopback(Some("::1")));
        assert!(!is_loopback(Some("10.0.0.1")));
        assert!(is_tailscale_ip(Some("100.64.0.1")));
        assert!(is_tailscale_ip(Some("100.127.255.255")));
        assert!(!is_tailscale_ip(Some("100.128.0.1")));
        assert!(!is_tailscale_ip(Some("100.63.0.1")));
        assert!(is_tailscale_ip(Some("fd7a:115c:a1e0::1")));
        assert!(!is_tailscale_ip(Some("fd00::1")));
        assert!(is_private_lan("10.1.2.3"));
        assert!(is_private_lan("172.16.0.1"));
        assert!(is_private_lan("172.31.255.255"));
        assert!(!is_private_lan("172.32.0.1"));
        assert!(is_private_lan("192.168.0.10"));
        assert!(!is_private_lan("8.8.8.8"));
        assert!(is_link_local("169.254.1.2"));
        assert!(!is_link_local("169.255.1.2"));
        assert_eq!(interface_rank("en0"), 0);
        assert_eq!(interface_rank("en"), 1);
        assert_eq!(interface_rank("eth0"), 1);
        assert_eq!(interface_rank("bridge0"), 2);
        assert_eq!(interface_rank("utun3"), 2);
    }

    #[test]
    fn lans() {
        let interfaces = vec![
            ("utun3".to_owned(), "192.168.9.9".to_owned(), true, false),
            ("en0".to_owned(), "192.168.1.20".to_owned(), true, false),
            ("en1".to_owned(), "10.0.0.5".to_owned(), true, false),
            ("en2".to_owned(), "169.254.1.1".to_owned(), true, false),
            ("en3".to_owned(), "100.64.0.1".to_owned(), true, false),
            ("en4".to_owned(), "8.8.8.8".to_owned(), true, false),
            ("en5".to_owned(), "::1".to_owned(), false, false),
            ("lo0".to_owned(), "127.0.0.1".to_owned(), true, true),
            ("en0".to_owned(), "192.168.1.20".to_owned(), true, false),
        ];
        assert_eq!(lan_addresses(&interfaces), ["10.0.0.5", "192.168.1.20", "192.168.9.9"]);
        assert!(lan_addresses(&[]).is_empty());
    }

    #[test]
    fn statuses() {
        let raw = json!({
            "BackendState": "Running",
            "Self": {"TailscaleIPs": ["100.101.102.103", "fd7a:115c:a1e0::1"], "DNSName": "mac.tailnet.ts.net.", "UserID": 7},
            "MagicDNSSuffix": "tailnet.ts.net",
            "User": {"7": {"LoginName": "ada@example.com"}}
        });
        let status = status_of(&raw, true);
        assert_eq!(status["running"], true);
        assert_eq!(status["dnsName"], "mac.tailnet.ts.net");
        assert_eq!(status["tailnet"], "tailnet.ts.net");
        assert_eq!(status["loginName"], "ada@example.com");
        assert_eq!(status["ips"].as_array().unwrap().len(), 2);
        let stopped = status_of(&json!({"BackendState": "Stopped"}), true);
        assert_eq!(stopped["running"], false);
        assert!(stopped.get("dnsName").is_none());
        assert_eq!(absent_status()["installed"], false);
        assert_eq!(status_label(&status), "Running");
        assert_eq!(status_label(&stopped), "Stopped");
        assert_eq!(status_label(&absent_status()), "Not installed");
    }

    #[test]
    fn freshness_and_peers() {
        assert!(fresh(1_000, 31_000, CACHE_MS));
        assert!(!fresh(1_000, 31_001, CACHE_MS));
        assert!(fresh(0, 0, WHOIS_MS));
        assert_eq!(whois_name(&json!({"UserProfile": {"LoginName": "ada@x"}, "Node": {"Name": "mac"}})), "ada@x");
        assert_eq!(whois_name(&json!({"Node": {"Name": "mac"}})), "mac");
        assert_eq!(whois_name(&json!({})), PEER_NAME);
        assert_eq!(whois_name(&json!({"Node": {"Name": ""}})), PEER_NAME);
        assert_eq!(split_family(&["10.0.0.1".to_owned(), "fd00::1".to_owned()]).0, ["10.0.0.1"]);
        assert_eq!(split_family(&["10.0.0.1".to_owned(), "fd00::1".to_owned()]).1.len(), 1);
    }

    #[test]
    fn candidates() {
        let running = json!({"running": true, "ips": ["100.1.1.1", "fd7a:115c:a1e0::1"], "dnsName": "mac.ts.net"});
        let lan = vec!["192.168.1.20".to_owned()];
        let hosts = host_candidates(&running, &lan);
        assert_eq!(hosts[0], ("100.1.1.1".to_owned(), "tailscale"));
        assert_eq!(hosts[1], ("mac.ts.net".to_owned(), "magicdns"));
        assert_eq!(hosts[2], ("192.168.1.20".to_owned(), "lan"));
        assert_eq!(hosts[3].1, "tailscale");
        let stopped = json!({"running": false, "ips": ["100.1.1.1"], "dnsName": "mac.ts.net"});
        let hosts = host_candidates(&stopped, &lan);
        assert_eq!(hosts[0], ("192.168.1.20".to_owned(), "lan"));
        assert_eq!(hosts[1].1, "tailscale");
        let duplicated = json!({"running": true, "ips": ["1.2.3.4"], "dnsName": "1.2.3.4"});
        assert_eq!(host_candidates(&duplicated, &[]).len(), 1);
        let paths = cli_paths("/usr/bin:/bin", ':');
        assert!(paths.contains(&"/bin/tailscale".to_owned()));
        assert_eq!(paths[0], CANDIDATES[0]);
        assert_eq!(host_row("100.1.1.1", "tailscale")["known"], true);
        assert_eq!(host_row("x", "other")["known"], false);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(3, 2, 1).len(), 4);
    }
}
