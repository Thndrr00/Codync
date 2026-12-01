//! The conversation outline (`conversationOutline`): turns with their tools, artifacts, approvals and errors,
//! the time each took, and what a jump in the transcript should open.

use crate::hub::Hub;
use crate::store::{Entry, message_text};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

const TITLE: usize = 90;

pub async fn call(hub: &Arc<Hub>, body: &Value) -> Result<Value> {
    let bot = body["botId"].as_str().context("botId is required")?.to_owned();
    let thread = body["threadId"].as_str().filter(|t| !t.is_empty()).map(str::to_owned);
    hub.store.bot(&bot)?.filter(|row| !row.deleted).context("unknown bot")?;
    let hub = hub.clone();
    tokio::task::spawn_blocking(move || {
        let entries = hub.store.outline_entries(&bot, thread.as_deref(), 4000)?;
        Ok(outline(&entries))
    })
    .await?
}

#[derive(Default)]
struct Acc {
    entry_ids: Vec<String>,
    started_at: i64,
    ended_at: i64,
    title: String,
    user_messages: usize,
    agent_replies: usize,
    tools: Vec<Value>,
    artifacts: Vec<Value>,
    approvals: u64,
    pending_approvals: u64,
    errors: Vec<String>,
    queued: bool,
    final_reply: bool,
}

/// One turn's outline, oldest first, with the conversation's totals.
pub fn outline(entries: &[Entry]) -> Value {
    let mut turns: BTreeMap<i64, Acc> = BTreeMap::new();
    for entry in entries {
        if entry.turn <= 0 {
            continue;
        }
        let acc = turns.entry(entry.turn).or_default();
        acc.entry_ids.push(entry.id.clone());
        if acc.started_at == 0 || entry.created_at < acc.started_at {
            acc.started_at = entry.created_at;
        }
        acc.ended_at = acc.ended_at.max(entry.created_at);
        match entry.kind.as_str() {
            "user" => {
                acc.user_messages += 1;
                if acc.title.is_empty() {
                    acc.title = title(&message_text(&entry.data));
                }
                if entry.data["status"] == "queued" {
                    acc.queued = true;
                }
            }
            "agent" => {
                let text = message_text(&entry.data);
                if entry.data["final"] == true {
                    acc.final_reply = true;
                    if acc.title.is_empty() {
                        acc.title = title(&text);
                    }
                }
                if !text.trim().is_empty() {
                    acc.agent_replies += 1;
                }
            }
            "tool" if entry.data["bookkeeping"] != true => {
                let kind = entry.data["toolKind"].as_str().unwrap_or("other");
                let title = entry.data["title"].as_str().or(entry.data["text"].as_str()).unwrap_or_default();
                acc.tools.push(json!({
                    "kind": kind,
                    "title": title,
                    "status": entry.data["status"].as_str().unwrap_or("completed"),
                }));
                if entry.data["status"] == "failed" {
                    acc.errors.push(format!("Tool failed: {title}"));
                }
            }
            "permission" => {
                acc.approvals += 1;
                if entry.data["status"] == "pending" {
                    acc.pending_approvals += 1;
                }
            }
            "notice" => {
                if entry.data["style"] == "error" {
                    let text = entry.data["text"].as_str().unwrap_or("Error");
                    acc.errors.push(title(text));
                }
            }
            _ => {}
        }
        if let Some(artifact) = artifact(entry) {
            if !acc.artifacts.iter().any(|value| value["id"] == artifact["id"]) {
                acc.artifacts.push(artifact);
            }
        }
    }
    let mut total_ms = 0;
    let mut tools = 0;
    let mut artifacts = 0;
    let mut approvals = 0;
    let mut errors = 0;
    let turn_rows: Vec<Value> = turns
        .into_iter()
        .map(|(turn, acc)| {
            let duration = if acc.ended_at > acc.started_at { acc.ended_at - acc.started_at } else { 0 };
            total_ms += duration;
            tools += acc.tools.len();
            artifacts += acc.artifacts.len();
            approvals += acc.approvals;
            errors += acc.errors.len();
            let status = if acc.queued && !acc.final_reply {
                "queued"
            } else if !acc.errors.is_empty() {
                "error"
            } else if acc.user_messages > 0 && !acc.final_reply && acc.agent_replies == 0 {
                "working"
            } else {
                "done"
            };
            json!({
                "turn": turn,
                "title": if acc.title.is_empty() { format!("Turn {turn}") } else { acc.title },
                "entryId": acc.entry_ids.first(),
                "lastEntryId": acc.entry_ids.last(),
                "startedAt": acc.started_at,
                "endedAt": acc.ended_at,
                "durationMs": duration,
                "status": status,
                "userMessages": acc.user_messages,
                "agentReplies": acc.agent_replies,
                "tools": acc.tools,
                "artifacts": acc.artifacts,
                "approvals": acc.approvals,
                "pendingApprovals": acc.pending_approvals,
                "errors": acc.errors,
            })
        })
        .collect();
    let turn_count = turn_rows.len();
    json!({
        "turns": turn_rows,
        "totals": {
            "turns": turn_count,
            "durationMs": total_ms,
            "tools": tools,
            "artifacts": artifacts,
            "approvals": approvals,
            "errors": errors,
        },
    })
}

