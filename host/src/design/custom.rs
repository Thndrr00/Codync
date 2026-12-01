//! Design systems the user brought in from a public site (`design::brand`) or built with
//! `mergeDesignSystem`.
//!
//! They live in this host's kv store next to Codync's built-ins and are offered by
//! `designSystems` after them, so a client's picker and every bot save see one catalog.
//! The brief is a `DESIGN.md`-style contract the agent follows, never sent to clients.
//!
//! Every save keeps the previous state as a version (`design.custom.<id>.versions`, the newest
//! ten), so `systemVersions` can show the history and `restoreSystem` can go back without the
//! project losing the current edit.

use super::tokens::Patch;
use crate::store::{Store, now_ms};
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;
use std::sync::Mutex;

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
    /// Color, type and shape values merged over the base system (`mergeDesignSystem`).
    #[serde(default, skip_serializing_if = "Patch::is_empty")]
    pub overrides: Patch,
    /// The palette `designTokens {theme: "dark"}` answers for this system.
    #[serde(default, skip_serializing_if = "Patch::is_empty")]
    pub dark: Patch,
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
/// Versions kept per system; the oldest falls off when an eleventh save lands.
pub const MAX_VERSIONS: usize = 10;

/// One saved state of an imported system.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// When the state was replaced, epoch ms; also the handle `restoreSystem` takes.
    pub at: i64,
    pub system: Value,
}

/// Versions are read, written and saved one id at a time; a lock keeps two saves from crossing
/// their history. It is process-wide because the kv store is.
static VERSIONS: Mutex<()> = Mutex::new(());

pub fn key(id: &str) -> String {
    format!("{PREFIX}{id}")
}

fn versions_key(id: &str) -> String {
    format!("{PREFIX}{id}.versions")
}

/// The system `id` names, if it was imported here.
pub fn get(store: &Store, id: &str) -> Option<Custom> {
    store.kv_get(&key(id)).and_then(|text| serde_json::from_str(&text).ok())
}

/// Every imported system, by name. Version rows share the `design.custom.` prefix, so they are
/// skipped by name instead of by parse failure.
pub fn list(store: &Store) -> Vec<Custom> {
    let mut systems: Vec<Custom> = store
        .kv_prefix(PREFIX)
        .into_iter()
        .filter(|k| !k.ends_with(".versions"))
        .filter_map(|k| store.kv_get(&k))
        .filter_map(|t| serde_json::from_str(&t).ok())
        .collect();
    systems.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.id.cmp(&b.id)));
    systems
}

/// Saves `system`, replacing one with its id; refuses a full catalog. The state that was saved
/// before becomes a version, so the current edit never erases the last good one.
pub fn save(store: &Store, system: &Custom) -> Result<()> {
    let _guard = VERSIONS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if get(store, &system.id).is_none() && list(store).len() >= MAX {
        bail!("this computer can hold at most {MAX} imported design systems");
    }
    if let Some(previous) = get(store, &system.id) {
        record(store, &previous)?;
    }
    store.kv_set(&key(&system.id), &stored(system)?.to_string())
}

/// The system's full state, including the brief a client never sees.
fn stored(system: &Custom) -> Result<Value> {
    let mut value = serde_json::to_value(system)?;
    value["brief"] = system.brief.clone().into();
    Ok(value)
}

/// Adds `system` to its history, newest first, dropping what is past the cap.
fn record(store: &Store, system: &Custom) -> Result<()> {
    let mut history = raw_versions(store, &system.id);
    let at = history.iter().map(|snapshot| snapshot.at).max().unwrap_or(0).max(now_ms());
    let at = if history.iter().any(|snapshot| snapshot.at == at) { at + 1 } else { at };
    history.insert(0, Snapshot { at, system: stored(system)? });
    history.truncate(MAX_VERSIONS);
    store.kv_set(&versions_key(&system.id), &serde_json::to_string(&history)?)
}

/// The stored history as it is kept, newest first.
fn raw_versions(store: &Store, id: &str) -> Vec<Snapshot> {
    store
        .kv_get(&versions_key(id))
        .and_then(|text| serde_json::from_str::<Vec<Snapshot>>(&text).ok())
        .unwrap_or_default()
}

