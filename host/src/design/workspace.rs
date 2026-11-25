//! The design system a workspace folder pins, inherited by the bots that work in it.
//!
//! A bot may name its own system; when it doesn't, the folder it works in may pin one
//! (`workspaceDesignSystem`). Resolution is therefore bot â†’ workspace â†’ none, in that order, so a
//! shared folder keeps one look without every bot being edited. The pin lives in this host's kv
//! store (`design.workspace.<hash>`), beside the bot's own choice, and only on this computer.

use crate::store::{BotConfig, Store, now_ms};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

const PREFIX: &str = "design.workspace.";

/// One folder's pinned system.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Pin {
    /// The folder as the person named it.
    pub path: String,
    pub system_id: String,
    /// When it was pinned (epoch ms).
    #[serde(default)]
    pub at: i64,
}

/// The pin for a folder, if this computer has one.
pub fn get(store: &Store, path: &str) -> Option<Pin> {
    let normalized = normalize(path);
    let text = store.kv_get(&key(&normalized))?;
    let pin: Pin = serde_json::from_str(&text).ok()?;
    (normalize(&pin.path) == normalized).then_some(pin)
}

/// `workspaceDesignSystem {path, systemId?}`: pins `systemId` to a folder. With `systemId` null
/// or empty the pin is cleared; left out, the current pin is answered.
pub fn call(store: &Store, b: &Value) -> Result<Value> {
    let path = b["path"].as_str().map(str::trim).filter(|path| !path.is_empty()).context("`path` is required")?;
    ensure!(path.len() <= 4096, "`path` must be at most 4096 characters");
    ensure!(!path.chars().any(char::is_control), "`path` can't contain control characters");
    match b.get("systemId") {
        None => {
            let pin = get(store, path);
            Ok(json!({
                "path": path,
                "systemId": pin.as_ref().map(|pin| pin.system_id.clone()),
                "pinned": pin.is_some(),
            }))
        }
        Some(Value::Null) => {
            clear(store, path)?;
            Ok(json!({"path": path, "systemId": Value::Null, "pinned": false}))
        }
        Some(value) => {
            let id = value.as_str().map(str::trim).context("`systemId` must be a string or null")?;
            if id.is_empty() {
                clear(store, path)?;
                return Ok(json!({"path": path, "systemId": Value::Null, "pinned": false}));
            }
            ensure!(super::is_known(id) || super::custom::get(store, id).is_some(), "unknown design system {id}");
            let pin = Pin { path: path.to_owned(), system_id: id.to_owned(), at: now_ms() };
            store.kv_set(&key(&normalize(path)), &serde_json::to_string(&pin)?)?;
            let name = super::name_of(store, id).unwrap_or_else(|| id.to_owned());
            Ok(json!({
                "path": path,
                "systemId": id,
                "system": name,
                "pinned": true,
                "at": pin.at,
            }))
        }
    }
}

fn clear(store: &Store, path: &str) -> Result<()> {
    store.kv_delete(&key(&normalize(path)))
}

/// What a bot follows: its own system first, then its workspace's pin, then nothing.
pub fn resolve(store: &Store, cfg: &BotConfig) -> Option<(String, Source)> {
    if let Some(id) = cfg.design_system.as_deref().map(str::trim).filter(|id| !id.is_empty()) {
        return Some((id.to_owned(), Source::Bot));
    }
    let path = cfg.cwd.trim();
    if path.is_empty() {
        return None;
    }
    let pin = get(store, path)?;
    Some((pin.system_id, Source::Workspace))
}

/// Where the effective system came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Bot,
    Workspace,
}

/// One line in a bot's profile when its workspace, not the bot, supplied the system.
pub fn note(store: &Store, cfg: &BotConfig, id: &str) -> Option<String> {
    if cfg.design_system.as_deref().map(str::trim).is_some_and(|own| !own.is_empty()) {
        return None;
    }
    let pin = get(store, &cfg.cwd)?;
    (pin.system_id == id).then(|| {
        let name = super::name_of(store, id).unwrap_or_else(|| id.to_owned());
        format!(
            "Design system source: this workspace ({}) is pinned to {name} ({id}); the bot has no system of its own.",
            pin.path
        )
    })
}

/// The key one normalized folder name hashes to: a path stays readable nowhere in the kv store.
fn key(normalized: &str) -> String {
    let digest = crate::chat::files::digest_hex(&Sha256::digest(normalized.as_bytes()));
    format!("{PREFIX}{}", digest.get(..16).unwrap_or(digest.as_str()))
}

/// A folder as one key: separators are trimmed and, on a case-insensitive platform, the case is
/// folded, so a pin written before the folder's first use keeps matching once it exists.
fn normalize(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.trim_matches(['/', '\\']).is_empty() {
        return "/".to_owned();
    }
    let normalized = trimmed.trim_end_matches(['/', '\\']).to_owned();
    if cfg!(windows) { normalized.to_lowercase() } else { normalized }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bot(design_system: Option<&str>, cwd: &str) -> BotConfig {
        let mut value = json!({"id": "b1", "name": "Writer", "backend": "claude", "cwd": cwd});
        if let Some(id) = design_system {
            value["designSystem"] = id.into();
        }
        serde_json::from_value(value).expect("a bot")
    }

    #[test]
    fn a_pin_is_saved_read_and_cleared_by_path() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        call(&store, &json!({"path": "/work/site", "systemId": "terminal"})).expect("pin");
        assert_eq!(get(&store, "/work/site").map(|pin| pin.system_id), Some("terminal".into()));
        assert_eq!(get(&store, "/work/site/").map(|pin| pin.system_id), Some("terminal".into()));
        let read = call(&store, &json!({"path": "/work/site"})).expect("read");
        assert_eq!(read["systemId"], "terminal");
        assert_eq!(read["pinned"], true);
        call(&store, &json!({"path": "/work/site", "systemId": Value::Null})).expect("clear");
        assert_eq!(get(&store, "/work/site"), None);
    }

    #[test]
    fn an_unknown_system_cannot_be_pinned() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        let error = call(&store, &json!({"path": "/work/site", "systemId": "figma"})).unwrap_err().to_string();
        assert!(error.contains("unknown design system figma"), "{error}");
        assert!(call(&store, &json!({"systemId": "neutral"})).is_err(), "a path is required");
    }

    #[test]
    fn resolution_prefers_the_bot_then_the_workspace_then_nothing() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        assert_eq!(resolve(&store, &bot(None, "/work/site")), None);
        call(&store, &json!({"path": "/work/site", "systemId": "terminal"})).expect("pin");
        assert_eq!(resolve(&store, &bot(None, "/work/site")), Some(("terminal".into(), Source::Workspace)));
        assert_eq!(resolve(&store, &bot(Some("editorial"), "/work/site")), Some(("editorial".into(), Source::Bot)));
        assert_eq!(resolve(&store, &bot(None, "/work/other")), None);
    }

    #[test]
    fn the_profile_says_when_the_workspace_supplied_the_system() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        call(&store, &json!({"path": "/work/site", "systemId": "terminal"})).expect("pin");
        let message = note(&store, &bot(None, "/work/site"), "terminal").expect("a note");
        assert!(message.contains("pinned to Terminal (terminal)"), "{message}");
        assert_eq!(note(&store, &bot(Some("terminal"), "/work/site"), "terminal"), None);
    }

    #[test]
    fn a_path_that_is_not_a_folder_still_normalizes_stably() {
        assert_eq!(normalize(" /work/site/// "), "/work/site");
        assert_eq!(normalize("/"), "/");
    }
}
