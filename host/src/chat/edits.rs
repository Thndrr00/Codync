//! Editing a message the user wrote, with every earlier version kept: a numbered history with a
//! line diff between two versions and a restore that saves an old text as the newest version.
//!
//! Only the user's own messages in this chat can be edited (a bot's reply is the agent's word,
//! and an approval card or notice isn't text). A message that was already answered keeps the
//! text the agent read in `editedFrom`, so the transcript shows that the reply answered an
//! earlier version. Every edit is recorded in this computer's kv store (`message.edits.<entry>`),
//! the last [`KEPT`] versions.

use crate::hub::Hub;
use crate::store::{Entry, EntryKind, Store};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt::Write as _;

/// Versions kept per message, oldest first.
const KEPT: usize = 30;
/// A message's longest text, in characters.
const MAX_TEXT: usize = 16 * 1024;
/// Line pairs a diff compares before it shows the whole text as replaced.
const MAX_DIFF_CELLS: usize = 4_000_000;

pub const METHODS: &[&str] = &["editMessage", "messageEdits", "messageEditDiff", "restoreMessage"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Revision {
    /// 1 for what the message held before its first edit.
    pub version: u32,
    pub text: String,
    /// Unix milliseconds; 0 for the version before the first edit.
    pub at: i64,
}

fn key(entry: &str) -> String {
    format!("message.edits.{entry}")
}

fn history(store: &Store, entry: &str) -> Result<Vec<Revision>> {
    Ok(match store.kv_read(&key(entry))? {
        Some(raw) => serde_json::from_str(&raw)?,
        None => vec![],
    })
}

/// The message `id` of `bot`, which must be something the user wrote in the chat or a branch of it.
fn own_message(hub: &Hub, bot: &str, id: &str) -> Result<Entry> {
    let entry = hub.store.entry(id).filter(|entry| entry.bot_id == bot).context("unknown message")?;
    ensure!(entry.kind == EntryKind::User.as_str(), "Only your own messages can be edited.");
    ensure!(!crate::store::is_internal(&entry.data), "This message can't be edited.");
    Ok(entry)
}

fn checked_text(value: &str) -> Result<String> {
    let text = value.trim_end();
    ensure!(!text.trim().is_empty(), "A message needs its text.");
    ensure!(text.chars().count() <= MAX_TEXT, "A message is at most 16,000 characters.");
    Ok(text.to_owned())
}

/// `editMessage {botId, entryId, text}`: replaces the text of one of the user's messages and keeps
/// the version it had. The agent is not asked again; a reply already given answered the earlier
/// text, which the message keeps as `editedFrom`.
pub fn edit(hub: &Hub, body: &Value) -> Result<Value> {
    let bot = body["botId"].as_str().context("botId is required")?;
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let id = body["entryId"].as_str().context("entryId is required")?;
    let entry = own_message(hub, bot, id)?;
    let text = checked_text(body["text"].as_str().unwrap_or_default())?;
    let current = entry.data["text"].as_str().unwrap_or_default();
    ensure!(current.trim_end() != text, "That is already the message's text.");
    let mut versions = history(&hub.store, id)?;
    let next = versions.last().map_or(2, |version| version.version + 1);
    if versions.is_empty() {
        versions.push(Revision { version: 1, text: current.to_owned(), at: 0 });
    }
    versions.push(Revision { version: next, text: text.clone(), at: crate::store::now_ms() });
    let skip = versions.len().saturating_sub(KEPT);
    hub.store.kv_set(&key(id), &serde_json::to_string(&versions[skip..])?)?;
    let edited = hub.edit_entry(id, |entry| {
        if entry.data["editedFrom"].is_null() {
            entry.data["editedFrom"] = json!(current);
        }
        entry.data["text"] = json!(text);
        entry.data["editedAt"] = json!(crate::store::now_ms());
        Ok(true)
    })?;
    Ok(json!({"entry": edited, "version": next}))
}

/// `messageEdits {botId, entryId}`: the versions of one of the user's messages, newest first,
/// without their text; `current` is the version in use.
pub fn list(hub: &Hub, body: &Value) -> Result<Value> {
    let bot = body["botId"].as_str().context("botId is required")?;
    let id = body["entryId"].as_str().context("entryId is required")?;
    let entry = own_message(hub, bot, id)?;
    let versions = history(&hub.store, id)?;
    let current = versions.last().map_or(1, |version| version.version);
    let items: Vec<Value> = versions
        .iter()
        .rev()
        .map(|version| {
            json!({
                "version": version.version,
                "at": version.at,
                "chars": version.text.chars().count(),
                "current": version.version == current,
            })
        })
        .collect();
    let text = entry.data["text"].as_str().unwrap_or_default().chars().count();
    Ok(json!({"current": current, "versions": items, "chars": text}))
}

/// `messageEditDiff {botId, entryId, from, to}`: what changed from one version to another, line by
/// line (`-` removed, `+` added, ` ` kept). `to` equal to the current version compares with the
/// message as it is now.
pub fn diff(hub: &Hub, body: &Value) -> Result<Value> {
    let bot = body["botId"].as_str().context("botId is required")?;
    let id = body["entryId"].as_str().context("entryId is required")?;
    own_message(hub, bot, id)?;
    let version =
        |key: &str| body[key].as_u64().and_then(|value| u32::try_from(value).ok()).context("from and to are versions");
    let (from, to) = (version("from")?, version("to")?);
    let versions = history(&hub.store, id)?;
    // With no history the message never changed: version 1 is the text it has now.
    if versions.is_empty() {
        ensure!(from == 1 && to == 1, "No version {from} or {to} of this message is kept");
        return Ok(json!({"diff": String::new()}));
    }
    let text_of = |version: u32| -> Result<String> {
        versions
            .iter()
            .find(|candidate| candidate.version == version)
            .map(|candidate| candidate.text.clone())
            .with_context(|| format!("No version {version} of this message is kept"))
    };
    Ok(json!({"diff": lines(&text_of(from)?, &text_of(to)?)}))
}

/// `restoreMessage {botId, entryId, version}`: saves an old version's text as the newest one.
pub fn restore(hub: &Hub, body: &Value) -> Result<Value> {
    let bot = body["botId"].as_str().context("botId is required")?;
    let id = body["entryId"].as_str().context("entryId is required")?;
    let entry = own_message(hub, bot, id)?;
    let version =
        body["version"].as_u64().and_then(|value| u32::try_from(value).ok()).context("version is required")?;
    let versions = history(&hub.store, id)?;
    let text = versions
        .iter()
        .find(|candidate| candidate.version == version)
        .map(|candidate| candidate.text.clone())
        .with_context(|| format!("No version {version} of this message is kept"))?;
    ensure!(entry.data["text"].as_str() != Some(text.as_str()), "That version is already the message's text.");
    edit(hub, &json!({"botId": bot, "entryId": id, "text": text}))
}

/// A line diff by longest common subsequence, O(n·m) up to `MAX_DIFF_CELLS`.
fn lines(old: &str, new: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
    if a.len().saturating_mul(b.len()) > MAX_DIFF_CELLS {
        return a.iter().map(|line| format!("- {line}\n")).chain(b.iter().map(|line| format!("+ {line}\n"))).collect();
    }
    let mut common = vec![vec![0u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            common[i][j] = if a[i] == b[j] { common[i + 1][j + 1] + 1 } else { common[i + 1][j].max(common[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, String::new());
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            let _ = writeln!(out, "  {}", a[i]);
            (i, j) = (i + 1, j + 1);
        } else if i < a.len() && (j == b.len() || common[i + 1][j] >= common[i][j + 1]) {
            let _ = writeln!(out, "- {}", a[i]);
            i += 1;
        } else {
            let _ = writeln!(out, "+ {}", b[j]);
            j += 1;
        }
    }
    out
}

/// The methods of this module, dispatched from `api::route`.
pub fn call(hub: &Hub, method: &str, body: &Value) -> Result<Value> {
    match method {
        "editMessage" => edit(hub, body),
        "messageEdits" => list(hub, body),
        "messageEditDiff" => diff(hub, body),
        "restoreMessage" => restore(hub, body),
        other => bail!("unknown message edit method {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{Lane, Store};
    use std::sync::Arc;

    fn hub() -> (Arc<Hub>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-edits-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": "b", "name": "Builder", "cwd": dir.display().to_string()}))
                .expect("a bot");
        store.save_bot(&cfg).expect("saved");
        let hub = Hub::new(
            store,
            "edits-test".into(),
            crate::remote::identity::Identity::load_or_create(&dir).expect("identity"),
            "t".into(),
            0,
        );
        (hub, dir)
    }

    #[test]
    fn edits_are_versioned_with_a_diff_and_a_restore() {
        let (hub, dir) = hub();
        let message = hub
            .add_entry(&Lane::main("b"), EntryKind::User, 1, &json!({"text": "Fix the parser\nand its tests"}))
            .expect("a message");
        let body = json!({"botId": "b", "entryId": message.id, "text": "Fix the parser\nand its docs"});
        let edited = edit(&hub, &body).expect("edited");
        assert_eq!(edited["version"], 2);
        let entry = edited["entry"].clone();
        assert_eq!(entry["data"]["text"], "Fix the parser\nand its docs");
        assert_eq!(entry["data"]["editedFrom"], "Fix the parser\nand its tests");
        let listed = list(&hub, &json!({"botId": "b", "entryId": message.id})).expect("listed");
        assert_eq!(listed["current"], 2);
        assert_eq!(listed["versions"].as_array().unwrap().len(), 2);
        let shown = diff(&hub, &json!({"botId": "b", "entryId": message.id, "from": 1, "to": 2})).expect("diff");
        assert_eq!(shown["diff"], "  Fix the parser\n- and its tests\n+ and its docs\n");
        let restored = restore(&hub, &json!({"botId": "b", "entryId": message.id, "version": 1})).expect("restored");
        assert_eq!(restored["entry"]["data"]["text"], "Fix the parser\nand its tests");
        assert_eq!(restored["version"], 3);
        assert!(restore(&hub, &json!({"botId": "b", "entryId": message.id, "version": 1})).is_err(), "already current");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn only_the_users_own_messages_are_edited() {
        let (hub, dir) = hub();
        let reply = hub
            .add_entry(&Lane::main("b"), EntryKind::Agent, 1, &json!({"text": "Done", "final": true}))
            .expect("a reply");
        let note = hub.add_entry(&Lane::main("b"), EntryKind::Notice, 0, &json!({"text": "Saved"})).expect("a notice");
        for id in [reply.id, note.id, "missing".to_owned()] {
            assert!(edit(&hub, &json!({"botId": "b", "entryId": id, "text": "x"})).is_err(), "{id}");
        }
        let message = hub.add_entry(&Lane::main("b"), EntryKind::User, 2, &json!({"text": "hi"})).expect("a message");
        assert!(edit(&hub, &json!({"botId": "b", "entryId": message.id, "text": "   "})).is_err());
        assert_eq!(
            edit(&hub, &json!({"botId": "b", "entryId": message.id, "text": "hi"})).unwrap_err().to_string(),
            "That is already the message's text."
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}
