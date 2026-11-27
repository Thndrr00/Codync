//! The user's own web services, opened in windows of the app: Penpot, Gitea, Karakeep and Outline.
//! Each needs its own database, so the host doesn't run them; it keeps the address of each, and a
//! window shows it. Penpot's window came first, beside n8n's editor, and the rest follow it.

use crate::LockExt;
use crate::store::Store;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// The services with a window, in the rail's order: the id used everywhere, and the name.
pub const SERVICES: &[(&str, &str)] = &[
    ("penpot", "Penpot"),
    ("gitea", "Gitea"),
    ("karakeep", "Karakeep"),
    ("outline", "Outline"),
    ("vaultwarden", "Vaultwarden"),
    ("immich", "Immich"),
    ("uptime-kuma", "Uptime Kuma"),
    ("linkding", "Linkding"),
];

/// `service.<id>.url` holds one.
fn key(service: &str) -> String {
    format!("service.{service}.url")
}

#[derive(Default)]
pub struct Services {
    urls: Mutex<BTreeMap<&'static str, String>>,
}

impl Services {
    pub fn new(store: &Store) -> Self {
        let urls = SERVICES.iter().filter_map(|(id, _)| store.kv_get(&key(id)).map(|url| (*id, url))).collect();
        Self { urls: Mutex::new(urls) }
    }

    /// What clients show: each service's address, when it has one.
    pub fn state(&self) -> Value {
        let urls = self.urls.locked();
        let services: serde_json::Map<String, Value> =
            SERVICES.iter().map(|(id, _)| ((*id).to_owned(), urls.get(id).map_or(Value::Null, |url| json!(url)))).collect();
        json!({ "services": services })
    }

    /// Saves one service's address; an empty one clears it.
    pub fn set_url(&self, store: &Store, service: &str, url: &str) -> Result<Value> {
        let Some((id, _)) = SERVICES.iter().find(|(id, _)| *id == service) else {
            let names: Vec<&str> = SERVICES.iter().map(|(id, _)| *id).collect();
            bail!("`{service}` isn't one of the services: {}", names.join(", "));
        };
        let url = url.trim();
        if url.is_empty() {
            store.kv_delete(&key(id))?;
            self.urls.locked().remove(id);
            return Ok(self.state());
        }
        let parsed = url::Url::parse(url).with_context(|| format!("`url` must be a full address, like https://{id}.example.com"))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            bail!("`url` must start with http:// or https://");
        }
        let url = parsed.to_string();
        store.kv_set(&key(id), &url)?;
        self.urls.locked().insert(id, url);
        Ok(self.state())
    }

    /// The address the window opens, if it is set.
    pub fn url(&self, service: &str) -> Option<String> {
        self.urls.locked().get(service).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_service_keeps_its_own_address() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("a store in memory");
        let services = Services::new(&store);
        assert!(services.set_url(&store, "not-a-service", "https://x.test").is_err(), "unknown services are refused");
        assert!(services.set_url(&store, "gitea", "gitea.example.com").is_err(), "a bare host isn't an address");
        assert!(services.set_url(&store, "gitea", "file:///etc/passwd").is_err(), "only http and https");
        services.set_url(&store, "gitea", " https://git.example.com/ ").expect("a real address");
        services.set_url(&store, "penpot", "https://design.example.com").expect("a real address");
        assert_eq!(services.state()["services"]["gitea"], "https://git.example.com/");
        assert_eq!(services.state()["services"]["penpot"], "https://design.example.com");
        assert_eq!(services.state()["services"]["outline"], Value::Null);
        assert_eq!(services.url("gitea").as_deref(), Some("https://git.example.com/"));
        services.set_url(&store, "gitea", "").expect("clearing it");
        assert_eq!(services.state()["services"]["gitea"], Value::Null);
        assert_eq!(store.kv_get(&key("gitea")), None);
    }
}
