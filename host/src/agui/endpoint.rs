//! The remote AG-UI endpoint a bot points at: where its runs are posted and the optional bearer token.
//!
//! HTTPS anywhere, and HTTP only on this computer or at a private address the person listed. A private
//! address is refused unless [`allowlist::Allowed`] names it exactly; the addresses that hold Codync's
//! own cloud credentials are never allowed. The values reach the host-side ACP adapter as environment
//! and live in the vault like every other agent key.

use super::allowlist::{self, Allowed};
use crate::egress::Reach;
use anyhow::{Result, anyhow, bail};
use reqwest::Url;

/// The endpoint URL, saved from the agent's settings (`setAgentEnv`).
pub const URL_ENV: &str = "CODYNC_AGUI_URL";
/// The optional bearer token the endpoint takes.
pub const TOKEN_ENV: &str = "CODYNC_AGUI_TOKEN";
/// The private hosts the person allows, comma separated; read by `agui-acp`.
pub const ALLOWED_ENV: &str = "CODYNC_AGUI_ALLOWED_HOSTS";
/// The addresses holding Codync's own cloud credentials, comma separated; read by `agui-acp`.
pub const CLOUD_ENV: &str = "CODYNC_AGUI_CLOUD_HOSTS";

/// The endpoint and token from this process's environment.
pub fn from_env() -> Result<(Url, Option<String>)> {
    let value = std::env::var(URL_ENV).unwrap_or_default();
    let value = value.trim();
    if value.is_empty() {
        return Err(anyhow!(
            "This bot's AG-UI agent has no endpoint. Open Extensions > AG-UI agent and save the endpoint URL."
        ));
    }
    let allowed = Allowed::from_entries(&env_entries(ALLOWED_ENV), &cloud_entries())?;
    let endpoint = parse_endpoint(value, "The AG-UI endpoint URL", &allowed)?;
    let token = std::env::var(TOKEN_ENV).unwrap_or_default();
    let token = token.trim();
    Ok((endpoint, (!token.is_empty()).then(|| token.to_owned())))
}

/// An endpoint as saved: HTTPS, or HTTP on this computer or a listed private address, and no
/// credentials, query or fragment.
pub fn parse_endpoint(value: &str, label: &str, allowed: &Allowed) -> Result<Url> {
    let value = value.trim();
    let url = Url::parse(value)
        .map_err(|_| anyhow!("{label} must be an absolute HTTP(S) URL, such as https://agent.example/agui"))?;
    let userinfo = value
        .split_once("://")
        .is_some_and(|(_, rest)| rest.split(['/', '?', '#']).next().is_some_and(|authority| authority.contains('@')));
    if userinfo
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        bail!("{label} must not contain credentials, a query or a fragment");
    }
    let Some(host) = allowlist::host_of(&url) else {
        bail!("{label} must name a host, such as https://agent.example/agui");
    };
    if allowed.is_cloud(&url) {
        bail!("{label} points at {host}, which holds Codync's own cloud credentials; choose another endpoint");
    }
    let loopback = allowlist::is_loopback_host(&host);
    let reach = if loopback { Reach::Private } else { allowlist::reach_of(&host) };
    if reach == Reach::Forbidden {
        bail!("{label} points at a link-local or reserved address, which can never be an agent endpoint");
    }
    if reach == Reach::Private && !allowed.allows(&url) {
        bail!("{label} is a private address. Add {host} to Settings > Allowed agent endpoints first");
    }
    if !(url.scheme() == "https" || (url.scheme() == "http" && reach == Reach::Private)) {
        bail!("{label} requires HTTPS, except HTTP on localhost, a loopback IP or a private address you listed");
    }
    Ok(url)
}

fn env_entries(name: &str) -> Vec<String> {
    std::env::var(name)
        .map(|value| value.split(',').map(str::trim).filter(|entry| !entry.is_empty()).map(str::to_owned).collect())
        .unwrap_or_default()
}

fn cloud_entries() -> Vec<String> {
    let mut cloud = allowlist::builtin_cloud_hosts();
    cloud.extend(env_entries(CLOUD_ENV));
    cloud
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowed(entries: &[&str]) -> Allowed {
        let entries: Vec<String> = entries.iter().map(|entry| (*entry).to_owned()).collect();
        Allowed::from_entries(&entries, &allowlist::builtin_cloud_hosts()).expect("the list is valid")
    }

    #[test]
    fn https_anywhere_and_http_on_this_computer_are_accepted() {
        let allowed = allowed(&[]);
        for endpoint in [
            "https://agent.example/agui",
            "https://agent.example:8443/run/",
            "http://localhost:8000/agui",
            "http://127.0.0.2:8000",
            "http://[::1]:8000/",
        ] {
            assert!(parse_endpoint(endpoint, "The endpoint", &allowed).is_ok(), "{endpoint}");
        }
    }

    #[test]
    fn insecure_or_ambiguous_endpoints_are_refused() {
        let allowed = allowed(&[]);
        for endpoint in [
            "http://agent.example/agui",
            "http://192.168.1.10:8000",
            "http://agents.internal/agui",
            "http://localhost.example",
            "ftp://localhost",
            "/relative",
            "https://user:secret@agent.example",
            "https://agent.example?key=secret",
            "https://agent.example/#fragment",
        ] {
            assert!(parse_endpoint(endpoint, "The endpoint", &allowed).is_err(), "accepted {endpoint}");
        }
    }

    #[test]
    fn a_listed_private_address_runs_even_over_http() {
        let allowed = allowed(&["10.0.0.42:9000", "agents.internal"]);
        assert!(parse_endpoint("http://10.0.0.42:9000/agui", "The endpoint", &allowed).is_ok());
        assert!(parse_endpoint("https://agents.internal/agui", "The endpoint", &allowed).is_ok());
        assert!(
            parse_endpoint("http://10.0.0.42:9001/agui", "The endpoint", &allowed).is_err(),
            "another port isn't listed"
        );
        assert!(
            parse_endpoint("https://10.0.0.43/agui", "The endpoint", &allowed).is_err(),
            "a private address nobody listed is refused"
        );
        let lookalike = allowed(&["10.0.0.4"]);
        assert!(
            parse_endpoint("https://10.0.0.42/agui", "The endpoint", &lookalike).is_err(),
            "a prefix or suffix look-alike doesn't match"
        );
    }

    #[test]
    fn a_link_local_or_reserved_address_is_refused_even_when_listed() {
        let allowed = allowed(&["169.254.169.254"]);
        assert!(parse_endpoint("http://169.254.169.254/latest/", "The endpoint", &allowed).is_err());
    }

    #[test]
    fn the_cloud_credential_host_is_refused_whatever_the_list_says() {
        // An empty list still carries the built-in clouds, and naming one in the list is refused on save.
        let allowed = allowed(&[]);
        let error = parse_endpoint("https://api.codync.dev/agui", "The endpoint", &allowed)
            .expect_err("the cloud host is refused")
            .to_string();
        assert!(error.contains("cloud credentials"), "{error}");
    }
}
