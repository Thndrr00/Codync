//! What happened to the operations a client wrote while it was offline. The queue
//! itself lives on the device (a phone keeps it across launches); on reconnect the
//! client asks here about each one and replays only what the computer hasn't seen.
//!
//! Nothing is executed twice: messages carry their `clientNonce`, approvals answer the
//! same card, and a routine created offline keeps the id the first replay got.

use crate::hub::Hub;
use crate::store::sync::OfflineReceipt;
use anyhow::{Result, ensure};
use serde_json::{Value, json};

const MAX_OPERATIONS: usize = 100;

/// A stable routine id for an operation that created one offline, so every replay is
/// the same routine instead of a new copy.
pub fn routine_id(hub: &Hub, bot: &str, nonce: &str) -> Result<String> {
    ensure!(!nonce.is_empty() && nonce.len() <= 120, "clientNonce is required");
    let key = format!("offline.routine.v1:{bot}:{nonce}");
    if let Some(id) = hub.store.kv_get(&key) {
        return Ok(id);
    }
    // A UUID has a tiny chance of collision with an existing routine; the id is only
    // accepted when the routine is absent, as it is on the first replay.
    let id = uuid::Uuid::new_v4().to_string();
    hub.store.kv_set(&key, &id)?;
    Ok(id)
}

fn message_status(hub: &Hub, bot: &str, nonce: &str) -> (String, Value) {
    if hub.store.bot(bot).ok().flatten().is_none_or(|row| row.deleted) {
        return ("conflict".into(), json!({"reason": "The chat was deleted on another device."}));
    }
    if let Some(entry) = hub.store.find_by_nonce(bot, nonce) {
        return ("applied".into(), json!({"entryId": entry.id, "seq": entry.seq}));
    }
    ("pending".into(), json!({}))
}

fn approval_status(hub: &Hub, entry_id: &str, option_id: Option<&str>) -> (String, Value) {
    let Some(entry) = hub.store.entry(entry_id) else {
        return ("conflict".into(), json!({"reason": "This approval is gone."}));
    };
    match entry.data["status"].as_str() {
        Some("pending") => ("pending".into(), json!({"entry": entry.data})),
        Some("answered") if option_id.is_some() && entry.data["selected"].as_str() == option_id => {
            ("applied".into(), json!({"selected": entry.data["selected"]}))
        }
        Some("answered") => (
            "conflict".into(),
            json!({"reason": "This approval was answered on another device.", "selected": entry.data["selected"]}),
        ),
        _ => ("conflict".into(), json!({"reason": "This approval closed when its turn ended."})),
    }
}

fn routine_status(
    hub: &Hub,
    bot: &str,
    nonce: Option<&str>,
    routine_id: Option<&str>,
    name: Option<&str>,
) -> (String, Value) {
    let listed = hub.routines.list(bot, |_| false);
    let routines = listed["routines"].as_array().cloned().unwrap_or_default();
    // The host remembered the id it gave this nonce, so a replay after a dropped answer is
    // the same routine even before the client learns its id.
    let mapped = nonce
        .filter(|nonce| !nonce.is_empty())
        .and_then(|nonce| hub.store.kv_get(&format!("offline.routine.v1:{bot}:{nonce}")));
    for id in mapped.as_deref().into_iter().chain(routine_id) {
        if let Some(routine) = routines.iter().find(|routine| routine["id"].as_str() == Some(id)) {
            return ("applied".into(), json!({"routine": routine}));
        }
    }
    if let Some(name) = name
        && let Some(routine) = routines.iter().find(|routine| routine["name"].as_str() == Some(name))
    {
        return ("conflict".into(), json!({"reason": "A routine with this name already exists.", "routine": routine}));
    }
    ("pending".into(), json!({}))
}

/// `offlineReconcile {operations}`: one result per operation, in order. A pending
/// operation is safe to replay through its normal method; an applied one is done; a
/// conflict carries the computer's current version for the person to choose.
pub fn reconcile(hub: &Hub, device: &str, body: &Value) -> Result<Value> {
    let operations = body["operations"].as_array().map_or(&[][..], Vec::as_slice);
    ensure!(!operations.is_empty(), "operations is required");
    ensure!(operations.len() <= MAX_OPERATIONS, "at most {MAX_OPERATIONS} operations per reconcile");
    let mut receipts = Vec::new();
    let mut results = Vec::new();
    for operation in operations {
        let id = operation["id"].as_str().unwrap_or_default();
        ensure!(!id.is_empty(), "every offline operation needs an id");
        let kind = operation["kind"].as_str().unwrap_or_default();
        let bot = operation["botId"].as_str().unwrap_or_default();
        let (status, result) = match kind {
            "message" => message_status(hub, bot, operation["clientNonce"].as_str().unwrap_or_default()),
            "approval" => {
                approval_status(hub, operation["entryId"].as_str().unwrap_or_default(), operation["optionId"].as_str())
            }
            "routine" => routine_status(
                hub,
                bot,
                operation["clientNonce"].as_str(),
                operation["routineId"].as_str(),
                operation["routineName"].as_str(),
            ),
            "draft" => {
                let current = hub.store.synced_chat(bot)?;
                match current {
                    Some(chat) if chat.draft == operation["draft"].as_str().unwrap_or_default() => {
                        ("applied".into(), json!({"draftRev": chat.draft_rev}))
                    }
                    // The host still has the revision the queued write was based on: it
                    // hasn't seen that text yet, so the client replays it.
                    Some(chat) if operation["baseRev"].as_i64().unwrap_or(0) == chat.draft_rev => {
                        ("pending".into(), json!({}))
                    }
                    Some(chat) => (
                        "conflict".into(),
                        json!({"reason": "Another device edited this draft.", "draft": chat.draft, "draftRev": chat.draft_rev}),
                    ),
                    None => ("pending".into(), json!({})),
                }
            }
            // A reading position is last-writer-wins but only the client's normal method
            // writes it, so the reconcile always sends it on to that replay.
            "reading" => ("pending".into(), json!({})),
            other => ("conflict".into(), json!({"reason": format!("Unknown offline operation: {other}")})),
        };
        let detail = result["reason"].as_str().unwrap_or_default().to_owned();
        results.push(json!({"id": id, "kind": kind, "botId": bot, "status": status, "result": result}));
        receipts.push(OfflineReceipt {
            id: id.to_owned(),
            kind: kind.to_owned(),
            bot_id: bot.to_owned(),
            status: status.into(),
            detail,
            result,
            at: crate::store::now_ms(),
        });
    }
    hub.store.record_offline_receipts(device, receipts)?;
    Ok(json!({"results": results}))
}

