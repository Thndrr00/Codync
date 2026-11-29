//! The design system a group or workspace pins, inherited by the bots that work in it.
//!
//! A bot may name its own system; when it doesn't, the group chat it belongs to may pin one (the
//! group's `designSystem`, saved like any other bot setting), and the folder it works in may pin one
//! (`workspaceDesignSystem`). Resolution is therefore bot, then group, then workspace, then none, so
//! a room or a shared folder keeps one look without every bot being edited. The workspace pin lives
//! in this host's kv store (`design.workspace.<hash>`), beside the bot's own choice, and only on
//! this computer.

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

/// What a bot follows: its own system first, then its group's pin (the newest group that has one),
/// then its workspace's pin, then nothing.
pub fn resolve(store: &Store, cfg: &BotConfig) -> Option<(String, Source)> {
    if let Some(id) = own(cfg) {
        return Some((id.to_owned(), Source::Bot));
    }
    if !cfg.is_group()
        && let Some(pin) = group_pin(store, &cfg.id)
    {
        return Some((pin.system_id, Source::Group));
    }
    let path = cfg.cwd.trim();
    if path.is_empty() {
        return None;
    }
    let pin = get(store, path)?;
    Some((pin.system_id, Source::Workspace))
}

/// The bot's own system, trimmed and without the empty string that means none.
fn own(cfg: &BotConfig) -> Option<&str> {
    cfg.design_system.as_deref().map(str::trim).filter(|id| !id.is_empty())
}

/// A group that lists `bot` and pins a system.
struct GroupPin {
    group_id: String,
    group_name: String,
    system_id: String,
}

/// The system pinned by the group(s) `bot` belongs to. A bot can be in more than one group, so the
/// newest group that pins a system wins: adding it to a freshly themed room gives it that room's look.
fn group_pin(store: &Store, bot: &str) -> Option<GroupPin> {
    let mut groups: Vec<BotConfig> = store
        .bots()
        .ok()?
        .into_iter()
        .filter(|row| !row.deleted && row.config.is_group() && row.config.members.iter().any(|member| member == bot))
        .map(|row| row.config)
        .collect();
    groups.sort_by(|a, b| b.created_at.cmp(&a.created_at).then_with(|| b.id.cmp(&a.id)));
    groups.into_iter().find_map(|group| {
        let system_id = own(&group)?.to_owned();
        Some(GroupPin { group_id: group.id, group_name: group.name, system_id })
    })
}

/// Where the effective system came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Bot,
    Group,
    Workspace,
}

/// One line in a bot's profile when its group or workspace, not the bot, supplied the system.
pub fn note(store: &Store, cfg: &BotConfig, id: &str) -> Option<String> {
    if own(cfg).is_some() {
        return None;
    }
    if !cfg.is_group()
        && let Some(pin) = group_pin(store, &cfg.id)
    {
        if pin.system_id != id {
            return None;
        }
        let name = super::name_of(store, id).unwrap_or_else(|| id.to_owned());
        return Some(format!(
            "Design system source: the group \"{}\" ({}) is pinned to {name} ({id}); the bot has no system of its own.",
            pin.group_name, pin.group_id
        ));
    }
    let path = cfg.cwd.trim();
    if path.is_empty() {
        return None;
    }
    let pin = get(store, path)?;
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

    fn group(id: &str, design_system: Option<&str>, members: &[&str], created_at: i64) -> BotConfig {
        let mut value = json!({
            "id": id,
            "kind": "group",
            "name": id,
            "backend": "",
            "cwd": "",
            "members": members,
            "createdAt": created_at,
        });
        if let Some(system) = design_system {
            value["designSystem"] = system.into();
        }
        serde_json::from_value(value).expect("a group")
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
    fn resolution_prefers_the_bot_then_its_group_then_the_workspace_then_nothing() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        assert_eq!(resolve(&store, &bot(None, "/work/site")), None, "no bot, group or workspace choice");

        // The group comes before the workspace.
        store.save_bot(&group("g1", Some("terminal"), &["b1"], 10)).expect("group");
        assert_eq!(resolve(&store, &bot(None, "/work/site")), Some(("terminal".into(), Source::Group)));
        call(&store, &json!({"path": "/work/site", "systemId": "editorial"})).expect("pin");
        assert_eq!(
            resolve(&store, &bot(None, "/work/site")),
            Some(("terminal".into(), Source::Group)),
            "the group wins over the workspace"
        );

        // The bot's own choice wins over both.
        assert_eq!(
            resolve(&store, &bot(Some("bold"), "/work/site")),
            Some(("bold".into(), Source::Bot)),
            "the bot wins over its group and workspace"
        );

        // A newer group that pins a system wins over an older one.
        store.save_bot(&group("g2", Some("product"), &["b1"], 20)).expect("newer group");
        assert_eq!(resolve(&store, &bot(None, "/work/site")), Some(("product".into(), Source::Group)));
        // A group without a pin falls through to the next group that has one.
        store.save_bot(&group("g3", None, &["b1"], 30)).expect("group without a pin");
        assert_eq!(resolve(&store, &bot(None, "/work/site")), Some(("product".into(), Source::Group)));
        // A bot outside the groups still follows its workspace.
        let mut elsewhere = bot(None, "/work/site");
        elsewhere.id = "b2".into();
        assert_eq!(resolve(&store, &elsewhere), Some(("editorial".into(), Source::Workspace)));
        // With no group and no workspace pin, there is nothing to follow.
        let mut alone = bot(None, "/work/other");
        alone.id = "b2".into();
        assert_eq!(resolve(&store, &alone), None);
    }

    #[test]
    fn the_profile_says_when_a_group_or_the_workspace_supplied_the_system() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        store.save_bot(&group("g1", Some("terminal"), &["b1"], 10)).expect("group");
        let message = note(&store, &bot(None, "/work/site"), "terminal").expect("a note");
        assert!(message.contains("the group \"g1\""), "{message}");
        assert!(message.contains("pinned to Terminal (terminal)"), "{message}");
        assert_eq!(note(&store, &bot(Some("terminal"), "/work/site"), "terminal"), None);

        call(&store, &json!({"path": "/work/site", "systemId": "editorial"})).expect("pin");
        assert_eq!(
            note(&store, &bot(None, "/work/site"), "editorial"),
            None,
            "a group pin keeps the workspace from supplying the system"
        );
        let mut member = bot(None, "/work/site");
        member.id = "b2".into();
        let message = note(&store, &member, "editorial").expect("a workspace note");
        assert!(message.contains("this workspace (/work/site)"), "{message}");
        assert!(message.contains("pinned to Warm Editorial (editorial)"), "{message}");
    }

    #[test]
    fn a_path_that_is_not_a_folder_still_normalizes_stably() {
        assert_eq!(normalize(" /work/site/// "), "/work/site");
        assert_eq!(normalize("/"), "/");
    }
}
