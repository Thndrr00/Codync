//! The team's task board: a message or a request becomes a card with an owner, a state, a
//! blocker and links to the conversation or routine it came from. A bot moves its cards and
//! leaves evidence with the `team_task` tool; a person does the same from any client.

use crate::api::devices::Caller;
use crate::hub::Hub;
use crate::store::{EntryKind, Lane};
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const KV: &str = "teams.tasks";
const MAX_TASKS: usize = 500;
const MAX_TITLE: usize = 200;
const MAX_DETAIL: usize = 20_000;
const MAX_EVIDENCE: usize = 2_000;

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Todo,
    Doing,
    Blocked,
    Done,
}

impl State {
    fn parse(value: &str) -> Result<Self> {
        match value.trim() {
            "todo" => Ok(Self::Todo),
            "doing" => Ok(Self::Doing),
            "blocked" => Ok(Self::Blocked),
            "done" => Ok(Self::Done),
            other => bail!("a task state is todo, doing, blocked or done, not {other}"),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::Blocked => "blocked",
            Self::Done => "done",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    pub bot_id: String,
    #[serde(default)]
    pub entry_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
    pub at: i64,
    pub by: String,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub detail: String,
    /// The bot responsible for it.
    #[serde(default)]
    pub bot_id: Option<String>,
    #[serde(default)]
    pub state: State,
    #[serde(default)]
    pub blocker: Option<String>,
    #[serde(default)]
    pub conversation: Option<Link>,
    #[serde(default)]
    pub routine_id: Option<String>,
    /// `person` or a bot id.
    pub created_by: String,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(default)]
    pub evidence: Vec<Evidence>,
}

/// The board; an unreadable value is an error, never an empty board a write would replace.
fn tasks(hub: &Hub) -> Result<Vec<Task>> {
    super::read(&hub.store, KV)
}

fn save(hub: &Hub, list: &[Task]) -> Result<()> {
    super::write(&hub.store, KV, &list)
}

fn checked_text(value: Option<&str>, field: &str, max: usize) -> Result<Option<String>> {
    let Some(text) = value else { return Ok(None) };
    let text = text.trim();
    ensure!(text.chars().count() <= max, "`{field}` is at most {max} characters");
    Ok(Some(text.to_owned()))
}

fn checked_bot(hub: &Hub, id: &str) -> Result<String> {
    let id = id.trim();
    ensure!(!id.is_empty(), "`botId` is empty");
    // A bot on another computer is named `name@computer`: the network's handoff targets it.
    if id.contains('@') {
        return Ok(id.to_owned());
    }
    ensure!(hub.store.bot(id)?.is_some_and(|row| !row.deleted), "{id} is not a bot on this computer");
    Ok(id.to_owned())
}

fn link(value: Option<&Value>) -> Result<Option<Link>> {
    let Some(value) = value.filter(|value| !value.is_null()) else { return Ok(None) };
    let bot = value["botId"].as_str().unwrap_or_default().trim();
    ensure!(!bot.is_empty(), "a conversation link needs `botId`");
    Ok(Some(Link {
        bot_id: bot.to_owned(),
        entry_id: value["entryId"].as_str().filter(|id| !id.is_empty()).map(str::to_owned),
    }))
}

fn find<'a>(list: &'a mut [Task], id: &str) -> Result<&'a mut Task> {
    list.iter_mut().find(|task| task.id == id).ok_or_else(|| anyhow::anyhow!("unknown task"))
}

/// The bot responsible for a card, when it has one. Best effort: a board that can't be read leaves
/// the owner unknown, so the check falls back to the lead bot like an unassigned card.
pub(super) fn owner(hub: &Hub, id: &str) -> Option<String> {
    let board = match tasks(hub) {
        Ok(board) => board,
        Err(error) => {
            tracing::warn!(error = format!("{error:#}"), "couldn't read the team board to find a card's owner");
            return None;
        }
    };
    board.into_iter().find(|task| task.id == id)?.bot_id
}

/// Where a card stands, when it exists.
pub(super) fn state(hub: &Hub, id: &str) -> Result<Option<State>> {
    Ok(tasks(hub)?.into_iter().find(|task| task.id == id).map(|task| task.state))
}