/// `resolveOfflineConflict {id, kind, botId, resolution, draft?}`: applies the choice.
/// A draft can keep the computer's text or force the local one; every other conflict is
/// answered by its own normal method (approve again, save the routine under a new name)
/// and this only records that the person saw it.
pub fn resolve(hub: &Hub, device: &str, body: &Value) -> Result<Value> {
    let id = body["id"].as_str().unwrap_or_default();
    ensure!(!id.is_empty(), "id is required");
    let kind = body["kind"].as_str().unwrap_or_default();
    let bot = body["botId"].as_str().unwrap_or_default();
    let resolution = body["resolution"].as_str().unwrap_or_default();
    ensure!(matches!(resolution, "keepMine" | "keepTheirs"), "resolution must be keepMine or keepTheirs");
    let mut result = json!({"resolved": true});
    let status = "applied";
    if kind == "draft" {
        if resolution == "keepMine" {
            let draft = body["draft"].as_str().unwrap_or_default();
            let saved = hub.store.save_synced_draft(device, bot, draft, None)?;
            result = json!({"chat": saved.chat});
            let _ = hub.events.send(json!({"type": "syncState", "chat": saved.chat}));
        } else if let Some(chat) = hub.store.synced_chat(bot)? {
            result = json!({"chat": chat});
        }
    } else if kind == "approval" && resolution == "keepTheirs" {
        result = json!({"entry": body["entry"]});
    }
    let receipt = OfflineReceipt {
        id: id.to_owned(),
        kind: kind.to_owned(),
        bot_id: bot.to_owned(),
        status: status.into(),
        detail: format!("Chose {resolution}"),
        result: result.clone(),
        at: crate::store::now_ms(),
    };
    hub.store.record_offline_receipts(device, vec![receipt.clone()])?;
    Ok(json!({"result": result, "receipt": receipt}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn hub() -> (Arc<Hub>, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("codync-offline-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::store::Store::open(&dir.join("t.db")).unwrap();
        let identity = crate::remote::identity::Identity::load_or_create(&dir).unwrap();
        (Hub::new(store, "test-host".into(), identity, "token".into(), 0), dir)
    }

    #[test]
    fn a_reconcile_needs_operations_and_reports_unknown_kinds() {
        let (hub, dir) = hub();
        assert!(reconcile(&hub, "phone", &json!({})).is_err());
        let result =
            reconcile(&hub, "phone", &json!({"operations": [{"id": "op1", "kind": "something", "botId": "b1"}]}))
                .unwrap();
        assert_eq!(result["results"][0]["status"], "conflict");
        assert_eq!(hub.store.offline_receipts("phone").unwrap().len(), 1);
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_reading_position_is_replayed_through_its_normal_method() {
        let (hub, dir) = hub();
        let result =
            reconcile(&hub, "phone", &json!({"operations": [{"id": "r", "kind": "reading", "botId": "b1"}]})).unwrap();
        assert_eq!(result["results"][0]["status"], "pending");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_queued_draft_is_pending_until_the_host_has_its_text() {
        let (hub, dir) = hub();
        hub.store.save_synced_draft("desktop", "b1", "before", None).unwrap();
        let base = hub.store.synced_chat("b1").unwrap().unwrap().draft_rev;
        let queued = json!({"operations": [{"id": "d", "kind": "draft", "botId": "b1", "draft": "typed offline", "baseRev": base}]});
        let result = reconcile(&hub, "phone", &queued).unwrap();
        assert_eq!(result["results"][0]["status"], "pending", "the host hasn't seen this text");
        let same =
            json!({"operations": [{"id": "d", "kind": "draft", "botId": "b1", "draft": "before", "baseRev": base}]});
        assert_eq!(reconcile(&hub, "phone", &same).unwrap()["results"][0]["status"], "applied");
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_routine_id_stays_the_same_across_replays() {
        let (hub, dir) = hub();
        let first = routine_id(&hub, "b1", "offline-1").unwrap();
        assert_eq!(routine_id(&hub, "b1", "offline-1").unwrap(), first);
        assert_ne!(routine_id(&hub, "b1", "offline-2").unwrap(), first);
        std::fs::remove_dir_all(dir).ok();
    }
}
