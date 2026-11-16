//! Design systems the user brought in from a public site (`design::brand`).
//!
//! They live in this host's kv store next to Codync's built-ins and are offered by
//! `designSystems` after them, so a client's picker and every bot save see one catalog.
//! The brief is a `DESIGN.md`-style contract the agent follows, never sent to clients.

use crate::store::Store;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

/// One imported system, stored under `design.custom.<id>`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Custom {
    pub id: String,
    pub name: String,
    pub description: String,
    pub swatch: Swatch,
    /// The compact brief added to a bot's profile; never sent to clients.
    #[serde(default, skip_serializing)]
    pub brief: String,
    /// The page it was read from, when it came from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
}

/// The colors a client shows in the picker.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Swatch {
    pub background: String,
    pub surface: String,
    pub text: String,
    pub accent: String,
}

const PREFIX: &str = "design.custom.";

/// Imported systems kept on this host: enough for a few sites, not a catalog.
pub const MAX: usize = 40;

pub fn key(id: &str) -> String {
    format!("{PREFIX}{id}")
}

/// The system `id` names, if it was imported here.
pub fn get(store: &Store, id: &str) -> Option<Custom> {
    store.kv_get(&key(id)).and_then(|text| serde_json::from_str(&text).ok())
}

/// Every imported system, by name.
pub fn list(store: &Store) -> Vec<Custom> {
    let mut systems: Vec<Custom> = store
        .kv_prefix(PREFIX)
        .iter()
        .filter_map(|k| store.kv_get(&k))
        .filter_map(|t| serde_json::from_str(&t).ok())
        .collect();
    systems.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
    systems
}

/// Saves `system`, replacing one with its id; refuses a full catalog.
pub fn save(store: &Store, system: &Custom) -> Result<()> {
    if get(store, &system.id).is_none() && list(store).len() >= MAX {
        bail!("this computer can hold at most {MAX} imported design systems");
    }
    // The brief is kept here but never sent to a client (it skips serialization), so it's added back by hand.
    let mut value = serde_json::to_value(system)?;
    value["brief"] = system.brief.clone().into();
    store.kv_set(&key(&system.id), &value.to_string())
}

/// A short id from a site's name, unique enough to stand alone in `BotConfig::design_system`.
pub fn new_id(name: &str) -> String {
    let mut slug = String::new();
    for ch in name.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
        if slug.len() >= 24 {
            break;
        }
    }
    let slug = slug.trim_matches('-');
    let suffix = uuid::Uuid::new_v4().simple().to_string();
    let suffix = &suffix[..4];
    if slug.is_empty() { format!("brand-{suffix}") } else { format!("brand-{slug}-{suffix}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn system(id: &str, name: &str) -> Custom {
        Custom {
            id: id.into(),
            name: name.into(),
            description: "Imported from example.com".into(),
            swatch: Swatch {
                background: "#ffffff".into(),
                surface: "#f4f4f4".into(),
                text: "#141414".into(),
                accent: "#ff4d00".into(),
            },
            brief: "Design system: Example".into(),
            source_url: Some("https://example.com".into()),
        }
    }

    #[test]
    fn imported_systems_round_trip_and_never_send_their_brief() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        save(&store, &system("brand-a", "Alfa")).expect("save");
        save(&store, &system("brand-b", "Beta")).expect("save");
        assert_eq!(get(&store, "brand-a").expect("a").name, "Alfa");
        assert_eq!(get(&store, "brand-a").expect("a").brief, "Design system: Example", "the brief is kept");
        let names: Vec<String> = list(&store).into_iter().map(|s| s.name).collect();
        assert_eq!(names, ["Alfa", "Beta"]);
        let shown = serde_json::to_string(&list(&store)[0]).expect("json");
        assert!(!shown.contains("brief"), "{shown}");
        assert!(shown.contains("\"swatch\""), "{shown}");
    }

    #[test]
    fn ids_are_slugs_with_a_short_suffix() {
        let id = new_id("Acme Corp.");
        assert!(id.starts_with("brand-acme-corp-"), "{id}");
        assert!(id.len() <= 32, "{id}");
        assert!(new_id("***").starts_with("brand-"));
    }
}
