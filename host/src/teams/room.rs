//! The lead bot's control room: the team as a live graph, what each bot is doing, today's
//! budgets, what is blocked, and the safe interventions (pause, ask for a summary, reassign a
//! card, clear a blocker). It composes what the host already knows: the roster and groups, the
//! runtime, the budget tallies, the task board, handoffs and pending approvals.

use crate::LockExt;
use crate::agent::bot::Cmd;
use crate::api::devices::Caller;
use crate::hub::{BotStatus, Hub};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

fn budget_rows(hub: &Hub) -> BTreeMap<String, Value> {
    let status = hub.budget.status(crate::store::now_ms());
    status["budgets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| row["botId"].as_str().map(|id| (id.to_owned(), row.clone())))
        .collect()
}

fn task_rows(hub: &Hub) -> Vec<Value> {
    super::tasks::list(hub, &json!({})).ok().and_then(|value| value["tasks"].as_array().cloned()).unwrap_or_default()
}

fn handoff_rows(hub: &Hub) -> Vec<Value> {
    super::handoff::list(hub, &json!({"limit": 20}))
        .ok()
        .and_then(|value| value["handoffs"].as_array().cloned())
        .unwrap_or_default()
}

fn blockers(hub: &Hub, tasks: &[Value]) -> Vec<Value> {
    let mut rows: Vec<Value> = tasks
        .iter()
        .filter(|task| task["state"] == "blocked")
        .map(|task| {
            json!({
                "kind": "task",
                "botId": task["botId"],
                "taskId": task["id"],
                "title": task["title"],
                "detail": task["blocker"],
                "since": task["updatedAt"],
            })
        })
        .collect();
    for row in hub.store.bots().unwrap_or_default().into_iter().filter(|row| !row.deleted && !row.config.is_group()) {
        let bot = &row.config;
        for approval in hub.store.pending_approvals(&bot.id).unwrap_or_default() {
            rows.push(json!({
                "kind": "approval",
                "botId": bot.id,
                "title": approval.data["title"].as_str().unwrap_or("Approval"),
                "detail": approval.data["detail"].as_str().unwrap_or_default(),
                "since": approval.created_at,
            }));
        }
        for run in hub.routines.runs_for(&bot.id) {
            if matches!(run.status, crate::routines::Status::Failed | crate::routines::Status::Interrupted) {
                rows.push(json!({
                    "kind": "routine",
                    "botId": bot.id,
                    "routineId": run.routine_id,
                    "title": "A routine run failed",
                    "detail": run.detail,
                    "since": run.finished_at.or(run.started_at),
                }));
            }
        }
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row["since"].as_i64().unwrap_or(0)));
    rows.truncate(50);
    rows
}

fn usage_rows(hub: &Hub) -> Vec<Value> {
    let usage = hub.usage.locked().clone();
    usage
        .providers
        .into_iter()
        .map(|provider| {
            let tightest = provider
                .windows
                .iter()
                .filter(|window| window.text.is_none())
                .map(|window| window.percent)
                .fold(0.0_f64, f64::max);
            json!({
                "id": provider.id,
                "name": provider.name,
                "percent": tightest,
                "source": provider.source,
                "updatedAt": provider.updated_at,
            })
        })
        .collect()
}