/// The history `systemVersions` answers: newest first, with what a picker shows and no brief.
pub fn versions(store: &Store, id: &str) -> Vec<Value> {
    raw_versions(store, id)
        .into_iter()
        .filter_map(|snapshot| {
            let system: Custom = serde_json::from_value(snapshot.system).ok()?;
            Some(json!({
                "at": snapshot.at,
                "id": system.id,
                "name": system.name,
                "description": system.description,
                "swatch": system.swatch,
                "overrides": system.overrides,
                "dark": system.dark,
            }))
        })
        .collect()
}

/// Puts the version saved at `at` back, keeping the state it replaces in the history too.
pub fn restore(store: &Store, id: &str, at: i64) -> Result<Custom> {
    let snapshot = raw_versions(store, id)
        .into_iter()
        .find(|snapshot| snapshot.at == at)
        .map(|snapshot| snapshot.system)
        .ok_or_else(|| anyhow::anyhow!("{id} has no version saved at {at}"))?;
    let system: Custom =
        serde_json::from_value(snapshot).map_err(|error| anyhow::anyhow!("version {at} of {id}: {error}"))?;
    save(store, &system)?;
    Ok(system)
}

/// Removes an imported system and its history (`deleteBrandKit`).
pub fn delete(store: &Store, id: &str) -> Result<()> {
    let _guard = VERSIONS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    store.kv_delete(&versions_key(id))?;
    store.kv_delete(&key(id))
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

/// A stable id for a folder imported from this computer: its name as a slug and a short hash of its
/// path. Choosing the same folder again updates that system, while two folders with one name stay
/// apart instead of replacing each other.
pub(crate) fn folder_id(path: &Path) -> String {
    let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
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
    let slug = if slug.is_empty() { "folder" } else { slug };
    format!("folder-{slug}-{}", path_hash(&path.to_string_lossy()))
}

/// A 32-bit FNV-1a hash, so the id stays the same across restarts and releases.
fn path_hash(path: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in path.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:08x}", (hash >> 32) as u32)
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
            overrides: Patch::default(),
            dark: Patch::default(),
        }
    }

    #[test]
    fn imported_systems_round_trip_and_never_send_their_brief() {
        let store = Store::open(Path::new(":memory:")).expect("store");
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

    #[test]
    fn a_folder_id_is_stable_and_keeps_equal_names_apart() {
        let id = folder_id(Path::new("/work/brand"));
        assert_eq!(id, folder_id(Path::new("/work/brand")));
        assert!(id.starts_with("folder-brand-"), "{id}");
        assert_ne!(id, folder_id(Path::new("/other/brand")));
        assert!(folder_id(Path::new("***")).starts_with("folder-folder-"));
    }

    #[test]
    fn every_save_keeps_the_previous_state_and_the_cap_drops_the_oldest() {
        let store = Store::open(Path::new(":memory:")).expect("store");
        for step in 0..12 {
            let mut next = system("brand-a", "Alfa");
            next.description = format!("Step {step}");
            save(&store, &next).expect("save");
        }
        let history = versions(&store, "brand-a");
        assert_eq!(history.len(), MAX_VERSIONS);
        assert_eq!(history[0]["description"], "Step 10", "the newest replaced state comes first");
        assert_eq!(history[MAX_VERSIONS - 1]["description"], "Step 1");
        assert_eq!(get(&store, "brand-a").expect("current").description, "Step 11");
    }

    #[test]
    fn restoring_a_version_saves_it_as_the_current_one_and_keeps_the_one_it_replaced() {
        let store = Store::open(Path::new(":memory:")).expect("store");
        let mut first = system("brand-a", "Alfa");
        first.description = "First".into();
        save(&store, &first).expect("save");
        let mut second = system("brand-a", "Alfa");
        second.description = "Second".into();
        save(&store, &second).expect("save");
        let old = versions(&store, "brand-a")[0]["at"].as_i64().expect("an at");
        let restored = restore(&store, "brand-a", old).expect("restore");
        assert_eq!(restored.description, "First");
        assert_eq!(get(&store, "brand-a").expect("current").description, "First");
        let history = versions(&store, "brand-a");
        assert!(history.iter().any(|snapshot| snapshot["description"] == "Second"), "the replaced state is kept");
    }
}
