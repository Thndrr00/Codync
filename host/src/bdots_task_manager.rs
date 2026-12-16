#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/task-manager/logic.ts` and `lib/task-manager.ts` (Apache 2.0): the
//! phone's task manager, the same on every app — a task's state on its row (waiting on you, working, in line, stopping,
//! or held by its computer, a plan or a budget), where it stands for the reader (waiting on you, at work, later), the
//! sections with what has waited longest first, and an agent's tasks screen with its counts, what can be stopped and the
//! ones asked in the conversation it was opened from. Plus where a row opens, what its request says (who asked and
//! where) and the badge its conversation's header shows.
//!
//! A task's own word from the server (`work`) wins over its status; an older server's task goes by its status. Times are
//! epoch milliseconds, already read from the server's timestamps. Only `botInsights` uses this.
//!
//! `bdots_app_links` builds the chat links this reuses.

use std::collections::BTreeSet;

use serde_json::{Value, json};

/// The states a task is in, from its status.
pub const TASK_STATES: &[&str] = &["working", "waiting", "queued"];

/// The states a task's row shows: a wait on a person, a turn in line, or what holds it.
pub const ROW_STATES: &[&str] =
    &["working", "ok", "answer", "queued", "stopping", "computerBusy", "computerOffline", "plan", "budget"];

/// Where a task stands for the reader.
pub const SECTIONS: &[&str] = &["you", "working", "later"];

/// A conversation: a channel's (or a DM's) main timeline, or one of its threads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub channel_id: String,
    pub thread_id: Option<String>,
}

/// Work another agent handed a task, and where it was handed off.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Delegation {
    pub agent_id: String,
    pub agent_name: Option<String>,
    pub channel_id: String,
    pub thread_id: Option<String>,
    pub message_id: Option<String>,
    pub channel_kind: Option<String>,
    pub channel_name: Option<String>,
}

/// A task, as the manager lists it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Task {
    pub run_id: String,
    pub agent_id: String,
    pub channel_id: String,
    pub thread_id: Option<String>,
    pub channel_name: Option<String>,
    pub channel_kind: Option<String>,
    pub routine_name: Option<String>,
    pub status: String,
    pub held: Option<String>,
    pub can_stop: bool,
    pub background: bool,
    pub between_agents: bool,
    pub created_at: i64,
    pub started_at: Option<i64>,
    /// The server sent what the task does now (`work`).
    pub work_known: bool,
    pub work_state: Option<String>,
    pub work_since: Option<i64>,
    pub machine_id: Option<String>,
    pub requester_name: Option<String>,
    pub requester_id: Option<String>,
    pub delegation: Option<Delegation>,
}

/// A row of an agent's tasks screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub id: String,
    pub here: bool,
}

/// One agent's tasks now: its screen and the count in its DM's header.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentView {
    pub rows: Vec<Row>,
    pub working: i64,
    pub waiting: i64,
    pub you: i64,
    pub stoppable: Vec<String>,
}

/// The tasks in their sections.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sections {
    pub you: Vec<Task>,
    pub working: Vec<Task>,
    pub later: Vec<Task>,
}

/// What an agent's DM header shows of its tasks.
#[derive(Clone, Debug, PartialEq)]
pub struct Badge {
    pub count: i64,
    pub mark: &'static str,
    pub waiting: Option<i64>,
    pub room: f64,
}

impl Default for Badge {
    fn default() -> Badge {
        Badge { count: 0, mark: "queued", waiting: None, room: 1.3 }
    }
}

/// Who made a task.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AskedBy {
    Routine,
    You,
    Agent(String),
    Person(String),
}

/// A task's "Pedido" row: who asked and where.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Request {
    pub who: Option<AskedBy>,
    pub place: Option<String>,
}

/// Working, waiting on a person (an ok, an answer), or not started yet.
pub fn task_state(status: &str) -> &'static str {
    match status {
        "running" => "working",
        "queued" => "queued",
        _ => "waiting",
    }
}