fn artifact(entry: &Entry) -> Option<Value> {
    let artifact = entry.data["artifact"].as_object()?;
    let id = artifact.get("id")?.as_str()?;
    let title = artifact.get("title").and_then(Value::as_str).unwrap_or("Artifact");
    Some(json!({"id": id, "title": title}))
}

fn title(text: &str) -> String {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = clean.chars();
    let short: String = chars.by_ref().take(TITLE).collect();
    if chars.next().is_some() { format!("{short}…") } else { short }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{EntryKind, Lane, Store};
    use serde_json::json;

    fn entry(kind: &str, turn: i64, at: i64, data: Value) -> Entry {
        Entry {
            id: format!("{kind}-{turn}-{at}"),
            seq: at,
            bot_id: "b".into(),
            rev: at,
            kind: kind.into(),
            turn,
            data,
            created_at: at,
            updated_at: at,
            thread_id: None,
        }
    }

    #[test]
    fn turns_carry_their_tools_artifacts_approvals_and_errors() {
        let entries = [
            entry("user", 1, 1_000, json!({"text": "Build the report", "status": "sent"})),
            entry("tool", 1, 1_500, json!({"toolKind": "execute", "title": "make report", "status": "completed"})),
            entry(
                "agent",
                1,
                2_500,
                json!({"text": "Here it is", "final": true, "artifact": {"id": "a1", "title": "Report"}}),
            ),
            entry("user", 2, 3_000, json!({"text": "Change the title", "status": "sent"})),
            entry("permission", 2, 3_200, json!({"status": "pending", "title": "Edit file"})),
            entry("tool", 2, 3_400, json!({"toolKind": "edit", "title": "edit report", "status": "failed"})),
        ];
        let value = outline(&entries);
        let turns = value["turns"].as_array().unwrap();
        assert_eq!(turns.len(), 2);
        assert_eq!(turns[0]["title"], "Build the report");
        assert_eq!(turns[0]["durationMs"], 1_500);
        assert_eq!(turns[0]["artifacts"][0]["id"], "a1");
        assert_eq!(turns[0]["status"], "done");
        assert_eq!(turns[1]["status"], "error");
        assert_eq!(turns[1]["approvals"], 1);
        assert_eq!(turns[1]["pendingApprovals"], 1);
        assert_eq!(value["totals"]["tools"], 2);
        assert_eq!(value["totals"]["errors"], 1);
    }

    #[test]
    fn an_unanswered_queued_turn_is_not_done() {
        let value = outline(&[entry("user", 3, 5_000, json!({"text": "Still waiting", "status": "queued"}))]);
        assert_eq!(value["turns"][0]["status"], "queued");
        assert!(!value["turns"].as_array().unwrap().is_empty(), "a turn exists");
    }

    #[test]
    fn outline_reads_a_lane_oldest_first() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        store.insert_entry(&Lane::main("b"), EntryKind::User, 1, &json!({"text": "one"})).unwrap();
        store.insert_entry(&Lane::main("b"), EntryKind::User, 2, &json!({"text": "two"})).unwrap();
        store.insert_entry(&Lane::in_thread("b", "branch:x"), EntryKind::User, 3, &json!({"text": "side"})).unwrap();
        let main = store.outline_entries("b", None, 10).unwrap();
        assert_eq!(main.len(), 2);
        assert_eq!(message_text(&main[1].data), "two");
        assert_eq!(store.outline_entries("b", Some("branch:x"), 10).unwrap().len(), 1);
    }
}
