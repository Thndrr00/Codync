//! A chat's Library, Grok Bot's way: the artifacts its bot published and the files shared in it, by the bot
//! (`send_file`) or the user (attachments), newest first. The apps open each one the way the chat does: an artifact with
//! `readArtifact`, a bot's file with `readFile`, an attachment with `readUpload`.

use crate::chat::artifacts::{self, Artifact};
use crate::hub::Hub;
use crate::store::EntryKind;
use anyhow::{Result, ensure};
use serde_json::{Value, json};

/// Messages with files it looks through, newest first.
const MAX_FILE_MESSAGES: i64 = 500;

/// `library {botId}` → `{items: [{kind: artifact | file | attachment, at, …}]}`. A group lists its members' artifacts
/// published into it, whose cards are in the group's own lane.
pub fn list(hub: &Hub, bot: &str) -> Result<Value> {
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let group = hub.store.bot(bot)?.is_some_and(|row| row.config.is_group());
    let published = if group { published_in(hub, bot)? } else { artifacts::list(&hub.store, bot) };
    let mut items: Vec<Value> = published
        .into_iter()
        .filter(Artifact::is_public)
        .filter(|artifact| {
            artifact
                .entry_id
                .as_deref()
                .and_then(|id| hub.store.entry(id))
                .is_none_or(|entry| !crate::store::is_internal(&entry.data))
        })
        .map(|artifact| json!({"kind": "artifact", "at": artifact.updated_at, "artifact": artifact}))
        .collect();
    for e in hub.store.file_messages(bot, MAX_FILE_MESSAGES)? {
        let (kind, files) = if e.kind == EntryKind::User.as_str() {
            ("attachment", &e.data["attachments"])
        } else {
            ("file", &e.data["files"])
        };
        for file in files.as_array().into_iter().flatten() {
            items.push(json!({"kind": kind, "at": e.created_at, "entryId": e.id, "file": file}));
        }
    }
    items.sort_by_key(|item| std::cmp::Reverse(item["at"].as_i64().unwrap_or_default()));
    Ok(json!({"items": items}))
}

/// The artifacts a group shows: those any bot published while speaking in it. Each stays its author's (its HTML, versions
/// and updates are the member's), and the card in the group's lane is what a reply answers.
fn published_in(hub: &Hub, group: &str) -> Result<Vec<Artifact>> {
    let mut out = vec![];
    for row in hub.store.bots()?.into_iter().filter(|row| !row.deleted) {
        for artifact in artifacts::list(&hub.store, &row.config.id) {
            let in_group = artifact
                .entry_id
                .as_deref()
                .and_then(|id| hub.store.entry(id))
                .is_some_and(|entry| entry.bot_id == group && entry.kind == EntryKind::Agent.as_str());
            if in_group {
                out.push(artifact);
            }
        }
    }
    out.sort_by_key(|artifact| std::cmp::Reverse(artifact.updated_at));
    Ok(out)
}