/// What the waiting is for: your ok, an answer, or no person (its computer, its plan, its budget).
pub fn waits_for<'a>(status: &str, held: Option<&'a str>) -> Option<&'a str> {
    match status {
        "waiting_approval" => Some("ok"),
        "waiting_input" => Some(held.unwrap_or("answer")),
        _ => None,
    }
}

/// A wait on a person (your ok, an answer).
pub fn waits_on_person(status: &str, held: Option<&str>) -> bool {
    matches!(waits_for(status, held), Some("ok") | Some("answer"))
}

/// What a held state is called on the row; none for a wait a person holds or an unknown code.
pub fn held_state(held: &str) -> Option<&'static str> {
    match held {
        "computer_busy" => Some("computerBusy"),
        "computer_offline" => Some("computerOffline"),
        "plan" => Some("plan"),
        "budget" => Some("budget"),
        _ => None,
    }
}

/// A task's state on its row: one asked to stop here says so until it leaves the list.
pub fn row_state(task: &Task, stopping: &[String]) -> &'static str {
    if stopping.iter().any(|run| *run == task.run_id) {
        return "stopping";
    }
    let state = task_state(&task.status);
    if state != "waiting" {
        return state;
    }
    match waits_for(&task.status, task.held.as_deref()) {
        Some("ok") => "ok",
        Some("answer") => "answer",
        Some(held) => held_state(held).unwrap_or("answer"),
        None => "answer",
    }
}

/// It waits on no person (a computer, a plan, a budget): grey, not "waiting on you".
pub fn is_held(state: &str) -> bool {
    matches!(state, "computerBusy" | "computerOffline" | "plan" | "budget")
}

/// Where a task stands for the reader: waiting on them, at work, or later.
pub fn section_of(task: &Task) -> &'static str {
    if task.work_known {
        return match task.work_state.as_deref() {
            Some("you") => "you",
            Some("working") => "working",
            _ => "later",
        };
    }
    if waits_on_person(&task.status, task.held.as_deref()) {
        "you"
    } else if task_state(&task.status) == "working" {
        "working"
    } else {
        "later"
    }
}

/// Since when a task stands as it does: its state's own time when the server sends it.
pub fn stands_since(task: &Task) -> i64 {
    task.work_since.or(task.started_at).unwrap_or(task.created_at)
}

/// Since when a task exists, for an agent's list: when it started, else when it was made.
fn task_since(task: &Task) -> i64 {
    task.started_at.unwrap_or(task.created_at)
}

/// The tasks in their sections, each section's longest standing first (what has waited or worked longest leads).
pub fn tasks_by_section(tasks: &[Task]) -> Sections {
    let mut sorted: Vec<&Task> = tasks.iter().collect();
    sorted.sort_by_key(|task| stands_since(task));
    let mut out = Sections::default();
    for task in sorted {
        match section_of(task) {
            "you" => out.you.push(task.clone()),
            "working" => out.working.push(task.clone()),
            _ => out.later.push(task.clone()),
        }
    }
    out
}

/// A task asked in this conversation: its main timeline, or this thread.
pub fn is_here(task: &Task, place: &Place) -> bool {
    task.channel_id == place.channel_id && normal(task.thread_id.as_deref()) == normal(place.thread_id.as_deref())
}

fn normal(thread: Option<&str>) -> Option<&str> {
    thread.filter(|thread| !thread.is_empty())
}

