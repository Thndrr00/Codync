//! Pinned chat messages: a user keeps a few worth coming back to (the plan, the price list, the
//! command that fixed it) at the top of the chat. The host only remembers which entries are pinned
//! (`pinMessage`); the transcript payload puts them first and marks them `pinned: true`.
//!
//! The pins live per bot in kv (`chat.pinned.<botId>`) as entry ids, oldest pin first, at most
//! [`MAX_PINS`]. An entry this chat no longer has is simply not shown; it is dropped when the list
//! is written again.

use crate::hub::Hub;
use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

pub const METHODS: &[&str] = &["pinMessage"];

/// How many messages one chat may pin.
pub const MAX_PINS: usize = 50;

fn key(bot: &str) -> String {
    format!("chat.pinned.{bot}")
}

/// The ids `bot`'s chat pins, oldest pin first.
pub fn list(store: &Store, bot: &str) -> Vec<String> {
    store.kv_get(&key(bot)).and_then(|saved| serde_json::from_str::<Vec<String>>(&saved).ok()).unwrap_or_default()
}

/// `pinMessage {botId, entryId, on}`: pins or unpins one of the chat's messages and answers with
/// every pin it now has. Only a message of that chat can be pinned; a card, a trace line or another
/// chat's entry is refused.
pub fn call(hub: &Hub, method: &str, b: &Value) -> Result<Value> {
    if method != "pinMessage" {
        bail!("unknown pin method {method}");
    }
    let bot = b["botId"].as_str().context("`botId` is required")?;
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let id = b["entryId"].as_str().context("`entryId` is required")?;
    let on = b["on"].as_bool().context("`on` must be true or false")?;
    set(hub, bot, id, on)
}

/// Pins or unpins one entry of `bot`'s chat.
pub fn set(hub: &Hub, bot: &str, entry: &str, on: bool) -> Result<Value> {
    let mut pins = list(&hub.store, bot);
    if on {
        let found = hub
            .store
            .entry(entry)
            .filter(|entry| entry.bot_id == bot && !crate::store::is_internal(&entry.data))
            .context("unknown message")?;
        ensure!(matches!(found.kind.as_str(), "user" | "agent"), "only a chat message can be pinned");
        ensure!(found.thread_id.is_none(), "only a message in the chat itself can be pinned");
        if !pins.iter().any(|pin| pin == entry) {
            pins.push(entry.to_owned());
        }
        if pins.len() > MAX_PINS {
            let excess = pins.len() - MAX_PINS;
            pins.drain(0..excess);
        }
    } else {
        pins.retain(|pin| pin != entry);
    }
    // A deleted message drops out the next time a pin changes.
    pins.retain(|pin| hub.store.entry(pin).is_some_and(|found| found.bot_id == bot));
    hub.store.kv_set(&key(bot), &serde_json::to_string(&pins)?)?;
    let entries: Vec<Value> = pins.iter().map(|pin| json!({"entryId": pin})).collect();
    Ok(json!({"pinned": entries}))
}

/// Puts the chat's pinned entries first, keeping each group's order, and marks each pinned one's
/// `data.pinned`: what the transcript payload (`history`) sends to the apps.
pub fn order(store: &Store, bot: &str, entries: &mut [crate::store::Entry]) {
    let pins = list(store, bot);
    if pins.is_empty() {
        return;
    }
    for entry in entries.iter_mut() {
        if pins.iter().any(|pin| pin == &entry.id) {
            if let Some(data) = entry.data.as_object_mut() {
                data.insert("pinned".into(), Value::Bool(true));
            }
        }
    }
    entries.sort_by_key(|entry| {
        let pinned = pins.iter().position(|pin| pin == &entry.id);
        (pinned.is_none(), pinned.unwrap_or_default())
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::remote::identity::Identity;
    use crate::store::{EntryKind, Lane};
    use std::sync::Arc;

    fn hub() -> (Arc<Hub>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-pins-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": "b1", "name": "Mika", "cwd": dir.display().to_string()})).unwrap();
        store.save_bot(&cfg).expect("bot");
        let hub = Hub::new(store, "pins-test".into(), Identity::load_or_create(&dir).expect("identity"), "t".into(), 0);
        (hub, dir)
    }

    #[test]
    fn a_pinned_message_goes_first_and_is_marked() {
        let (hub, dir) = hub();
        let lane = Lane::main("b1");
        let first = hub.store.insert_entry(&lane, EntryKind::User, 1, &json!({"text": "one"})).unwrap();
        let second =
            hub.store.insert_entry(&lane, EntryKind::Agent, 1, &json!({"text": "two", "final": true})).unwrap();
        let third = hub.store.insert_entry(&lane, EntryKind::User, 2, &json!({"text": "three"})).unwrap();
        call(&hub, "pinMessage", &json!({"botId": "b1", "entryId": second.id, "on": true})).unwrap();
        let mut entries = hub.store.history("b1", i64::MAX, 10).unwrap();
        order(&hub.store, "b1", &mut entries);
        let ids: Vec<&str> = entries.iter().map(|entry| entry.id.as_str()).collect();
        assert_eq!(ids, [second.id.as_str(), first.id.as_str(), third.id.as_str()]);
        assert_eq!(entries[0].data["pinned"], true);
        assert!(entries[1].data["pinned"].is_null());
        call(&hub, "pinMessage", &json!({"botId": "b1", "entryId": second.id, "on": false})).unwrap();
        assert!(list(&hub.store, "b1").is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn only_a_chat_message_can_be_pinned() {
        let (hub, dir) = hub();
        let card =
            hub.store.insert_entry(&Lane::main("b1"), EntryKind::Permission, 1, &json!({"title": "Run?"})).unwrap();
        assert!(call(&hub, "pinMessage", &json!({"botId": "b1", "entryId": card.id, "on": true})).is_err());
        assert!(call(&hub, "pinMessage", &json!({"botId": "b1", "entryId": "nope", "on": true})).is_err());
        assert!(call(&hub, "pinMessage", &json!({"botId": "b1", "entryId": card.id, "on": "yes"})).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
