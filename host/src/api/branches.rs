//! `branches` and `updateBranch`: named conversation branches with their own session and state.

use crate::hub::Hub;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::sync::Arc;

pub(super) const METHODS: &[&str] = &["branches", "createBranch", "updateBranch", "replyInThread"];

pub(super) async fn call(hub: &Arc<Hub>, method: &str, body: &Value) -> Result<Value> {
    let bot = body["botId"].as_str().context("botId is required")?.to_owned();
    if method == "createBranch" {
        return crate::chat::branches::create(hub, body);
    }
    if method == "replyInThread" {
        return crate::chat::branches::reply_in_thread(hub, body);
    }
    if method == "updateBranch" {
        return crate::chat::branches::change(hub, body);
    }
    let hub = hub.clone();
    tokio::task::spawn_blocking(move || {
        hub.store.bot(&bot)?.filter(|row| !row.deleted).context("unknown bot")?;
        crate::chat::branches::list(&hub, &bot)
    })
    .await?
}

/// The branch a `thread` call names, with the message that started it. A closed branch stays readable.
pub(super) fn thread(hub: &Hub, bot: &str, thread: &str) -> Result<Value> {
    let branch = crate::chat::branches::read_thread(&hub.store, bot, thread)?;
    let entries = crate::chat::branches::entries(&hub.store, &branch)?;
    let parent = crate::chat::branches::parent(&hub.store, &branch)?.map(|entry| {
        json!({
            "id": entry.id, "seq": entry.seq, "data": entry.data, "kind": entry.kind, "createdAt": entry.created_at,
        })
    });
    Ok(json!({"branch": branch, "parent": parent, "entries": entries, "unread": 0}))
}
