//! The private agent endpoints a person allows by name, and the addresses no list can open.
//!
//! Ported from OpenBot's "Bring your own agent" (`AGENT_ENDPOINT_ALLOWED_HOSTS`): a host on its own
//! covers any port on that host, a host with a port pins that port, and matching is exact with no
//! wildcards or suffixes. An entry written as a URL or containing `*` is refused, naming the entry.
//! The addresses that hold this computer's own cloud credentials are refused whatever the list says.

use crate::environment::Environment;
use crate::store::Store;
use anyhow::{Result, bail};
use reqwest::Url;
use std::net::IpAddr;

use crate::egress::Reach;

/// A host, optionally pinned to one port.
#[derive(Clone, Debug, PartialEq, Eq)]
struct AllowedHost {
    host: String,
    /// `None` covers every port on the host.
    port: Option<u16>,
}

impl AllowedHost {
    fn text(&self) -> String {
        match self.port {
            None if self.host.contains(':') => format!("[{}]", self.host),
            None => self.host.clone(),
            Some(port) if self.host.contains(':') => format!("[{}]:{port}", self.host),
            Some(port) => format!("{}:{port}", self.host),
        }
    }
}

/// The private hosts this computer allows, and the addresses it never reaches as an agent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Allowed {
    hosts: Vec<AllowedHost>,
    cloud: Vec<AllowedHost>,
}

impl Allowed {
    /// Parses `entries` against `cloud`, refusing an entry that is malformed or holds Codync's own
    /// cloud credentials.
    pub fn from_entries(entries: &[String], cloud: &[String]) -> Result<Self> {
        let cloud: Vec<AllowedHost> = cloud
            .iter()
            .map(|raw| entry(raw.as_str()))
            .collect::<Result<Vec<_>>>()
            .map_err(|error| anyhow::anyhow!("The cloud credentials address couldn't be read: {error}"))?;
        let mut hosts = Vec::new();
        for raw in entries {
            let allowed = entry(raw)?;
            if cloud.iter().any(|cloud| allowed.covers(cloud)) {
                bail!(
                    "The allowed agent endpoints list can't include `{}`: it holds Codync's own cloud credentials.",
                    raw.trim()
                );
            }
            if !hosts.contains(&allowed) {
                hosts.push(allowed);
            }
        }
        Ok(Self { hosts, cloud })
    }

    /// The list saved in this computer's settings, and every address it holds credentials for.
    pub fn for_store(store: &Store) -> Result<Self> {
        let settings = crate::server_settings::Settings::load(store);
        Self::from_entries(&settings.allowed_agent_endpoints, &cloud_hosts(store))
    }

    /// Whether `url` is one the list allows.
    pub fn allows(&self, url: &Url) -> bool {
        let Some(host) = host_of(url) else { return false };
        self.hosts.iter().any(|allowed| allowed.covers(&AllowedHost { host: host.clone(), port: url_port(url) }))
    }

    /// Whether `url` is an address this computer holds its own cloud credentials for.
    pub fn is_cloud(&self, url: &Url) -> bool {
        let Some(host) = host_of(url) else { return false };
        self.cloud.iter().any(|cloud| cloud.covers(&AllowedHost { host: host.clone(), port: url_port(url) }))
    }
}

impl AllowedHost {
    /// Whether this entry reaches every address of `other`: a host alone covers every port, and a
    /// pinned port must match.
    fn covers(&self, other: &Self) -> bool {
        self.host == other.host && (self.port.is_none() || self.port == other.port)
    }
}

/// Validates `entries` and returns them as saved: trimmed, lower case, no duplicate.
pub fn validate(entries: &[String], cloud: &[String]) -> Result<Vec<String>> {
    Ok(Allowed::from_entries(entries, cloud)?.hosts.iter().map(AllowedHost::text).collect())
}

/// Every address this computer holds Codync cloud credentials for: both built-in clouds and the
/// one in use, with the port it runs on.
pub fn cloud_hosts(store: &Store) -> Vec<String> {
    let mut hosts = builtin_cloud_hosts();
    if let Some(host) = crate::remote::cloud_credential_host(store) {
        hosts.push(host);
    }
    hosts.sort();
    hosts.dedup();
    hosts
}