pub fn overview(hub: &Hub, caller: &Caller, _b: &Value) -> Result<Value> {
    let budgets = budget_rows(hub);
    let tasks = task_rows(hub);
    let handoffs = handoff_rows(hub);
    let role_view = super::roles::list(hub, caller, &json!({}))?;
    let mut nodes = Vec::new();
    let mut groups = Vec::new();
    let mut links = Vec::new();
    let mut working = 0;
    let mut needs_input = 0;
    for row in hub.store.bots()?.into_iter().filter(|row| !row.deleted) {
        let bot = row.config;
        let runtime = hub.runtime(&bot.id);
        if runtime.status == BotStatus::Working {
            working += 1;
        }
        if runtime.status == BotStatus::NeedsInput {
            needs_input += 1;
        }
        let budget = budgets.get(&bot.id).cloned().unwrap_or_default();
        let open = tasks
            .iter()
            .filter(|task| {
                task["botId"].as_str() == Some(bot.id.as_str())
                    && (task["state"] == "doing" || task["state"] == "blocked")
            })
            .count();
        if bot.is_group() {
            groups.push(json!({
                "botId": bot.id,
                "name": bot.name,
                "members": bot.members.clone(),
                "status": runtime.status,
            }));
            for member in &bot.members {
                links.push(json!({"from": bot.id, "to": member, "kind": "group"}));
            }
            continue;
        }
        nodes.push(json!({
            "botId": bot.id,
            "name": bot.name,
            "kind": "bot",
            "lead": bot.lead,
            "hidden": bot.hidden,
            "backend": bot.backend,
            "model": bot.model,
            "status": runtime.status,
            "activity": runtime.activity,
            "startedAt": runtime.started_at,
            "tasks": open,
            "budget": {
                "used": budget["used"].as_u64().unwrap_or(0),
                "limit": budget["limit"],
                "level": budget["level"],
            },
            "canPause": matches!(runtime.status, BotStatus::Working | BotStatus::NeedsInput),
            "canAskSummary": true,
        }));
    }
    for row in &handoffs {
        links.push(json!({
            "from": row["fromBotId"],
            "to": row["toBotId"],
            "kind": "handoff",
            "status": row["status"],
        }));
    }
    let blocked = blockers(hub, &tasks);
    let open_tasks = tasks.iter().filter(|task| task["state"] != "done").count();
    let active_handoffs = handoffs.iter().filter(|row| row["status"] == "queued" || row["status"] == "running").count();
    Ok(json!({
        "summary": {
            "bots": nodes.len(),
            "groups": groups.len(),
            "working": working,
            "needsInput": needs_input,
            "blocked": blocked.len(),
            "tasksOpen": open_tasks,
            "handoffsActive": active_handoffs,
        },
        "nodes": nodes,
        "groups": groups,
        "links": links,
        "blockers": blocked,
        "tasks": tasks,
        "handoffs": handoffs,
        "roles": role_view["bots"],
        "roleMatrix": super::roles::matrix(),
        "rolePresets": super::roles::presets(),
        "audit": super::audit::list(hub, &json!({"limit": 30}))["lines"].clone(),
        "budgets": hub.budget.status(crate::store::now_ms()),
        "usage": usage_rows(hub),
        "controls": control_rows(),
    }))
}

fn control_rows() -> Value {
    json!([
        {"id": "pause", "label": "Pause", "icon": "pause.fill", "detail": "Stop the running turn.", "needs": "bot"},
        {"id": "askSummary", "label": "Ask for a summary", "icon": "text.bubble", "detail": "The bot answers in its chat.", "needs": "bot"},
        {"id": "reassign", "label": "Reassign", "icon": "arrow.triangle.swap", "detail": "Give a task to another bot.", "needs": "task"},
        {"id": "clearBlocker", "label": "Clear blocker", "icon": "checkmark.circle", "detail": "Move a blocked task back to todo.", "needs": "task"},
    ])
}

pub fn controls(_hub: &Hub, _caller: &Caller) -> Result<Value> {
    Ok(json!({"controls": control_rows()}))
}

pub fn action(hub: &Arc<Hub>, caller: &Caller, b: &Value) -> Result<Value> {
    let action = b["action"].as_str().unwrap_or_default();
    match action {
        "pause" => {
            let bot = bot(hub, b)?;
            hub.stop_bot(&bot)?;
        }
        "askSummary" => {
            let bot = bot(hub, b)?;
            hub.send_cmd(
                &bot,
                Cmd::Prompt {
                    text: "The user asks from the control room for a brief status: what you are doing, what is blocked, and what happens next. Keep it short.".into(),
                    call: None,
                },
            )?;
        }
        "reassign" => {
            let task = task(b)?;
            let to = b["botId"].as_str().ok_or_else(|| anyhow::anyhow!("`botId` is required"))?;
            ensure!(
                hub.store.bot(to)?.is_some_and(|row| !row.deleted && !row.config.is_group()),
                "{to} is not a bot on this computer"
            );
            super::tasks::apply(
                hub,
                "controlRoom",
                &json!({
                    "taskId": task,
                    "botId": to,
                    "state": "doing",
                    "evidence": "Reassigned from the control room",
                }),
            )?;
        }
        "clearBlocker" => {
            let task = task(b)?;
            super::tasks::apply(hub, "controlRoom", &json!({"taskId": task, "state": "todo", "blocker": ""}))?;
        }
        other => anyhow::bail!("`action` is pause, askSummary, reassign or clearBlocker, not {other}"),
    }
    overview(hub, caller, &json!({}))
}

fn bot(hub: &Hub, b: &Value) -> Result<String> {
    let id = b["botId"].as_str().ok_or_else(|| anyhow::anyhow!("`botId` is required"))?;
    ensure!(
        hub.store.bot(id)?.is_some_and(|row| !row.deleted && !row.config.is_group()),
        "{id} is not a bot on this computer"
    );
    Ok(id.to_owned())
}

fn task(b: &Value) -> Result<String> {
    b["taskId"].as_str().map(str::to_owned).ok_or_else(|| anyhow::anyhow!("`taskId` is required"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controls_name_what_each_action_needs() {
        let controls = control_rows();
        let rows = controls.as_array().unwrap();
        assert!(rows.iter().any(|row| row["id"] == "pause" && row["needs"] == "bot"));
        assert!(rows.iter().any(|row| row["id"] == "reassign" && row["needs"] == "task"));
    }
}