/// One agent's tasks, or none while it has none: people's first, then its routines', oldest first.
pub fn agent_tasks(tasks: &[Task], agent_id: &str, here: Option<&Place>, stopping: &[String]) -> Option<AgentView> {
    let mut mine: Vec<&Task> = tasks.iter().filter(|task| task.agent_id == agent_id).collect();
    if mine.is_empty() {
        return None;
    }
    mine.sort_by_key(|task| (u8::from(task.background), task_since(task)));
    Some(AgentView {
        rows: mine
            .iter()
            .map(|task| Row { id: task.run_id.clone(), here: here.is_some_and(|place| is_here(task, place)) })
            .collect(),
        working: mine.iter().filter(|task| task_state(&task.status) == "working").count() as i64,
        waiting: mine.iter().filter(|task| waits_on_person(&task.status, task.held.as_deref())).count() as i64,
        you: mine.iter().filter(|task| section_of(task) == "you").count() as i64,
        stoppable: mine
            .iter()
            .filter(|task| task.can_stop && !stopping.iter().any(|run| *run == task.run_id))
            .map(|task| task.run_id.clone())
            .collect(),
    })
}

/// An agent's tasks screen, opened from a conversation (its tasks there are tagged "here").
pub fn agent_tasks_href(agent_id: &str, from: Option<&Place>) -> String {
    match from {
        None => format!("/agent-tasks/{agent_id}"),
        Some(place) => match normal(place.thread_id.as_deref()) {
            Some(thread) => format!("/agent-tasks/{agent_id}?channel={}&thread={thread}", place.channel_id),
            None => format!("/agent-tasks/{agent_id}?channel={}", place.channel_id),
        },
    }
}

/// Where a task's request row opens: work another agent handed it, where it was handed off, at the reply that handed
/// it; else its own conversation. None: a routine's room or a conversation only agents are in, which nobody opens.
pub fn task_href(task: &Task) -> Option<String> {
    if let Some(delegation) = &task.delegation {
        return Some(crate::bdots_app_links::chat_href(
            &delegation.channel_id,
            delegation.thread_id.as_deref(),
            delegation.message_id.as_deref(),
        ));
    }
    if task.background || task.between_agents {
        return None;
    }
    Some(crate::bdots_app_links::chat_href(&task.channel_id, task.thread_id.as_deref(), None))
}

/// What an agent's DM header shows: how many tasks, the mark, how many wait on you when some also work, and the room it
/// takes in the bar's buttons.
pub fn tasks_badge(view: &AgentView) -> Badge {
    let both = view.working > 0 && view.waiting > 0;
    Badge {
        count: view.rows.len() as i64,
        mark: if view.working > 0 {
            "working"
        } else if view.waiting > 0 {
            "ok"
        } else {
            "queued"
        },
        waiting: both.then_some(view.waiting),
        room: if both { 1.9 } else { 1.3 },
    }
}

/// The computers whose line holds some of these tasks: "Later" says once that each is busy.
pub fn busy_computers(tasks: &[Task], computers: &[String]) -> Vec<String> {
    let held: BTreeSet<&str> = tasks
        .iter()
        .filter(|task| task.held.as_deref() == Some("computer_busy"))
        .filter_map(|task| task.machine_id.as_deref())
        .collect();
    computers.iter().filter(|computer| held.contains(computer.as_str())).cloned().collect()
}

/// Who asked, when it wasn't the reader.
pub fn asked_by(task: &Task, me_id: Option<&str>) -> Option<AskedBy> {
    if task.background {
        return Some(AskedBy::Routine);
    }
    if let Some(name) = task.delegation.as_ref().and_then(|delegation| delegation.agent_name.as_ref()) {
        return Some(AskedBy::Agent(name.clone()));
    }
    match &task.requester_name {
        Some(name) if task.requester_id.as_deref() != me_id => Some(AskedBy::Person(name.clone())),
        _ => None,
    }
}

/// Where a task happens, plainly: a routine's name, a channel's, a DM, or where work was handed off.
fn where_of(task: &Task) -> String {
    if task.background {
        return match &task.routine_name {
            Some(name) => format!("routine:{name}"),
            None => "background".to_owned(),
        };
    }
    if let Some(delegation) = &task.delegation {
        if task.between_agents {
            return match delegation
                .channel_name
                .as_ref()
                .filter(|_| delegation.channel_kind.as_deref() == Some("channel"))
            {
                Some(name) => format!("#{name}"),
                None => "dm".to_owned(),
            };
        }
    }
    if task.between_agents {
        return "dm".to_owned();
    }
    if task.channel_kind.as_deref() == Some("dm") {
        return "dm".to_owned();
    }
    format!("#{}", task.channel_name.clone().unwrap_or_default())
}