/// The built-in clouds, which a build always holds credentials for.
pub fn builtin_cloud_hosts() -> Vec<String> {
    [Environment::Main, Environment::Dev]
        .iter()
        .filter_map(|environment| Url::parse(environment.cloud_url()).ok())
        .filter_map(|url| host_and_port(&url))
        .collect()
}

/// A URL's host and the port it runs on.
pub fn host_and_port(url: &Url) -> Option<String> {
    let host = host_of(url)?;
    match url.port_or_known_default() {
        None => Some(host),
        Some(port) if host.contains(':') => Some(format!("[{host}]:{port}")),
        Some(port) => Some(format!("{host}:{port}")),
    }
}

/// The host in a URL, without brackets, lower case.
pub fn host_of(url: &Url) -> Option<String> {
    let host = url.host_str()?;
    Some(host.trim_matches(['[', ']']).trim_end_matches('.').to_ascii_lowercase())
}

fn url_port(url: &Url) -> Option<u16> {
    url.port_or_known_default()
}

/// A host name, or a host with a port, as a person writes it.
fn entry(raw: &str) -> Result<AllowedHost> {
    let value = raw.trim();
    if value.is_empty() {
        bail!("The allowed agent endpoints list can't include an empty entry: write a host or host:port.");
    }
    if value.contains('*') {
        bail!(
            "The allowed agent endpoints list can't include `{value}`: wildcards aren't allowed; name the exact host."
        );
    }
    if url_shaped(value) {
        bail!(
            "The allowed agent endpoints list can't include `{value}`: write a host, not a URL, such as agents.internal or 10.0.0.42:9000."
        );
    }
    let (host, port) = split_host(value)?;
    let host = host_name(host, value)?;
    Ok(AllowedHost { host, port })
}

fn url_shaped(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    value.contains("://")
        || value.contains(['/', '?', '#', '@', '\\'])
        || ["http:", "https:", "ws:", "wss:", "ftp:"].iter().any(|scheme| lower.starts_with(scheme))
}

/// The host and optional port in `value`, accepting bracketed IPv6.
fn split_host(value: &str) -> Result<(&str, Option<u16>)> {
    let (host, rest) = if let Some(rest) = value.strip_prefix('[') {
        rest.split_once(']').ok_or_else(|| {
            anyhow::anyhow!(
                "The allowed agent endpoints list can't include `{value}`: close the IPv6 address with `]`."
            )
        })?
    } else if value.matches(':').count() > 1 {
        bail!(
            "The allowed agent endpoints list can't include `{value}`: put an IPv6 address in brackets, such as [::1]:8000."
        );
    } else if let Some((host, port)) = value.split_once(':') {
        return Ok((host, Some(port_number(port, value)?)));
    } else {
        (value, "")
    };
    match rest.strip_prefix(':') {
        Some(port) => Ok((host, Some(port_number(port, value)?))),
        None if rest.is_empty() => Ok((host, None)),
        None => bail!(
            "The allowed agent endpoints list can't include `{value}`: write a host or host:port, such as agents.internal or 10.0.0.42:9000."
        ),
    }
}

fn port_number(port: &str, value: &str) -> Result<u16> {
    port.parse::<u16>().ok().filter(|port| *port > 0).ok_or_else(|| {
        anyhow::anyhow!(
            "The allowed agent endpoints list can't include `{value}`: the port must be a number from 1 to 65535."
        )
    })
}

fn host_name(host: &str, value: &str) -> Result<String> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok(ip.to_string());
    }
    let valid = !host.is_empty()
        && host.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && !host.starts_with('.')
        && !host.ends_with('.')
        && !host.contains("..");
    if !valid {
        bail!(
            "The allowed agent endpoints list can't include `{value}`: write a host or host:port, such as agents.internal or 10.0.0.42:9000."
        );
    }
    Ok(host.to_ascii_lowercase())
}

