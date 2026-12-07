//! Cross-device state: synced drafts and reading positions, the offline reconcile
//! handshake, global search and notification rules. One module so the four clients call
//! the same methods and the host stays the only place that decides what is shared.

pub(crate) mod notifications;
mod offline;
mod search;

use crate::api::devices::Caller;
use crate::hub::Hub;
use crate::store::sync::SyncedChat;
use anyhow::{Context, Result, anyhow};
use serde_json::{Value, json};

/// The stable id an offline routine creation gets; see [`offline::routine_id`].
pub fn offline_routine_id(hub: &Hub, bot: &str, nonce: &str) -> Result<String> {
    offline::routine_id(hub, bot, nonce)
}

fn bot_arg<'a>(body: &'a Value) -> Result<&'a str> {
    body["botId"].as_str().filter(|bot| !bot.is_empty()).context("botId is required")
}

fn checked_bot(hub: &Hub, bot: &str) -> Result<()> {
    if hub.store.bot(bot)?.is_none_or(|row| row.deleted) {
        return Err(anyhow!("unknown bot"));
    }
    Ok(())
}

/// A chat with what the client needs to place it: the saved state, its newest message and
/// how much is unread.
fn chat_value(hub: &Hub, chat: SyncedChat) -> Value {
    let latest = hub.store.last_seq(&chat.bot_id);
    let unread =
        hub.store.bot(&chat.bot_id).ok().flatten().map_or(0, |row| hub.store.unread(&chat.bot_id, row.read_rev));
    json!({"chat": chat, "latestSeq": latest, "unread": unread})
}

fn chats(hub: &Hub, only: Option<&str>) -> Result<Vec<Value>> {
    let rows = match only {
        Some(bot) => hub.store.synced_chat(bot)?.into_iter().collect(),
        None => hub.store.synced_chats()?,
    };
    Ok(rows.into_iter().filter(|chat| !chat.bot_id.is_empty()).map(|chat| chat_value(hub, chat)).collect())
}

pub fn call(hub: &Hub, caller: &Caller, method: &str, body: &Value) -> Result<Option<Value>> {
    let device = caller.device_key();
    let answer = match method {
        "globalSearch" => search::global(hub, body["query"].as_str().unwrap_or_default())?,
        "offlineReconcile" => offline::reconcile(hub, device, body)?,
        "resolveOfflineConflict" => offline::resolve(hub, device, body)?,
        "offlineReceipts" => json!({"receipts": hub.store.offline_receipts(device)?}),
        "clearOfflineReceipts" => {
            hub.store.clear_offline_receipts(device)?;
            json!({})
        }
        "syncState" => {
            let only = body["botId"].as_str().filter(|bot| !bot.is_empty());
            json!({"chats": chats(hub, only)?, "rev": hub.store.current_rev()})
        }
        "saveSyncedDraft" => {
            let bot = bot_arg(body)?;
            checked_bot(hub, bot)?;
            let draft = body["draft"].as_str().unwrap_or_default();
            // A missing base is a new draft (revision 0); an explicit `null` forces it,
            // which only the conflict resolver does.
            let base = match body.get("baseRev") {
                None => Some(0),
                Some(Value::Null) => None,
                Some(value) => Some(value.as_i64().context("baseRev must be a number")?),
            };
            let saved = hub.store.save_synced_draft(device, bot, draft, base)?;
            if saved.saved {
                let _ = hub
                    .events
                    .send(json!({"type": "syncState", "chat": saved.chat, "latestSeq": hub.store.last_seq(bot)}));
            }
            json!({"saved": saved.saved, "state": chat_value(hub, saved.chat)})
        }
        "saveReadingPosition" => {
            let bot = bot_arg(body)?;
            checked_bot(hub, bot)?;
            let seq = body["seq"].as_i64().context("seq is required")?;
            let anchor = body.get("anchor").cloned().unwrap_or(Value::Null);
            let chat = hub.store.save_reading_position(bot, seq, &anchor)?;
            if seq >= hub.store.last_seq(bot) {
                hub.mark_read(bot)?;
            }
            let _ = hub.events.send(json!({"type": "syncState", "chat": chat, "latestSeq": hub.store.last_seq(bot)}));
            json!({"state": chat_value(hub, chat)})
        }
        "notificationRules" => notifications::view(hub),
        "setNotificationRules" => {
            let value = body.get("settings").cloned().unwrap_or_else(|| body.clone());
            let settings: crate::store::sync::NotificationSettings = serde_json::from_value(value)?;
            hub.store.save_notification_settings(&settings)?;
            notifications::view(hub)
        }
        "notificationDigest" => json!({
            "pending": hub.store.peek_digest()?,
            "settings": hub.store.notification_settings()?,
        }),
        "setDeviceNotificationRule" => {
            let device = body["device"].as_str().unwrap_or_default();
            notifications::set_device_rule(hub, device, body)?
        }
        "clearDeviceNotificationRule" => {
            let device = body["device"].as_str().unwrap_or_default();
            notifications::clear_device_rule(hub, device)?
        }
        "flushNotificationDigest" => json!({"sent": notifications::flush_if_due(hub)}),
        _ => return Ok(None),
    };
    Ok(Some(answer))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chat_value_places_the_saved_state_without_text() {
        let dir = std::env::temp_dir().join(format!("codync-sync-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::store::Store::open(&dir.join("t.db")).unwrap();
        let chat = store.save_synced_draft("phone", "b1", "hello", None).unwrap().chat;
        let value = chat_value(
            &Hub::new(
                store,
                "h".into(),
                crate::remote::identity::Identity::load_or_create(&dir).unwrap(),
                "t".into(),
                0,
            ),
            chat,
        );
        assert_eq!(value["chat"]["draft"], "hello");
        assert_eq!(value["latestSeq"], 0);
        std::fs::remove_dir_all(dir).ok();
    }
}