/// A task's "Pedido" row: who asked (you, a person, an agent) and where; work nobody asked by name is said by its place
/// alone.
pub fn request_words(task: &Task, me_id: Option<&str>) -> Request {
    let place = where_of(task);
    let who = if task.background {
        None
    } else if let Some(name) = task.delegation.as_ref().and_then(|delegation| delegation.agent_name.as_ref()) {
        Some(AskedBy::Agent(name.clone()))
    } else {
        match &task.requester_name {
            Some(_) if task.requester_id.as_deref() == me_id => Some(AskedBy::You),
            Some(name) => Some(AskedBy::Person(name.clone())),
            None => None,
        }
    };
    match who {
        Some(who) => Request { who: Some(who), place: Some(place) },
        None => Request { who: None, place: Some(place) },
    }
}

/// Who asked, plainly: "routine", "you", or the name.
fn asked_text(asked: &AskedBy) -> String {
    match asked {
        AskedBy::Routine => "routine".to_owned(),
        AskedBy::You => "you".to_owned(),
        AskedBy::Agent(name) | AskedBy::Person(name) => name.clone(),
    }
}

/// A request for the card.
fn request_json(request: &Request) -> Value {
    json!({
        "who": request.who.as_ref().map(asked_text),
        "place": request.place,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let mut me = sample("t1", "a1", "running", 100);
    me.started_at = Some(200);
    me.can_stop = true;
    me.channel_name = Some("vendas".to_owned());
    me.channel_kind = Some("channel".to_owned());
    let mut answer = sample("t2", "a1", "waiting_input", 300);
    answer.channel_name = Some("vendas".to_owned());
    answer.channel_kind = Some("channel".to_owned());
    let mut busy = sample("t3", "a1", "waiting_input", 400);
    busy.held = Some("computer_busy".to_owned());
    busy.machine_id = Some("m1".to_owned());
    busy.channel_name = Some("vendas".to_owned());
    busy.channel_kind = Some("channel".to_owned());
    let mut queued = sample("t4", "a1", "queued", 500);
    queued.can_stop = true;
    queued.channel_name = Some("vendas".to_owned());
    queued.channel_kind = Some("channel".to_owned());
    let mut ok = sample("t5", "a2", "waiting_approval", 600);
    ok.channel_kind = Some("dm".to_owned());
    let mut routine = sample("t6", "a1", "queued", 50);
    routine.background = true;
    routine.routine_name = Some("Morning".to_owned());
    routine.channel_name = Some("vendas".to_owned());
    routine.channel_kind = Some("channel".to_owned());
    let mut asked = sample("t7", "a1", "waiting_input", 700);
    asked.work_known = true;
    asked.work_state = Some("you".to_owned());
    asked.requester_name = Some("Bruno".to_owned());
    asked.requester_id = Some("u2".to_owned());
    asked.channel_name = Some("vendas".to_owned());
    asked.channel_kind = Some("channel".to_owned());
    let mut handoff = sample("t8", "a1", "running", 10);
    handoff.work_known = true;
    handoff.work_state = Some("working".to_owned());
    handoff.work_since = Some(5);
    handoff.between_agents = true;
    handoff.delegation = Some(Delegation {
        agent_id: "a0".to_owned(),
        agent_name: Some("Ada".to_owned()),
        channel_id: "c9".to_owned(),
        thread_id: None,
        message_id: Some("42".to_owned()),
        channel_kind: Some("channel".to_owned()),
        channel_name: Some("sales".to_owned()),
    });
    let tasks = vec![me, answer, busy, queued, ok, routine, asked, handoff];
    let stopping = vec!["t4".to_owned()];
    let sections = tasks_by_section(&tasks);
    let place = Place { channel_id: "c1".to_owned(), thread_id: None };
    let agent = agent_tasks(&tasks, "a1", Some(&place), &stopping).unwrap_or_default();
    let badge = tasks_badge(&agent);
    let busy_computers = busy_computers(&tasks, &["m1".to_owned(), "m2".to_owned()]);
    json!({
        "headline": format!("{} agents · {} waiting", agent.rows.len(), agent.waiting),
        "tone": "accent",
        "icon": "list.bullet.rectangle",
        "states": TASK_STATES,
        "rowStates": ROW_STATES,
        "sections": SECTIONS,
        "rows": tasks.iter().map(|task| json!({
            "id": task.run_id,
            "state": row_state(task, &stopping),
            "section": section_of(task),
            "held": is_held(row_state(task, &stopping)),
        })).collect::<Vec<_>>(),
        "grouped": {
            "you": sections.you.iter().map(|task| task.run_id.clone()).collect::<Vec<_>>(),
            "working": sections.working.iter().map(|task| task.run_id.clone()).collect::<Vec<_>>(),
            "later": sections.later.iter().map(|task| task.run_id.clone()).collect::<Vec<_>>(),
        },
        "agent": {
            "rows": agent.rows.iter().map(|row| json!({ "id": row.id, "here": row.here })).collect::<Vec<_>>(),
            "working": agent.working,
            "waiting": agent.waiting,
            "you": agent.you,
            "stoppable": agent.stoppable,
        },
        "badge": { "count": badge.count, "mark": badge.mark, "waiting": badge.waiting, "room": badge.room },
        "busy": busy_computers,
        "hrefs": {
            "chat": task_href(&tasks[0]),
            "handoff": task_href(&tasks[7]),
            "background": task_href(&tasks[5]),
            "agentTasks": agent_tasks_href("a1", Some(&place)),
            "plain": agent_tasks_href("a1", None),
        },
        "words": {
            "routine": request_json(&request_words(&tasks[5], Some("u1"))),
            "person": request_json(&request_words(&tasks[6], Some("u1"))),
            "agent": request_json(&request_words(&tasks[7], Some("u1"))),
            "asked": asked_by(&tasks[5], Some("u1")).as_ref().map(asked_text),
            "mine": asked_by(&tasks[6], Some("u2")).as_ref().map(asked_text),
        },
        "line": format!("{} · {}", agent.working, badge.count),
        "summary": [
            { "key": "working", "value": agent.working.to_string() },
            { "key": "waiting", "value": agent.waiting.to_string() },
            { "key": "busy", "value": busy_computers.len().to_string() },
        ],
    })
}

/// A task for the card's sample.
fn sample(run_id: &str, agent_id: &str, status: &str, created_at: i64) -> Task {
    Task {
        run_id: run_id.to_owned(),
        agent_id: agent_id.to_owned(),
        channel_id: "c1".to_owned(),
        status: status.to_owned(),
        created_at,
        ..Task::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(run_id: &str, agent_id: &str, status: &str, created_at: i64) -> Task {
        Task {
            run_id: run_id.to_owned(),
            agent_id: agent_id.to_owned(),
            channel_id: "c1".to_owned(),
            status: status.to_owned(),
            created_at,
            ..Task::default()
        }
    }

    #[test]
    fn the_rows() {
        // state from the status
        assert_eq!(task_state("running"), "working");
        assert_eq!(task_state("queued"), "queued");
        assert_eq!(task_state("waiting_approval"), "waiting");
        // what a wait is for
        assert_eq!(waits_for("waiting_approval", None), Some("ok"));
        assert_eq!(waits_for("waiting_input", None), Some("answer"));
        assert_eq!(waits_for("waiting_input", Some("computer_offline")), Some("computer_offline"));
        assert_eq!(waits_for("running", None), None);
        assert!(waits_on_person("waiting_approval", None));
        assert!(waits_on_person("waiting_input", None));
        assert!(!waits_on_person("waiting_input", Some("computer_busy")));
        // a held state's row name
        assert_eq!(held_state("computer_busy"), Some("computerBusy"));
        assert_eq!(held_state("computer_offline"), Some("computerOffline"));
        assert_eq!(held_state("plan"), Some("plan"));
        assert_eq!(held_state("budget"), Some("budget"));
        assert_eq!(held_state("nope"), None);
        // the row
        let mut busy = task("t", "a1", "waiting_input", 1);
        busy.held = Some("computer_busy".to_owned());
        assert_eq!(row_state(&busy, &[]), "computerBusy");
        assert_eq!(row_state(&busy, &["t".to_owned()]), "stopping");
        let answer = task("a", "a1", "waiting_input", 1);
        assert_eq!(row_state(&answer, &[]), "answer");
        let ok = task("o", "a1", "waiting_approval", 1);
        assert_eq!(row_state(&ok, &[]), "ok");
        let running = task("r", "a1", "running", 1);
        assert_eq!(row_state(&running, &[]), "working");
        let queued = task("q", "a1", "queued", 1);
        assert_eq!(row_state(&queued, &[]), "queued");
        // held rows
        assert!(is_held("computerBusy"));
        assert!(is_held("computerOffline"));
        assert!(is_held("plan"));
        assert!(is_held("budget"));
        assert!(!is_held("ok"));
        assert!(!is_held("answer"));
        assert!(!is_held("working"));
    }

    #[test]
    fn the_sections() {
        // its own word from the server wins
        let mut you = task("t1", "a1", "waiting_input", 10);
        you.work_known = true;
        you.work_state = Some("you".to_owned());
        assert_eq!(section_of(&you), "you");
        let mut held = task("t2", "a1", "waiting_input", 10);
        held.held = Some("computer_busy".to_owned());
        held.work_known = true;
        held.work_state = Some("later".to_owned());
        assert_eq!(section_of(&held), "later");
        let mut working = task("t3", "a1", "running", 10);
        working.work_known = true;
        working.work_state = Some("working".to_owned());
        assert_eq!(section_of(&working), "working");
        // an older server's task goes by its status
        assert_eq!(section_of(&task("t4", "a1", "waiting_approval", 1)), "you");
        assert_eq!(section_of(&task("t5", "a1", "running", 1)), "working");
        // since when it stands
        let mut timed = task("t6", "a1", "running", 100);
        timed.started_at = Some(200);
        timed.work_since = Some(50);
        assert_eq!(stands_since(&timed), 50);
        timed.work_since = None;
        assert_eq!(stands_since(&timed), 200);
        timed.started_at = None;
        assert_eq!(stands_since(&timed), 100);
        // the sections, each longest standing first
        let tasks = vec![
            task("working-late", "a1", "running", 300),
            task("you-old", "a1", "waiting_approval", 100),
            task("later", "a1", "queued", 50),
            task("you-new", "a1", "waiting_input", 200),
        ];
        let grouped = tasks_by_section(&tasks);
        assert_eq!(grouped.you.iter().map(|task| task.run_id.as_str()).collect::<Vec<_>>(), ["you-old", "you-new"]);
        assert_eq!(grouped.working.iter().map(|task| task.run_id.as_str()).collect::<Vec<_>>(), ["working-late"]);
        assert_eq!(grouped.later.iter().map(|task| task.run_id.as_str()).collect::<Vec<_>>(), ["later"]);
    }

    #[test]
    fn the_agent() {
        let place = Place { channel_id: "c1".to_owned(), thread_id: None };
        let mut here = task("here", "a1", "running", 300);
        here.started_at = Some(100);
        here.can_stop = true;
        let mut thread = task("thread", "a1", "running", 200);
        thread.thread_id = Some("th1".to_owned());
        let mut routine = task("routine", "a1", "queued", 10);
        routine.background = true;
        let mut other = task("other", "a2", "running", 10);
        other.channel_id = "c2".to_owned();
        let tasks = vec![here.clone(), thread.clone(), routine.clone(), other];
        // asked in this conversation
        assert!(is_here(&here, &place));
        assert!(is_here(&thread, &place));
        let in_thread = Place { channel_id: "c1".to_owned(), thread_id: Some("th1".to_owned()) };
        assert!(is_here(&thread, &in_thread));
        assert!(!is_here(&here, &in_thread));
        assert!(!is_here(&other, &place));
        // this agent's: people's first, then its routines, oldest first
        let view = agent_tasks(&tasks, "a1", Some(&place), &["thread".to_owned()]).unwrap_or_default();
        assert_eq!(view.rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["here", "thread", "routine"]);
        assert!(view.rows[0].here);
        assert_eq!(view.working, 2);
        assert_eq!(view.stoppable, ["here"]);
        assert!(agent_tasks(&tasks, "a9", Some(&place), &[]).is_none());
        // the hrefs
        assert_eq!(agent_tasks_href("a1", None), "/agent-tasks/a1");
        assert_eq!(agent_tasks_href("a1", Some(&place)), "/agent-tasks/a1?channel=c1");
        assert_eq!(agent_tasks_href("a1", Some(&in_thread)), "/agent-tasks/a1?channel=c1&thread=th1");
        assert_eq!(task_href(&here).as_deref(), Some("/chat/c1"));
        assert_eq!(task_href(&routine), None);
        // work handed off opens where it was handed off
        let mut handed = task("handed", "a1", "running", 1);
        handed.between_agents = true;
        handed.delegation = Some(Delegation {
            agent_id: "a0".to_owned(),
            agent_name: Some("Ada".to_owned()),
            channel_id: "c9".to_owned(),
            thread_id: Some("th9".to_owned()),
            message_id: Some("42".to_owned()),
            channel_kind: Some("channel".to_owned()),
            channel_name: Some("sales".to_owned()),
        });
        assert_eq!(task_href(&handed).as_deref(), Some("/chat/c9?thread=th9&m=42"));
        // the badge
        let mut both =
            AgentView { rows: vec![Row::default(), Row::default()], working: 1, waiting: 1, ..AgentView::default() };
        let badge = tasks_badge(&both);
        assert_eq!(badge.count, 2);
        assert_eq!(badge.mark, "working");
        assert_eq!(badge.waiting, Some(1));
        assert_eq!(badge.room, 1.9);
        both.waiting = 0;
        let alone = tasks_badge(&both);
        assert_eq!(alone.mark, "working");
        assert_eq!(alone.waiting, None);
        assert_eq!(alone.room, 1.3);
        let none = tasks_badge(&AgentView::default());
        assert_eq!(none.mark, "queued");
        // busy computers
        let mut busy_one = task("b1", "a1", "waiting_input", 1);
        busy_one.held = Some("computer_busy".to_owned());
        busy_one.machine_id = Some("m1".to_owned());
        let mut busy_two = task("b2", "a1", "waiting_input", 1);
        busy_two.held = Some("computer_offline".to_owned());
        busy_two.machine_id = Some("m2".to_owned());
        let computers = vec!["m1".to_owned(), "m2".to_owned(), "m3".to_owned()];
        assert_eq!(busy_computers(&[busy_one, busy_two], &computers), ["m1"]);
    }

    #[test]
    fn the_words() {
        let mut routine = task("r", "a1", "queued", 1);
        routine.background = true;
        routine.routine_name = Some("Morning".to_owned());
        let mut asked = task("p", "a1", "waiting_input", 1);
        asked.requester_name = Some("Bruno".to_owned());
        asked.requester_id = Some("u2".to_owned());
        asked.channel_name = Some("vendas".to_owned());
        asked.channel_kind = Some("channel".to_owned());
        let mut handed = task("h", "a1", "running", 1);
        handed.between_agents = true;
        handed.delegation = Some(Delegation {
            agent_id: "a0".to_owned(),
            agent_name: Some("Ada".to_owned()),
            channel_id: "c9".to_owned(),
            channel_kind: Some("channel".to_owned()),
            channel_name: Some("sales".to_owned()),
            ..Delegation::default()
        });
        // who asked
        assert_eq!(asked_by(&routine, Some("u1")), Some(AskedBy::Routine));
        assert_eq!(asked_by(&asked, Some("u1")), Some(AskedBy::Person("Bruno".to_owned())));
        assert_eq!(asked_by(&asked, Some("u2")), None);
        assert_eq!(asked_by(&handed, Some("u1")), Some(AskedBy::Agent("Ada".to_owned())));
        // the request's row: who and where
        let mine = request_words(&asked, Some("u2"));
        assert_eq!(mine.who, Some(AskedBy::You));
        assert_eq!(mine.place.as_deref(), Some("#vendas"));
        let theirs = request_words(&asked, Some("u1"));
        assert_eq!(theirs.who, Some(AskedBy::Person("Bruno".to_owned())));
        let agent = request_words(&handed, Some("u1"));
        assert_eq!(agent.who, Some(AskedBy::Agent("Ada".to_owned())));
        assert_eq!(agent.place.as_deref(), Some("#sales"));
        // work nobody asked by name is said by its place alone
        let routine_words = request_words(&routine, Some("u1"));
        assert_eq!(routine_words.who, None);
        assert_eq!(routine_words.place.as_deref(), Some("routine:Morning"));
        let mut dm = task("d", "a1", "queued", 1);
        dm.channel_kind = Some("dm".to_owned());
        assert_eq!(request_words(&dm, None).place.as_deref(), Some("dm"));
        // asking in a handoff's DM
        handed.delegation = Some(Delegation {
            agent_id: "a0".to_owned(),
            channel_kind: Some("dm".to_owned()),
            ..Delegation::default()
        });
        assert_eq!(request_words(&handed, None).place.as_deref(), Some("dm"));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["rows"].as_array().unwrap().len(), 8);
        assert_eq!(state["rows"][0]["state"], "working");
        assert_eq!(state["rows"][2]["state"], "computerBusy");
        assert_eq!(state["rows"][3]["state"], "stopping");
        assert_eq!(state["rows"][5]["state"], "queued");
        assert_eq!(state["rows"][2]["held"], true);
        assert_eq!(state["grouped"]["working"], json!(["t8", "t1"]));
        assert_eq!(state["grouped"]["you"], json!(["t2", "t7"]));
        assert_eq!(state["grouped"]["later"], json!(["t6", "t3", "t4"]));
        assert_eq!(state["agent"]["rows"].as_array().unwrap().len(), 7);
        assert_eq!(state["agent"]["waiting"], 2);
        assert_eq!(state["agent"]["stoppable"], json!(["t1"]));
        assert_eq!(state["badge"]["mark"], "working");
        assert_eq!(state["badge"]["waiting"], 2);
        assert_eq!(state["badge"]["room"], 1.9);
        assert_eq!(state["busy"], json!(["m1"]));
        assert_eq!(state["hrefs"]["chat"], "/chat/c1");
        assert_eq!(state["hrefs"]["handoff"], "/chat/c9?m=42");
        assert_eq!(state["hrefs"]["background"], null);
        assert_eq!(state["hrefs"]["agentTasks"], "/agent-tasks/a1?channel=c1");
        assert_eq!(state["words"]["person"]["who"], "Bruno");
        assert_eq!(state["words"]["routine"]["place"], "routine:Morning");
        assert_eq!(state["words"]["asked"], "routine");
        assert_eq!(state["words"]["mine"], null);
        assert_eq!(state["summary"][2]["key"], "busy");
    }
}