/// Whether a host is this computer: `localhost` or a loopback IP.
pub fn is_loopback_host(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost") || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// What a host reaches: an IP's class from the egress rules, or, for a name we cannot resolve here,
/// private when it has no dot or belongs to a local suffix. Loopback is checked first by the caller.
pub(crate) fn reach_of(host: &str) -> Reach {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return crate::egress::reach(ip);
    }
    let name = host.trim_end_matches('.').to_ascii_lowercase();
    if name == "localhost"
        || !name.contains('.')
        || [".localhost", ".local", ".internal", ".home.arpa", ".lan", ".home", ".corp"]
            .iter()
            .any(|suffix| name.ends_with(suffix))
    {
        Reach::Private
    } else {
        Reach::Public
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowed(entries: &[&str]) -> Allowed {
        let entries: Vec<String> = entries.iter().map(|entry| (*entry).to_owned()).collect();
        Allowed::from_entries(&entries, &[]).expect("the list is valid")
    }

    fn url(value: &str) -> Url {
        Url::parse(value).expect("the test URL parses")
    }

    #[test]
    fn a_host_without_a_port_covers_every_port_and_a_pinned_port_covers_only_that_one() {
        let any_port = allowed(&["agents.internal"]);
        assert!(any_port.allows(&url("https://agents.internal/agui")));
        assert!(any_port.allows(&url("https://agents.internal:9000/agui")));

        let pinned = allowed(&["agents.internal:9000"]);
        assert!(pinned.allows(&url("https://agents.internal:9000/agui")));
        assert!(!pinned.allows(&url("https://agents.internal:9001/agui")));
    }

    #[test]
    fn matching_is_exact_without_suffixes_or_wildcards() {
        let list = allowed(&["example.com"]);
        assert!(!list.allows(&url("https://evil-example.com/agui")), "a suffix look-alike isn't the host");
        assert!(!list.allows(&url("https://example.com.evil.test/agui")), "a longer name isn't the host");
        assert!(!list.allows(&url("https://sub.example.com/agui")), "a subdomain isn't the host");
    }

    #[test]
    fn a_url_and_a_wildcard_are_refused_naming_the_entry() {
        for entry in ["https://agents.internal", "agents.internal/agui", "*.internal"] {
            let entries = vec![entry.to_owned()];
            let error = Allowed::from_entries(&entries, &[]).expect_err("the entry is refused").to_string();
            assert!(error.contains(entry), "the refusal names the entry: {error}");
        }
    }

    #[test]
    fn the_cloud_credential_addresses_are_refused_however_the_list_is_written() {
        let cloud = vec!["api.codync.dev:443".to_owned(), "127.0.0.1:8787".to_owned()];
        for entry in ["api.codync.dev", "API.CODYN.DEV", "api.codync.dev:443", "127.0.0.1", "127.0.0.1:8787"] {
            let entries = vec![entry.to_owned()];
            assert!(
                Allowed::from_entries(&entries, &cloud).is_err(),
                "{entry} reaches an address holding cloud credentials"
            );
        }
        for entry in ["api.codync.dev:9000", "127.0.0.1:9000"] {
            assert!(
                Allowed::from_entries(&[entry.to_owned()], &cloud).is_ok(),
                "{entry} is another port, so another service"
            );
        }
    }

    #[test]
    fn an_ipv6_address_is_written_in_brackets_and_a_bare_one_is_refused() {
        let list = allowed(&["[::1]:8000"]);
        assert!(list.allows(&url("http://[::1]:8000/agui")));
        let entries = vec!["::1".to_owned()];
        assert!(Allowed::from_entries(&entries, &[]).is_err());
    }

    #[test]
    fn addresses_are_classified_by_the_egress_rules_and_names_by_their_suffix() {
        for host in ["10.0.0.42", "192.168.1.10", "100.64.0.1", "fd00::1", "agents.internal", "printer.local", "nas"] {
            assert_eq!(reach_of(host), Reach::Private, "{host} is private");
        }
        for host in ["agent.example", "example.com", "8.8.8.8", "2606:4700::1111"] {
            assert_eq!(reach_of(host), Reach::Public, "{host} is public");
        }
        for host in ["169.254.169.254", "fe80::1", "224.0.0.1"] {
            assert_eq!(reach_of(host), Reach::Forbidden, "{host} is never reachable");
        }
        assert!(is_loopback_host("localhost"));
        assert!(is_loopback_host("127.0.0.1"));
        assert!(is_loopback_host("::1"));
        assert!(!is_loopback_host("agents.internal"));
    }

    #[test]
    fn validation_returns_the_canonical_list_without_duplicates() {
        let entries = vec!["Agents.Internal".to_owned(), "agents.internal".to_owned(), "10.0.0.42:9000".to_owned()];
        assert_eq!(validate(&entries, &[]).unwrap().join(","), "agents.internal,10.0.0.42:9000");
    }
}