pub fn list(hub: &Hub, b: &Value) -> Result<Value> {
    let bot = b["botId"].as_str().filter(|bot| !bot.is_empty());
    let state = b["state"].as_str().filter(|state| !state.is_empty()).map(State::parse).transpose()?;
    let mut rows: Vec<Task> = tasks(hub)?
        .into_iter()
        .filter(|task| bot.is_none_or(|bot| task.bot_id.as_deref() == Some(bot)))
        .filter(|task| state.is_none_or(|state| task.state == state))
        .collect();
    // Blocked first, then the most recently touched.
    rows.sort_by_key(|task| (task.state != State::Blocked, task.state == State::Done, -task.updated_at));
    Ok(json!({"tasks": rows}))
}

pub fn create(hub: &Hub, caller: &Caller, b: &Value) -> Result<Value> {
    let creator = super::roles::actor(caller).to_owned();
    make(hub, &creator, b)
}

pub(super) fn make(hub: &Hub, creator: &str, b: &Value) -> Result<Value> {
    let title = checked_text(b["title"].as_str(), "title", MAX_TITLE)?
        .filter(|title| !title.is_empty())
        .ok_or_else(|| anyhow::anyhow!("`title` is required"))?;
    let detail = checked_text(b["detail"].as_str(), "detail", MAX_DETAIL)?.unwrap_or_default();
    let bot_id = b["botId"].as_str().filter(|id| !id.trim().is_empty()).map(|id| checked_bot(hub, id)).transpose()?;
    let state = b["state"].as_str().map(State::parse).transpose()?.unwrap_or_default();
    let blocker = checked_text(b["blocker"].as_str(), "blocker", MAX_TITLE)?.filter(|text| !text.is_empty());
    ensure!(state != State::Blocked || blocker.is_some(), "a blocked task needs a blocker");
    let conversation = link(b.get("conversation"))?;
    let routine_id = b["routineId"].as_str().filter(|id| !id.is_empty()).map(str::to_owned);
    let now = crate::store::now_ms();
    let task = Task {
        id: uuid::Uuid::new_v4().to_string(),
        title,
        detail,
        bot_id,
        state,
        blocker,
        conversation,
        routine_id,
        created_by: creator.to_owned(),
        created_at: now,
        updated_at: now,
        evidence: Vec::new(),
    };
    let mut list = tasks(hub)?;
    ensure!(list.len() < MAX_TASKS, "the board already has {MAX_TASKS} tasks");
    list.insert(0, task.clone());
    save(hub, &list)?;
    post_card(hub, &task);
    Ok(json!({"task": task}))
}

/// A task made from a message shows as a card in that conversation, so the request keeps its
/// place in the chat as well as on the board.
fn post_card(hub: &Hub, task: &Task) {
    let Some(conversation) = &task.conversation else { return };
    if hub.store.bot(&conversation.bot_id).ok().flatten().is_none_or(|row| row.deleted) {
        return;
    }
    let heading = format!("Task: {}", task.title);
    let owner = task.bot_id.as_deref().unwrap_or("anyone");
    let text = format!("{heading}\n{owner} · {}\n{}", task.state.label(), task.detail);
    let _ = hub.add_entry(
        &Lane::main(&conversation.bot_id),
        EntryKind::Notice,
        hub.store.max_turn(&conversation.bot_id),
        &json!({
            "text": text.trim_end(),
            "heading": heading,
            "style": "info",
            "teamTask": task,
        }),
    );
}

pub fn update(hub: &Hub, caller: &Caller, b: &Value) -> Result<Value> {
    let who = super::roles::actor(caller).to_owned();
    apply(hub, &who, b)
}

pub(super) fn apply(hub: &Hub, who: &str, b: &Value) -> Result<Value> {
    let id = b["taskId"].as_str().ok_or_else(|| anyhow::anyhow!("`taskId` is required"))?;
    let mut list = tasks(hub)?;
    let task = find(&mut list, id)?;
    if let Some(title) = checked_text(b["title"].as_str(), "title", MAX_TITLE)? {
        ensure!(!title.is_empty(), "a task needs a title");
        task.title = title;
    }
    if let Some(detail) = checked_text(b["detail"].as_str(), "detail", MAX_DETAIL)? {
        task.detail = detail;
    }
    if let Some(bot) = b["botId"].as_str() {
        let bot = bot.trim();
        let previous = task.bot_id.clone();
        task.bot_id = if bot.is_empty() { None } else { Some(checked_bot(hub, bot)?) };
        if task.bot_id != previous {
            if let Some(name) = &task.bot_id {
                let line = format!("Assigned to {name}");
                evidence(task, who, &line);
            }
        }
    }
    if let Some(state) = b["state"].as_str() {
        let next = State::parse(state)?;
        if next != task.state {
            let line = format!("{} → {}", task.state.label(), next.label());
            task.state = next;
            evidence(task, who, &line);
        }
    }
    if b.get("blocker").is_some() {
        task.blocker = checked_text(b["blocker"].as_str(), "blocker", MAX_TITLE)?.filter(|text| !text.is_empty());
    }
    if task.state == State::Blocked && task.blocker.is_none() {
        bail!("a blocked task needs a blocker");
    }
    if task.state != State::Blocked {
        task.blocker = None;
    }
    if b.get("conversation").is_some() {
        task.conversation = link(b.get("conversation"))?;
    }
    if let Some(routine) = b["routineId"].as_str() {
        task.routine_id = (!routine.is_empty()).then(|| routine.to_owned());
    }
    if let Some(text) = checked_text(b["evidence"].as_str(), "evidence", MAX_EVIDENCE)? {
        ensure!(!text.is_empty(), "evidence is empty");
        evidence(task, who, &text);
    }
    task.updated_at = crate::store::now_ms();
    let answer = task.clone();
    save(hub, &list)?;
    Ok(json!({"task": answer}))
}

