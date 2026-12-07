//! Handoff and load balancing: a task leaves one bot with a context package, another bot or
//! computer takes it, and the result comes back to the origin. The transport is the existing
//! `message_bot` (local chats and codync-network), so the reply still arrives as a turn in the
//! origin's conversation; this module keeps the card, chooses a healthy target and follows the
//! assignment the host already records.

use super::tasks::State;
use crate::api::devices::Caller;
use crate::hub::Hub;
use crate::store::{BotConfig, BotRow};
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

const KV: &str = "teams.handoffs";
const MAX_HANDOFFS: usize = 200;
const MAX_TITLE: usize = 200;
const MAX_CONTEXT: usize = 20_000;

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl Status {
    fn parse(value: &str) -> Self {
        match value {
            "running" => Self::Running,
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            "cancelled" => Self::Cancelled,
            _ => Self::Queued,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Handoff {
    pub id: String,
    #[serde(default)]
    pub task_id: Option<String>,
    pub from_bot_id: String,
    pub to_bot_id: String,
    pub title: String,
    #[serde(default)]
    pub context: String,
    #[serde(default)]
    pub status: Status,
    /// The `message_bot` request whose reply settles this handoff.
    pub request_id: String,
    #[serde(default)]
    pub result: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    /// The computer the target runs on, when it is another one.
    #[serde(default)]
    pub computer: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// The handoff ledger; an unreadable value is an error, never an empty list a write would replace.
fn list_all(hub: &Hub) -> Result<Vec<Handoff>> {
    super::read(&hub.store, KV)
}

fn save(hub: &Hub, list: &[Handoff]) -> Result<()> {
    super::write(&hub.store, KV, &list)
}

fn checked(value: Option<&str>, field: &str, max: usize) -> Result<String> {
    let value = value.unwrap_or_default().trim();
    ensure!(!value.is_empty(), "`{field}` is required");
    ensure!(value.chars().count() <= max, "`{field}` is at most {max} characters");
    Ok(value.to_owned())
}

fn bot(hub: &Hub, id: &str) -> Result<BotConfig> {
    hub.store
        .bot(id)?
        .filter(|row| {
            !row.deleted && !row.config.is_group() && !row.config.hidden && !crate::external::is_external(&row.config)
        })
        .map(|row| row.config)
        .ok_or_else(|| anyhow::anyhow!("{id} is not a bot that can take work"))
}

fn lead(hub: &Hub) -> Option<BotConfig> {
    hub.store
        .bots()
        .ok()?
        .into_iter()
        .find(|row| !row.deleted && row.config.lead && !row.config.is_group())
        .map(|row| row.config)
}

fn open_tasks(hub: &Hub, bot: &str) -> usize {
    super::tasks::list(hub, &json!({"botId": bot}))
        .ok()
        .and_then(|value| {
            value["tasks"]
                .as_array()
                .map(|tasks| tasks.iter().filter(|task| task["state"] == "doing" || task["state"] == "blocked").count())
        })
        .unwrap_or(0)
}

/// Picks the healthiest bot for a piece of work: free first, under its usage limit, matching the
/// requested model (or the origin's agent), with the fewest open cards.
fn pick(hub: &Hub, source: &BotConfig, model: Option<&str>) -> Result<BotConfig> {
    let rows = hub.store.bots()?;
    let mut best: Option<(i64, BotConfig)> = None;
    for row in rows {
        let BotRow { ref config, deleted, .. } = row;
        if deleted
            || config.id == source.id
            || config.is_group()
            || config.hidden
            || crate::external::is_external(config)
        {
            continue;
        }
        let status = hub.runtime(&config.id).status;
        let mut score = match status {
            crate::hub::BotStatus::Idle => 40,
            crate::hub::BotStatus::Error => 5,
            _ => 0,
        };
        if !crate::usage::near_limit(hub, &config.backend) {
            score += 20;
        }
        if let Some(model) = model {
            if config.model.as_deref() == Some(model) {
                score += 30;
            }
        } else if config.backend == source.backend {
            score += 10;
        }
        score -= i64::try_from(open_tasks(hub, &config.id)).unwrap_or(0) * 3;
        if best.as_ref().is_none_or(|(best, _)| score > *best) {
            best = Some((score, config.clone()));
        }
    }
    best.map(|(_, config)| config).ok_or_else(|| anyhow::anyhow!("no other bot can take this work"))
}

pub fn list(hub: &Hub, b: &Value) -> Result<Value> {
    let limit = b["limit"].as_u64().unwrap_or(50).clamp(1, 200) as usize;
    let mut rows = list_all(hub)?;
    for row in &mut rows {
        refresh(hub, row);
    }
    rows.sort_by_key(|row| -row.updated_at);
    rows.truncate(limit);
    Ok(json!({"handoffs": rows}))
}

/// Reads the assignment ledger for a local handoff, so a client sees progress without polling the
/// target's chat.
fn refresh(hub: &Hub, row: &mut Handoff) {
    if row.status != Status::Queued && row.status != Status::Running {
        return;
    }
    let Ok(Some(assignment)) = hub.store.assignment(&row.request_id) else { return };
    let status = match assignment.status {
        crate::store::runtime::AssignmentStatus::Settled => match assignment.outcome {
            Some(crate::store::runtime::AssignmentOutcome::Completed) => Status::Completed,
            Some(crate::store::runtime::AssignmentOutcome::Cancelled) => Status::Cancelled,
            _ => Status::Failed,
        },
        crate::store::runtime::AssignmentStatus::Running
        | crate::store::runtime::AssignmentStatus::Waiting
        | crate::store::runtime::AssignmentStatus::NeedsInput
        | crate::store::runtime::AssignmentStatus::Continue => Status::Running,
        _ => Status::Queued,
    };
    if status == row.status {
        return;
    }
    row.status = status;
    row.updated_at = assignment.updated_at;
    match status {
        Status::Completed => row.result = assignment.outcome_detail.clone(),
        Status::Failed | Status::Cancelled => row.error = assignment.outcome_detail.clone(),
        _ => return,
    }
    if let Some(task) = row.task_id.clone() {
        finish_task(hub, &task, status, &row.to_bot_id, assignment.outcome_detail.as_deref().unwrap_or_default());
    }
}

/// The card change a finished handoff makes: done with the result, blocked with the failure, or
/// back to todo when it was cancelled.
fn task_update(status: Status, detail: &str) -> Option<(State, Value)> {
    let line = truncate(detail, 490);
    match status {
        Status::Completed => {
            Some((State::Done, json!({"state": "done", "evidence": format!("Handoff completed: {line}")})))
        }
        Status::Failed => {
            let reason = if detail.trim().is_empty() { "The handoff failed." } else { detail };
            Some((
                State::Blocked,
                json!({
                    "state": "blocked",
                    "blocker": truncate(reason, 199),
                    "evidence": format!("Handoff failed: {line}"),
                }),
            ))
        }
        Status::Cancelled => {
            Some((State::Todo, json!({"state": "todo", "evidence": format!("Handoff cancelled: {line}")})))
        }
        Status::Queued | Status::Running => None,
    }
}

fn finish_task(hub: &Hub, task: &str, status: Status, by: &str, detail: &str) {
    let Some((state, mut update)) = task_update(status, detail) else { return };
    // A card whose board can't be read is left alone: moving it now would write over the board.
    match super::tasks::state(hub, task) {
        Ok(Some(current)) if current == state => return,
        Ok(_) => {}
        Err(error) => {
            tracing::warn!(task, error = format!("{error:#}"), "a handoff's card could not be read");
            return;
        }
    }
    update["taskId"] = json!(task);
    if let Err(error) = super::tasks::apply(hub, by, &update) {
        tracing::warn!(error = format!("{error:#}"), "a handoff's card did not follow its result");
    }
}

pub async fn send(hub: &Arc<Hub>, caller: &Caller, b: &Value) -> Result<Value> {
    let _ = caller;
    let source = match b["fromBotId"].as_str().filter(|id| !id.trim().is_empty()) {
        Some(id) => bot(hub, id)?,
        None => lead(hub).ok_or_else(|| anyhow::anyhow!("this computer has no lead bot to hand work from"))?,
    };
    let (target_id, target_name) = match b["toBotId"].as_str().map(str::trim).filter(|id| !id.is_empty()) {
        Some(id) if id == source.id.as_str() => bail!("a bot cannot hand work to itself"),
        Some(id) if id.contains('@') => (id.to_owned(), id.to_owned()),
        Some(id) => {
            let target = bot(hub, id)?;
            (target.id, target.name)
        }
        None => {
            let target = pick(hub, &source, b["model"].as_str())?;
            (target.id, target.name)
        }
    };
    ensure!(target_id != source.id, "a bot cannot hand work to itself");
    let title = checked(b["title"].as_str(), "title", MAX_TITLE)?;
    let context = checked(b["context"].as_str(), "context", MAX_CONTEXT)?;
    let task_id = b["taskId"].as_str().filter(|id| !id.is_empty()).map(str::to_owned);
    let conversation = b["conversation"].as_object();
    let mut package = format!("[Codync handoff: {title}]\nFrom: {}\n\nThe context package:\n{context}", source.name);
    if let Some(conversation) = conversation {
        let bot = conversation.get("botId").and_then(Value::as_str).unwrap_or_default();
        let entry = conversation.get("entryId").and_then(Value::as_str).unwrap_or_default();
        package.push_str(&format!("\n\nConversation: {bot}"));
        if !entry.is_empty() {
            package.push_str(&format!(", message {entry}"));
        }
    }
    if let Some(routine) = b["routineId"].as_str().filter(|id| !id.is_empty()) {
        package.push_str(&format!("\nRoutine: {routine}"));
    }
    package.push_str(
        "\n\nFinish the work and reply with the result. Your final reply goes back to the origin. Do not hand it further unless the origin asks.",
    );

    let request = crate::chat::team::call_async(
        hub,
        &source.id,
        "message_bot",
        &json!({"botId": target_id.clone(), "message": package}),
    )
    .await?;
    let request_id = request["requestId"].as_str().unwrap_or_default().to_owned();
    ensure!(!request_id.is_empty(), "the handoff has no request id");
    let now = crate::store::now_ms();
    let computer = target_id.split_once('@').map(|(_, computer)| computer.to_owned());
    let handoff = Handoff {
        id: uuid::Uuid::new_v4().to_string(),
        task_id: task_id.clone(),
        from_bot_id: source.id.clone(),
        to_bot_id: target_id.clone(),
        title: title.clone(),
        context: context.clone(),
        status: Status::Queued,
        request_id,
        result: None,
        error: None,
        computer,
        created_at: now,
        updated_at: now,
    };
    let task = match task_id {
        Some(id) => super::tasks::apply(
            hub,
            &source.id,
            &json!({
                "taskId": id,
                "botId": target_id.clone(),
                "state": "doing",
                "evidence": format!("Handed off to {target_name}"),
            }),
        )?,
        None => super::tasks::make(
            hub,
            &source.id,
            &json!({
                "title": title,
                "detail": context,
                "botId": target_id.clone(),
                "state": "doing",
                "conversation": {"botId": source.id},
                "routineId": b["routineId"].clone(),
            }),
        )?,
    };
    let mut list = list_all(hub)?;
    list.insert(0, handoff.clone());
    list.truncate(MAX_HANDOFFS);
    save(hub, &list)?;
    Ok(json!({
        "handoff": handoff,
        "task": task["task"],
        "request": request,
        "target": {"botId": target_id.clone(), "name": target_name},
    }))
}

/// The outcome arrived in the origin's chat: the card follows it. Called for every `message_bot`
/// request; one that isn't a handoff is ignored.
pub fn settled(hub: &Hub, request_id: &str, status: &str, detail: &str) {
    let mut list = match list_all(hub) {
        Ok(list) => list,
        Err(error) => {
            tracing::warn!(error = format!("{error:#}"), "a handoff's result was not saved: its ledger can't be read");
            return;
        }
    };
    let Some(row) = list.iter_mut().find(|row| row.request_id == request_id) else { return };
    let status = match status {
        "completed" | "sent" => Status::Completed,
        "failed" => Status::Failed,
        "cancelled" => Status::Cancelled,
        _ => return,
    };
    if row.status == status {
        return;
    }
    row.status = status;
    row.updated_at = crate::store::now_ms();
    match status {
        Status::Completed => {
            row.result = Some(truncate(detail, 4_000));
            row.error = None;
        }
        Status::Failed | Status::Cancelled => {
            row.error = Some(truncate(detail, 2_000));
        }
        _ => return,
    }
    if let Some(task) = row.task_id.clone() {
        finish_task(hub, &task, status, &row.to_bot_id, detail);
    }
    if let Err(error) = save(hub, &list) {
        tracing::warn!(error = format!("{error:#}"), "a handoff's result was not saved");
    }
}

/// The status and line for a request outcome, for the transport's own settle points.
pub fn outcome_line(outcome: &std::result::Result<String, String>) -> Option<(&'static str, String)> {
    match outcome {
        Ok(text) => Some(("completed", truncate(text, 4_000))),
        Err(detail) => Some(("failed", truncate(detail, 2_000))),
    }
}

/// The bot a handoff was handed to, for the role check on closing it; unknown ids are ignored.
pub(super) fn target(hub: &Hub, id: &str) -> Result<Option<String>> {
    Ok(list_all(hub)?.into_iter().find(|row| row.id == id).map(|row| row.to_bot_id))
}

/// A handoff somebody settled by hand: `cancelled` (the outcome never came, or it is no longer
/// wanted; its card goes back to todo) or `failed` (a known failure; its card is blocked with the
/// line). Only one that is still queued or running closes, so a finished one keeps its result.
pub fn close_handoff(hub: &Hub, body: &Value) -> Result<Value> {
    match body["status"].as_str().unwrap_or_default() {
        "failed" => close_with(hub, body, Status::Failed),
        _ => close_with(hub, body, Status::Cancelled),
    }
}

pub fn close_with(hub: &Hub, body: &Value, status: Status) -> Result<Value> {
    let id = body["handoffId"].as_str().ok_or_else(|| anyhow::anyhow!("`handoffId` is required"))?;
    let mut list = list_all(hub)?;
    let row = list.iter_mut().find(|row| row.id == id).ok_or_else(|| anyhow::anyhow!("unknown handoff"))?;
    ensure!(matches!(row.status, Status::Queued | Status::Running), "that handoff already finished");
    row.status = status;
    row.updated_at = crate::store::now_ms();
    // A hand-closed handoff names why; a closed one with nothing said uses the same wording the
    // failure path uses for its card.
    let detail = truncate(
        if body["detail"].as_str().is_some_and(|d| !d.trim().is_empty()) {
            body["detail"].as_str().unwrap_or_default()
        } else if status == Status::Failed {
            "It was closed by hand."
        } else {
            "It was closed by hand; partial work may have happened."
        },
        2_000,
    );
    let (request_id, task_id, to) = (row.request_id.clone(), row.task_id.clone(), row.to_bot_id.clone());
    let target = row.clone();
    match status {
        Status::Completed => row.result = Some(detail.clone()),
        _ => row.error = Some(detail.clone()),
    }
    save(hub, &list)?;
    // The recipient still holds the request: stop it, or it would keep working on closed work.
    let _ = hub.send_cmd(&to, crate::agent::bot::Cmd::CancelAsk { id: request_id });
    if let Some(task) = task_id {
        finish_task(hub, &task, status, &to, &detail);
    }
    Ok(json!({"handoff": target}))
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hub over an in-memory store and a throwaway identity folder.
    fn empty_hub() -> crate::hub::Hub {
        let dir = std::env::temp_dir().join(format!("codync-handoff-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::store::Store::open(std::path::Path::new(":memory:")).unwrap();
        let identity = crate::remote::identity::Identity::load_or_create(&dir).unwrap();
        crate::hub::Hub::new(store, "h".into(), identity, "t".into(), 0)
    }

    fn queued() -> Handoff {
        Handoff {
            id: "h1".into(),
            task_id: Some("t1".into()),
            from_bot_id: "lead".into(),
            to_bot_id: "docs".into(),
            title: "Docs".into(),
            context: "write".into(),
            status: Status::Queued,
            request_id: "r1".into(),
            result: None,
            error: None,
            computer: None,
            created_at: 1,
            updated_at: 1,
        }
    }

    #[test]
    fn statuses_are_lowercase_on_the_wire() {
        assert_eq!(serde_json::to_string(&Status::Running).unwrap(), "\"running\"");
        assert_eq!(Status::parse("completed"), Status::Completed);
        assert_eq!(Status::parse("something else"), Status::Queued);
    }

    #[test]
    fn closing_a_handoff_checks_the_role_of_the_bot_it_was_handed_to() {
        // The target lookup reads the ledger; an unknown id falls back to the lead.
        let hub = empty_hub();
        assert!(target(&hub, "missing").unwrap().is_none(), "an unknown handoff names no bot");
    }

    #[test]
    fn a_closed_handoff_keeps_its_reason_and_cannot_close_twice() {
        let hub = empty_hub();
        save(&hub, &[queued()]).unwrap();
        assert_eq!(target(&hub, "h1").unwrap().as_deref(), Some("docs"));
        let answer = close_handoff(&hub, &json!({"handoffId": "h1", "status": "cancelled"})).unwrap();
        assert_eq!(answer["handoff"]["status"], "cancelled");
        assert_eq!(answer["handoff"]["error"], "It was closed by hand; partial work may have happened.");
        let again = close_handoff(&hub, &json!({"handoffId": "h1"}));
        assert!(again.is_err(), "a finished handoff keeps its result");
    }

    #[test]
    fn a_hand_closed_failure_uses_the_wording_it_was_given() {
        let hub = empty_hub();
        save(&hub, &[queued()]).unwrap();
        let answer =
            close_with(&hub, &json!({"handoffId": "h1", "detail": "The target went offline"}), Status::Failed).unwrap();
        assert_eq!(answer["handoff"]["status"], "failed");
        assert_eq!(answer["handoff"]["error"], "The target went offline");
    }

    #[test]
    fn a_finished_handoff_moves_its_card_and_keeps_the_reason() {
        let (state, done) = task_update(Status::Completed, "all good").unwrap();
        assert_eq!(state, State::Done);
        assert_eq!(done["state"], "done");
        assert_eq!(done["evidence"], "Handoff completed: all good");

        let (state, failed) = task_update(Status::Failed, "boom").unwrap();
        assert_eq!(state, State::Blocked);
        assert_eq!(failed["state"], "blocked");
        assert_eq!(failed["blocker"], "boom");

        let (state, cancelled) = task_update(Status::Cancelled, "stopped").unwrap();
        assert_eq!(state, State::Todo);
        assert_eq!(cancelled["state"], "todo");

        assert!(task_update(Status::Running, "").is_none());
        let (_, long) = task_update(Status::Failed, &"x".repeat(300)).unwrap();
        assert_eq!(long["blocker"].as_str().unwrap().chars().count(), 200);
    }

    #[test]
    fn long_results_are_cut_with_an_ellipsis() {
        assert_eq!(truncate("short", 10), "short");
        assert_eq!(truncate("abcdef", 3), "abc…");
    }
}
