//! The keys the design integrations read, and the masked status Settings shows.
//!
//! Linear, Notion and Figma each keep one API key in the credential vault, at `linear.key`,
//! `notion.key` and `figma.key`; GitHub keeps its own token (`github`, `setGitHubToken`), so this
//! module never writes a second one. `integrationKeys` answers with booleans only — a key never
//! leaves the vault for a client — and `setIntegrationKey` is the only way in: this computer's own
//! apps, never a paired phone.

use crate::LockExt;
use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

/// The names `setIntegrationKey` accepts, besides the GitHub token it points elsewhere.
const NAMES: [&str; 3] = ["linear", "notion", "figma"];

fn slot(name: &str) -> Option<&'static str> {
    match name {
        "linear" => Some("linear.key"),
        "notion" => Some("notion.key"),
        "figma" => Some("figma.key"),
        _ => None,
    }
}

fn label(name: &str) -> &str {
    match name {
        "linear" => "Linear",
        "notion" => "Notion",
        "figma" => "Figma",
        other => other,
    }
}

/// The saved key, `None` when it was never set or was cleared.
pub(super) fn get(store: &Store, name: &str) -> Result<Option<String>> {
    let Some(slot) = slot(name) else { bail!("unknown integration {name}") };
    Ok(crate::market::vault::read(store, slot)?.filter(|key| !key.is_empty()))
}

/// The saved key, or the one sentence that says where to add it.
pub(super) fn required(store: &Store, name: &str) -> Result<String> {
    get(store, name)?.with_context(|| match name {
        "linear" => "Add a Linear API key in Settings → Integrations first, so its tickets can be read.",
        "notion" => "Add a Notion API key in Settings → Integrations first, so its pages can be read.",
        "figma" => "Add a Figma API key in Settings → Integrations first, so its comments can be read.",
        _ => "Add that integration's API key in Settings → Integrations first.",
    })
}

/// `integrationKeys {}`: which sources have a key, and nothing about the keys themselves.
pub(super) fn status(store: &Store) -> Result<Value> {
    Ok(json!({
        "github": crate::github::connection(store)?.is_some(),
        "linear": get(store, "linear")?.is_some(),
        "notion": get(store, "notion")?.is_some(),
        "figma": get(store, "figma")?.is_some(),
    }))
}

/// `setIntegrationKey {name, key}`: saves a key in the vault (an empty one clears it) and answers
/// with the masked status. A GitHub token is refused here so it keeps going through the check that
/// `setGitHubToken` makes with GitHub.
pub(super) fn set(store: &Store, b: &Value) -> Result<Value> {
    let name = b["name"].as_str().map(str::trim).filter(|name| !name.is_empty()).context("`name` is required")?;
    ensure!(name != "github", "A GitHub token is set with setGitHubToken, which checks it with GitHub first.");
    let slot = slot(name).with_context(|| format!("unknown integration {name}: use {}.", NAMES.join(", ")))?;
    let key = b["key"].as_str().context("`key` is required")?.trim();
    ensure!(key.len() <= 8192 && !key.chars().any(char::is_control), "That {} key isn't valid.", label(name));
    let _guard = store.connector_lock.locked();
    crate::market::vault::write(store, slot, key)?;
    status(store)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_has_one_slot_and_a_label() {
        for name in NAMES {
            assert!(slot(name).is_some_and(|slot| slot.ends_with(".key")), "{name}");
            assert_ne!(label(name), name, "{name} needs a label");
        }
        assert!(slot("github").is_none());
        assert!(slot("").is_none());
    }
}