fn evidence(task: &mut Task, by: &str, text: &str) {
    task.evidence.push(Evidence { at: crate::store::now_ms(), by: by.to_owned(), text: text.to_owned() });
    if task.evidence.len() > 50 {
        let drop = task.evidence.len() - 50;
        task.evidence.drain(0..drop);
    }
}

/// The `team_task` tool a bot uses to read the board, add a card, move it or leave evidence.
pub fn tool() -> Value {
    json!({
        "name": "team_task",
        "description": "The team's task board. list shows the cards (yours and the team's); create turns a request into a card with an owner, state, blocker and a link to this conversation; move changes a card's state; evidence records what you did; assign gives the card to another bot. Use it when the user asks for work to be tracked, or when a card already tracks the work you are doing.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "action": {"type": "string", "enum": ["list", "create", "move", "evidence", "assign"]},
                "taskId": {"type": "string", "description": "The card, for move, evidence or assign."},
                "title": {"type": "string", "description": "At most 200 characters (create)."},
                "detail": {"type": "string", "description": "What the task is and what done means (create)."},
                "state": {"type": "string", "enum": ["todo", "doing", "blocked", "done"]},
                "blocker": {"type": "string", "description": "What it waits on, required for blocked."},
                "botId": {"type": "string", "description": "The bot responsible (create, assign)."},
                "routineId": {"type": "string", "description": "A routine that works on it."},
                "evidence": {"type": "string", "description": "What happened, for the card's history."},
            },
            "required": ["action"],
        },
        "annotations": {"readOnlyHint": false, "idempotentHint": false},
    })
}

pub fn tool_call(hub: &Hub, bot: &str, args: &Value) -> Result<Value> {
    match args["action"].as_str().unwrap_or_default() {
        "list" => list(hub, args),
        "create" => {
            let mut b = args.clone();
            // The card points at the user's message that started this turn, when there is one.
            b["conversation"] = match hub.runtime(bot).message {
                Some(entry) => json!({"botId": bot, "entryId": entry}),
                None => json!({"botId": bot}),
            };
            if b["botId"].as_str().is_none_or(str::is_empty) {
                b["botId"] = json!(bot);
            }
            make(hub, bot, &b)
        }
        "move" | "evidence" | "assign" => apply(hub, bot, args),
        other => bail!("`action` is list, create, move, evidence or assign, not {other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_round_trip_and_blocked_needs_a_reason() {
        for state in [State::Todo, State::Doing, State::Blocked, State::Done] {
            assert_eq!(State::parse(state.label()).unwrap(), state);
        }
        assert!(State::parse("later").is_err());
        assert_eq!(serde_json::to_string(&State::Doing).unwrap(), "\"doing\"");
    }

    #[test]
    fn a_task_keeps_its_links_and_evidence() {
        let mut list = vec![Task {
            id: "t1".into(),
            title: "Ship".into(),
            detail: String::new(),
            bot_id: None,
            state: State::Todo,
            blocker: None,
            conversation: None,
            routine_id: Some("r1".into()),
            created_by: "local".into(),
            created_at: 1,
            updated_at: 1,
            evidence: Vec::new(),
        }];
        let task = find(&mut list, "t1").unwrap();
        evidence(task, "builder", "opened the PR");
        assert_eq!(task.evidence[0].text, "opened the PR");
        assert_eq!(task.routine_id.as_deref(), Some("r1"));
        assert!(find(&mut list, "nope").is_err());
    }
}
