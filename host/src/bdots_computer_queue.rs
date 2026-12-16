#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/computer-queue.ts` (Apache 2.0): a shared computer's line.
//!
//! Whole minutes until an estimate (never "0 min"); a number in the language's ordinal form; the queue as its dialog
//! draws it (working and waiting rows, the viewer's own turns flagged, whether the line is full, when the last in line
//! should start); what fills the computer now; the button and status keys; when the whole line should have started; what a
//! turn is for (the viewer, a person, an agent, a routine, long work) and where it answers (a channel, a thread, a DM, a
//! talk between agents, a private conversation); what a working row says (left, overdue), a waiting row (starts in, after
//! someone) and the turn's one line (in line, after the one ahead); an agent's place in line for a message; the waits a
//! conversation shows from its receipts; how long a computer has been away; and the fan-out strip: each called agent's
//! state and place, whether a message shows the strip, and its chip (an ordinal).
//!
//! Words reuse `bdots_routine_view::Words` (key, values and a fallback) and `bdots_localfmt::ordinal_form`. Times are epoch
//! milliseconds, already parsed. Only `botInsights` uses this.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::bdots_routine_view::Words;

/// What a turn is for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Purpose {
    /// `agent`, `person`, `routine` or `work`.
    pub kind: String,
    pub user_id: Option<String>,
    pub agent_id: Option<String>,
}

/// A turn working now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Working {
    pub agent_id: String,
    pub run_id: String,
    pub purpose: Purpose,
    pub estimated_end_at: Option<i64>,
    pub overdue: bool,
}

/// A turn waiting in line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Waiting {
    pub agent_id: String,
    pub run_id: String,
    pub purpose: Purpose,
    /// 1 is next.
    pub position: i64,
    pub estimated_start_at: Option<i64>,
    /// The agents whose turns are just ahead.
    pub after: Vec<String>,
    pub channel_id: String,
}

/// A computer's line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Queue {
    pub working: Vec<Working>,
    pub waiting: Vec<Waiting>,
    pub moving: bool,
}

/// Where a turn answers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Place {
    Channel {
        name: String,
        thread: bool,
    },
    Dm {
        mine: bool,
        with_name: Option<String>,
    },
    Agents,
    #[default]
    Hidden,
}

/// Where a called agent stands in a fan-out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FanState {
    Answered,
    Working,
    #[default]
    InLine,
    Failed,
}

impl FanState {
    /// The word the state is drawn and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            FanState::Answered => "answered",
            FanState::Working => "working",
            FanState::InLine => "inLine",
            FanState::Failed => "failed",
        }
    }
}

/// One agent a message called, and where it stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FanAgent {
    pub agent_id: String,
    pub state: FanState,
    pub position: Option<i64>,
}

/// The agents a message called, by state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FanOut {
    pub called: i64,
    pub answered: i64,
    pub working: i64,
    pub in_line: i64,
    pub failed: i64,
    pub agents: Vec<FanAgent>,
}

/// A message's receipts, as the queue and the fan-out read them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Receipt {
    /// Each called agent's phase (`handled`, `queued`, `working`, `failed`, `passed`, `canceled`, `no_ai`).
    pub agents: Vec<(String, String)>,
    /// Each agent's run.
    pub run_of: Vec<(String, String)>,
    pub mentioned: Vec<String>,
    pub blocked: Vec<String>,
    pub referenced: Vec<String>,
}

fn words(key: &str) -> Words {
    Words { key: key.to_owned(), values: BTreeMap::new(), fallback: None }
}

fn words_with(key: &str, values: BTreeMap<String, String>) -> Words {
    Words { key: key.to_owned(), values, fallback: None }
}

fn named(key: &str, name: &str) -> Words {
    let mut values = BTreeMap::new();
    values.insert("name".to_owned(), name.to_owned());
    words_with(key, values)
}

fn counted(key: &str, n: i64) -> Words {
    let mut values = BTreeMap::new();
    values.insert("n".to_owned(), n.to_string());
    words_with(key, values)
}

fn words_json(words: &Words) -> Value {
    json!({ "key": words.key, "values": words.values, "fallback": words.fallback })
}

/// Whole minutes until `at`, at least 1: an estimate never reads "0 min".
pub fn eta_minutes(at: i64, now: i64) -> i64 {
    (((at - now) as f64) / 60_000.0).round().max(1.0) as i64
}

/// A number in the language's own ordinal form, as its key.
pub fn nth_key(locale: &str, n: u64) -> &'static str {
    match crate::bdots_localfmt::ordinal_form(locale, n) {
        "one" => "queue.nth.one",
        "two" => "queue.nth.two",
        "few" => "queue.nth.few",
        _ => "queue.nth.other",
    }
}

/// The queue as its dialog draws it: working and waiting rows with the viewer's own flagged, whether the line is full,
/// and when the last in line should start (only once every estimate is known).
#[allow(clippy::type_complexity)]
pub fn queue_view(queue: &Queue, viewer_id: &str) -> (Vec<(Working, bool)>, Vec<(Waiting, bool)>, bool, Option<i64>) {
    let mine = |purpose: &Purpose| purpose.kind == "person" && purpose.user_id.as_deref() == Some(viewer_id);
    let working: Vec<(Working, bool)> = queue.working.iter().map(|row| (row.clone(), mine(&row.purpose))).collect();
    let waiting: Vec<(Waiting, bool)> = queue.waiting.iter().map(|row| (row.clone(), mine(&row.purpose))).collect();
    let full = !waiting.is_empty();
    let all_started_at = if waiting.iter().all(|(row, _)| row.estimated_start_at.is_some()) {
        waiting.last().and_then(|(row, _)| row.estimated_start_at)
    } else {
        None
    };
    (working, waiting, full, all_started_at)
}

/// What fills the computer now, by kind (agents, people, routines, long work), in that order.
pub fn queue_fill_kinds(working: &[Working]) -> Vec<(&'static str, i64)> {
    ["agent", "person", "routine", "work"]
        .iter()
        .filter_map(|kind| {
            let count = working.iter().filter(|row| row.purpose.kind == *kind).count() as i64;
            (count > 0).then_some((*kind, count))
        })
        .collect()
}

/// "Computer · 9 waiting", or "Computer" while nothing waits.
pub fn queue_button_key(waiting: usize) -> &'static str {
    if waiting > 0 { "queue.button" } else { "queue.buttonIdle" }
}

/// "In line · starts soon", or "Nobody in line".
pub fn queue_status_key(full: bool) -> &'static str {
    if full { "queue.waiting" } else { "queue.free" }
}

/// "all started in ~6 min", or none with no basis or one in line (its row says it).
pub fn queue_all_started_minutes(all_started_at: Option<i64>, waiting: usize, now: i64) -> Option<i64> {
    if waiting > 1 { all_started_at.map(|at| eta_minutes(at, now)) } else { None }
}

/// What a turn is for: the viewer, a person by name, an agent by name, a routine or long work.
pub fn purpose_words(purpose: &Purpose, viewer_id: &str, people: &[(&str, &str)], agents: &[(&str, &str)]) -> Words {
    match purpose.kind.as_str() {
        "person" => {
            if purpose.user_id.as_deref() == Some(viewer_id) {
                return words("queue.purpose.you");
            }
            let name = purpose
                .user_id
                .as_deref()
                .and_then(|id| people.iter().find(|(known, _)| *known == id).map(|(_, name)| *name));
            match name {
                Some(name) => named("queue.purpose.person", name),
                None => words("queue.purpose.someone"),
            }
        }
        "agent" => {
            let name = purpose
                .agent_id
                .as_deref()
                .and_then(|id| agents.iter().find(|(known, _)| *known == id).map(|(_, name)| *name));
            match name {
                Some(name) => named("queue.purpose.agent", name),
                None => words("queue.purpose.someAgent"),
            }
        }
        "routine" => words("queue.purpose.routine"),
        _ => words("queue.purpose.work"),
    }
}

/// Where a turn answers, as the app knows the conversation: a channel by name, a DM, a talk between agents, or one the
/// viewer can't open.
pub fn where_words(place: &Place) -> Value {
    match place {
        Place::Agents => json!({ "key": "queue.where.agents", "name": null, "text": null }),
        Place::Channel { name, thread: true } => json!({ "key": "queue.where.thread", "name": name, "text": null }),
        Place::Channel { name, thread: false } => json!({ "key": "", "name": name, "text": format!("#{name}") }),
        Place::Dm { mine: true, .. } => json!({ "key": "queue.where.yourDm", "name": null, "text": null }),
        Place::Dm { with_name: Some(name), .. } => json!({ "key": "queue.where.dm", "name": name, "text": null }),
        Place::Dm { .. } | Place::Hidden => json!({ "key": "queue.where.private", "name": null, "text": null }),
    }
}

/// A working row's time: how long is left, "past its usual time", or none with no basis.
pub fn queue_left_words(working: &Working, now: i64) -> Option<Words> {
    if working.overdue || working.estimated_end_at.is_some_and(|at| at <= now) {
        return Some(words("queue.overdue"));
    }
    working.estimated_end_at.map(|at| counted("queue.left", eta_minutes(at, now)))
}

/// A waiting row's time: how long until it starts, after whose turn, or none.
pub fn queue_start_words(waiting: &Waiting, agent_names: &[(&str, &str)], now: i64) -> Option<Words> {
    if let Some(at) = waiting.estimated_start_at {
        return Some(counted("queue.startsIn", eta_minutes(at, now)));
    }
    if waiting.position == 1 {
        if let Some(after) = waiting
            .after
            .first()
            .and_then(|id| agent_names.iter().find(|(known, _)| *known == id).map(|(_, name)| *name))
        {
            return Some(named("queue.startsAfter", after));
        }
    }
    None
}

/// A waiting turn's one line: behind the turn just ahead of it, else in line, starts soon.
pub fn queue_wait_words(queue: &Queue, waiting: Option<&Waiting>, agent_names: &[(&str, &str)]) -> Words {
    let ahead = waiting
        .filter(|row| row.position > 1)
        .and_then(|row| queue.waiting.get((row.position - 2).max(0) as usize))
        .map(|row| row.agent_id.as_str());
    let name = ahead
        .filter(|ahead| waiting.is_some_and(|row| row.agent_id != *ahead))
        .and_then(|id| agent_names.iter().find(|(known, _)| *known == id).map(|(_, name)| *name));
    match name {
        Some(name) => named("queue.waitingAfter", name),
        None => words("queue.waiting"),
    }
}

/// An agent's place in line for a message: its run as the receipt follows it, else its one waiting turn in this
/// conversation.
pub fn waiting_for(
    queue: Option<&Queue>,
    receipt: Option<&Receipt>,
    agent_id: &str,
    channel_id: &str,
) -> Option<Waiting> {
    let run_id = receipt
        .and_then(|receipt| receipt.run_of.iter().find(|(agent, _)| agent == agent_id).map(|(_, run)| run.clone()));
    let waiting = queue.map(|queue| queue.waiting.as_slice()).unwrap_or_default();
    if let Some(run_id) = run_id {
        if let Some(row) = waiting.iter().find(|row| row.run_id == run_id) {
            return Some(row.clone());
        }
    }
    waiting.iter().find(|row| row.agent_id == agent_id && row.channel_id == channel_id).cloned()
}

/// The waits for a computer a conversation shows, one per run however many messages went into it.
pub fn conversation_waits(receipts: &[(bool, Receipt)], has_row: &[String]) -> Vec<(String, Option<String>)> {
    let mut waits: Vec<(String, Option<String>)> = Vec::new();
    for (author_is_agent, receipt) in receipts {
        let queued: Vec<&String> =
            receipt.agents.iter().filter(|(_, phase)| phase == "queued").map(|(agent, _)| agent).collect();
        let fan = fan_out_of(receipt, None);
        if queued.is_empty() || fan_shows(*author_is_agent, fan.as_ref(), Some(receipt)) {
            continue;
        }
        for agent_id in queued {
            let run_id = receipt.run_of.iter().find(|(agent, _)| agent == agent_id).map(|(_, run)| run.clone());
            let key = run_id.clone().unwrap_or_else(|| agent_id.clone());
            let has = run_id.as_ref().is_some_and(|run| has_row.contains(run));
            if !has && !waits.iter().any(|(known, _)| *known == key) {
                waits.push((key, run_id));
            }
        }
    }
    waits
}

/// How long a computer has been away.
pub fn away_ms(since: i64, now: i64) -> i64 {
    (now - since).max(0)
}

/// Where a called agent stands, from its phase.
pub fn fan_state_of(phase: &str) -> Option<FanState> {
    match phase {
        "handled" => Some(FanState::Answered),
        "passed" | "canceled" | "failed" | "no_ai" => Some(FanState::Failed),
        "claimed" | "waiting" | "asking" | "outage" => Some(FanState::Working),
        _ => None,
    }
}

fn fan_order(state: FanState) -> usize {
    match state {
        FanState::Answered => 0,
        FanState::Working => 1,
        FanState::InLine => 2,
        FanState::Failed => 3,
    }
}

/// Each agent a message called and where it stands; none under two agents (the strip is for a fan-out).
pub fn fan_out_of(receipt: &Receipt, queue: Option<&Queue>) -> Option<FanOut> {
    let skip = |id: &String| receipt.blocked.contains(id) || receipt.referenced.contains(id);
    let mut ids: Vec<String> = Vec::new();
    for id in receipt.mentioned.iter().chain(receipt.agents.iter().map(|(agent, _)| agent)) {
        if !skip(id) && !ids.contains(id) {
            ids.push(id.clone());
        }
    }
    if ids.len() < 2 {
        return None;
    }
    let mut agents: Vec<FanAgent> = ids
        .into_iter()
        .map(|agent_id| {
            let run_id = receipt.run_of.iter().find(|(agent, _)| *agent == agent_id).map(|(_, run)| run.clone());
            let phase = receipt.agents.iter().find(|(agent, _)| *agent == agent_id).map(|(_, phase)| phase.clone());
            let mut state = phase.as_deref().and_then(fan_state_of).unwrap_or(FanState::InLine);
            let working = run_id
                .as_deref()
                .and_then(|run| queue.and_then(|queue| queue.working.iter().find(|row| row.run_id == run)));
            let waiting = run_id
                .as_deref()
                .and_then(|run| queue.and_then(|queue| queue.waiting.iter().find(|row| row.run_id == run)));
            if !matches!(state, FanState::Answered | FanState::Failed) {
                if working.is_some() {
                    state = FanState::Working;
                } else if waiting.is_some() {
                    state = FanState::InLine;
                }
            }
            let position = if state == FanState::InLine { waiting.map(|row| row.position) } else { None };
            FanAgent { agent_id, state, position }
        })
        .collect();
    agents.sort_by_key(|agent| (fan_order(agent.state), agent.position.unwrap_or(i64::MAX)));
    let count = |state: FanState| agents.iter().filter(|agent| agent.state == state).count() as i64;
    Some(FanOut {
        called: agents.len() as i64,
        answered: count(FanState::Answered),
        working: count(FanState::Working),
        in_line: count(FanState::InLine),
        failed: count(FanState::Failed),
        agents,
    })
}

/// Whether a message shows the fan-out strip: an agent's message whose called agents started two turns or more, while
/// one still works or waits.
pub fn fan_shows(author_is_agent: bool, fan: Option<&FanOut>, receipt: Option<&Receipt>) -> bool {
    let Some(fan) = fan else { return false };
    if !author_is_agent || fan.working + fan.in_line == 0 {
        return false;
    }
    fan.agents
        .iter()
        .filter(|agent| receipt.is_some_and(|receipt| receipt.run_of.iter().any(|(id, _)| *id == agent.agent_id)))
        .count()
        >= 2
}

/// One agent's chip: its ordinal place in line, or its state's words.
pub fn fan_chip_words(agent: &FanAgent, locale: &str) -> Words {
    if agent.state == FanState::InLine {
        if let Some(position) = agent.position {
            return counted(nth_key(locale, position.max(0) as u64), position);
        }
    }
    words(&format!("queue.fan.chip.{}", agent.state.as_str()))
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_700_000_000_000;
    let purpose_agent = Purpose { kind: "agent".to_owned(), agent_id: Some("a1".to_owned()), ..Purpose::default() };
    let purpose_me = Purpose { kind: "person".to_owned(), user_id: Some("u1".to_owned()), ..Purpose::default() };
    let purpose_other = Purpose { kind: "person".to_owned(), user_id: Some("u2".to_owned()), ..Purpose::default() };
    let queue = Queue {
        working: vec![
            Working {
                agent_id: "a1".to_owned(),
                run_id: "r1".to_owned(),
                purpose: purpose_agent.clone(),
                estimated_end_at: Some(now + 120_000),
                overdue: false,
            },
            Working {
                agent_id: "a2".to_owned(),
                run_id: "r2".to_owned(),
                purpose: purpose_me.clone(),
                estimated_end_at: Some(now - 60_000),
                overdue: false,
            },
        ],
        waiting: vec![
            Waiting {
                agent_id: "a2".to_owned(),
                run_id: "r2".to_owned(),
                purpose: purpose_agent.clone(),
                position: 1,
                estimated_start_at: Some(now + 180_000),
                after: Vec::new(),
                channel_id: "c1".to_owned(),
            },
            Waiting {
                agent_id: "a3".to_owned(),
                run_id: "r3".to_owned(),
                purpose: purpose_other.clone(),
                position: 2,
                estimated_start_at: Some(now + 300_000),
                after: vec!["a1".to_owned()],
                channel_id: "c2".to_owned(),
            },
        ],
        moving: false,
    };
    let (working, waiting, full, all_started_at) = queue_view(&queue, "u1");
    let mine = working.iter().filter(|(_, mine)| *mine).count() + waiting.iter().filter(|(_, mine)| *mine).count();
    let agents = [("a1", "Ada"), ("a2", "Theo"), ("a3", "Íris")];
    let people = [("u1", "Ravi"), ("u2", "Theo")];
    let left = queue_left_words(&queue.working[0], now);
    let overdue = queue_left_words(&queue.working[1], now);
    let start_in = queue_start_words(&queue.waiting[0], &agents, now);
    let start_after = queue_start_words(
        &Waiting { position: 1, estimated_start_at: None, after: vec!["a1".to_owned()], ..queue.waiting[0].clone() },
        &agents,
        now,
    );
    let wait_after = queue_wait_words(&queue, Some(&queue.waiting[1]), &agents);
    let wait_head = queue_wait_words(&queue, Some(&queue.waiting[0]), &agents);
    let receipt = Receipt {
        agents: vec![
            ("a1".to_owned(), "queued".to_owned()),
            ("a2".to_owned(), "handled".to_owned()),
            ("a3".to_owned(), "waiting".to_owned()),
        ],
        run_of: vec![
            ("a1".to_owned(), "r9".to_owned()),
            ("a2".to_owned(), "r8".to_owned()),
            ("a3".to_owned(), "r10".to_owned()),
        ],
        mentioned: vec!["a1".to_owned(), "a2".to_owned(), "a3".to_owned()],
        ..Receipt::default()
    };
    let fan = fan_out_of(&receipt, None);
    let other_receipts = vec![
        (true, receipt.clone()),
        (
            false,
            Receipt {
                agents: vec![("a4".to_owned(), "queued".to_owned())],
                run_of: vec![("a4".to_owned(), "r7".to_owned())],
                ..Receipt::default()
            },
        ),
        (false, Receipt { agents: vec![("a5".to_owned(), "queued".to_owned())], ..Receipt::default() }),
    ];
    let waits = conversation_waits(&other_receipts, &["r8".to_owned()]);
    let found = waiting_for(Some(&queue), Some(&receipt), "a2", "c1");
    let by_channel = waiting_for(Some(&queue), None, "a3", "c2");
    let chip_line =
        fan_chip_words(&FanAgent { agent_id: "a1".to_owned(), state: FanState::InLine, position: Some(2) }, "en");
    let chip_state =
        fan_chip_words(&FanAgent { agent_id: "a2".to_owned(), state: FanState::Answered, position: None }, "en");
    json!({
        "headline": format!("{} working · {} waiting", working.len(), waiting.len()),
        "tone": "accent",
        "icon": "person.2",
        "eta": { "soon": eta_minutes(now + 90_000, now), "past": eta_minutes(now - 120_000, now) },
        "nth": { "one": nth_key("en", 1), "two": nth_key("en", 2), "other": nth_key("fr", 2) },
        "queue": {
            "working": working.len(),
            "waiting": waiting.len(),
            "mine": mine,
            "full": full,
            "allStarted": all_started_at.map(|at| eta_minutes(at, now)),
        },
        "fill": queue_fill_kinds(&queue.working).iter().map(|(kind, count)| json!({ "kind": kind, "count": count })).collect::<Vec<_>>(),
        "keys": {
            "button": queue_button_key(waiting.len()),
            "idle": queue_button_key(0),
            "status": queue_status_key(full),
            "free": queue_status_key(false),
        },
        "allStarted": queue_all_started_minutes(all_started_at, waiting.len(), now),
        "oneInLine": queue_all_started_minutes(all_started_at, 1, now),
        "purpose": {
            "you": words_json(&purpose_words(&purpose_me, "u1", &people, &agents)),
            "person": words_json(&purpose_words(&Purpose { kind: "person".to_owned(), user_id: Some("u2".to_owned()), ..Purpose::default() }, "u1", &people, &agents)),
            "someone": words_json(&purpose_words(&Purpose { kind: "person".to_owned(), ..Purpose::default() }, "u1", &people, &agents)),
            "agent": words_json(&purpose_words(&purpose_agent, "u1", &people, &agents)),
            "routine": words_json(&purpose_words(&Purpose { kind: "routine".to_owned(), ..Purpose::default() }, "u1", &people, &agents)),
        },
        "where": {
            "channel": where_words(&Place::Channel { name: "dev".to_owned(), thread: false }),
            "thread": where_words(&Place::Channel { name: "dev".to_owned(), thread: true }),
            "dm": where_words(&Place::Dm { mine: false, with_name: Some("Theo".to_owned()) }),
            "mine": where_words(&Place::Dm { mine: true, with_name: None }),
            "agents": where_words(&Place::Agents),
            "hidden": where_words(&Place::Hidden),
        },
        "left": { "left": left.as_ref().map(words_json), "overdue": overdue.as_ref().map(words_json), "none": queue_left_words(&Working::default(), now).as_ref().map(words_json) },
        "start": { "in": start_in.as_ref().map(words_json), "after": start_after.as_ref().map(words_json), "none": queue_start_words(&Waiting::default(), &[], now).as_ref().map(words_json) },
        "wait": { "after": words_json(&wait_after), "head": words_json(&wait_head) },
        "waitingFor": {
            "run": found.as_ref().map(|row| json!({ "agentId": row.agent_id, "runId": row.run_id, "position": row.position })),
            "channel": by_channel.as_ref().map(|row| json!({ "agentId": row.agent_id, "runId": row.run_id, "position": row.position })),
            "none": waiting_for(Some(&queue), None, "a9", "c9"),
        },
        "waits": {
            "count": waits.len(),
            "items": waits.iter().map(|(key, run_id)| json!({ "key": key, "runId": run_id })).collect::<Vec<_>>(),
        },
        "away": { "away": away_ms(now - 180_000, now), "past": away_ms(now + 5_000, now) },
        "fan": {
            "states": { "handled": fan_state_of("handled").map(FanState::as_str), "passed": fan_state_of("passed").map(FanState::as_str), "none": fan_state_of("x").map(FanState::as_str) },
            "out": fan.as_ref().map(|fan| json!({
                "called": fan.called,
                "answered": fan.answered,
                "working": fan.working,
                "inLine": fan.in_line,
                "failed": fan.failed,
                "order": fan.agents.iter().map(|agent| agent.agent_id.clone()).collect::<Vec<_>>(),
            })),
            "shows": { "agent": fan_shows(true, fan.as_ref(), Some(&receipt)), "human": fan_shows(false, fan.as_ref(), Some(&receipt)), "none": fan_shows(true, None, Some(&receipt)) },
            "chips": { "nth": words_json(&chip_line), "answered": words_json(&chip_state) },
        },
        "line": format!("{} · {}", FanState::Answered.as_str(), queue.waiting.len()),
        "summary": [
            { "key": "working", "value": working.len().to_string() },
            { "key": "waiting", "value": waiting.len().to_string() },
            { "key": "mine", "value": mine.to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn waiting(position: i64) -> Waiting {
        Waiting { position, ..Waiting::default() }
    }

    #[test]
    fn the_estimates_and_the_line() {
        let now = 1_700_000_000_000;
        // whole minutes, never zero
        assert_eq!(eta_minutes(now + 90_000, now), 2);
        assert_eq!(eta_minutes(now, now), 1);
        assert_eq!(eta_minutes(now - 120_000, now), 1);
        // the language's ordinal form
        assert_eq!(nth_key("en", 1), "queue.nth.one");
        assert_eq!(nth_key("en", 2), "queue.nth.two");
        assert_eq!(nth_key("fr", 2), "queue.nth.other");
        // the queue as its dialog draws it
        let purpose = |kind: &str, user: Option<&str>| Purpose {
            kind: kind.to_owned(),
            user_id: user.map(str::to_owned),
            ..Purpose::default()
        };
        let queue = Queue {
            working: vec![
                Working { run_id: "r1".to_owned(), purpose: purpose("agent", None), ..Working::default() },
                Working { run_id: "r2".to_owned(), purpose: purpose("person", Some("u1")), ..Working::default() },
            ],
            waiting: vec![
                Waiting {
                    run_id: "r3".to_owned(),
                    purpose: purpose("person", Some("u2")),
                    position: 1,
                    estimated_start_at: Some(now + 120_000),
                    ..Waiting::default()
                },
                Waiting {
                    run_id: "r4".to_owned(),
                    purpose: purpose("agent", None),
                    position: 2,
                    estimated_start_at: Some(now + 240_000),
                    ..Waiting::default()
                },
            ],
            moving: false,
        };
        let (working, waiting, full, all_started_at) = queue_view(&queue, "u1");
        assert_eq!((working.len(), waiting.len(), full), (2, 2, true));
        assert!(working[1].1);
        assert!(!waiting[0].1);
        assert_eq!(all_started_at, Some(now + 240_000));
        let open = Queue { waiting: vec![waiting(1)], ..queue.clone() };
        let (_, _, full, all_started_at) = queue_view(&open, "u1");
        assert!(full);
        assert_eq!(all_started_at, None);
        // what fills it, and the button and status' words
        assert_eq!(queue_fill_kinds(&queue.working), [("agent", 1), ("person", 1)]);
        assert_eq!(queue_button_key(2), "queue.button");
        assert_eq!(queue_button_key(0), "queue.buttonIdle");
        assert_eq!(queue_status_key(true), "queue.waiting");
        assert_eq!(queue_status_key(false), "queue.free");
        // all started
        assert_eq!(queue_all_started_minutes(Some(now + 300_000), 2, now), Some(5));
        assert_eq!(queue_all_started_minutes(Some(now + 300_000), 1, now), None);
        assert_eq!(queue_all_started_minutes(None, 2, now), None);
        // what a turn is for
        assert_eq!(purpose_words(&purpose("person", Some("u1")), "u1", &[], &[]).key, "queue.purpose.you");
        assert_eq!(
            purpose_words(&purpose("person", Some("u2")), "u1", &[("u2", "Theo")], &[])
                .values
                .get("name")
                .map(String::as_str),
            Some("Theo")
        );
        assert_eq!(purpose_words(&purpose("person", None), "u1", &[], &[]).key, "queue.purpose.someone");
        assert_eq!(
            purpose_words(
                &Purpose { kind: "agent".to_owned(), agent_id: Some("a1".to_owned()), ..Purpose::default() },
                "u1",
                &[],
                &[("a1", "Ada")]
            )
            .values
            .get("name")
            .map(String::as_str),
            Some("Ada")
        );
        assert_eq!(
            purpose_words(&Purpose { kind: "agent".to_owned(), ..Purpose::default() }, "u1", &[], &[]).key,
            "queue.purpose.someAgent"
        );
        assert_eq!(
            purpose_words(&Purpose { kind: "routine".to_owned(), ..Purpose::default() }, "u1", &[], &[]).key,
            "queue.purpose.routine"
        );
        // where it answers
        assert_eq!(where_words(&Place::Channel { name: "dev".to_owned(), thread: false })["text"], "#dev");
        assert_eq!(where_words(&Place::Channel { name: "dev".to_owned(), thread: true })["key"], "queue.where.thread");
        assert_eq!(where_words(&Place::Dm { mine: true, with_name: None })["key"], "queue.where.yourDm");
        assert_eq!(where_words(&Place::Dm { mine: false, with_name: Some("Theo".to_owned()) })["name"], "Theo");
        assert_eq!(where_words(&Place::Dm { mine: false, with_name: None })["key"], "queue.where.private");
        assert_eq!(where_words(&Place::Agents)["key"], "queue.where.agents");
        assert_eq!(where_words(&Place::Hidden)["key"], "queue.where.private");
    }

    #[test]
    fn the_rows_and_the_waits() {
        let now = 1_700_000_000_000;
        // a working row's time
        let left = queue_left_words(&Working { estimated_end_at: Some(now + 120_000), ..Working::default() }, now)
            .unwrap_or_default();
        assert_eq!(left.key, "queue.left");
        assert_eq!(left.values.get("n").map(String::as_str), Some("2"));
        assert_eq!(
            queue_left_words(&Working { estimated_end_at: Some(now - 1_000), ..Working::default() }, now)
                .map(|words| words.key),
            Some("queue.overdue".to_owned())
        );
        assert_eq!(
            queue_left_words(
                &Working { overdue: true, estimated_end_at: Some(now + 60_000), ..Working::default() },
                now
            )
            .map(|words| words.key),
            Some("queue.overdue".to_owned())
        );
        assert_eq!(queue_left_words(&Working::default(), now), None);
        // a waiting row's time
        let start =
            queue_start_words(&Waiting { estimated_start_at: Some(now + 180_000), ..Waiting::default() }, &[], now)
                .unwrap_or_default();
        assert_eq!(start.key, "queue.startsIn");
        assert_eq!(start.values.get("n").map(String::as_str), Some("3"));
        let after = queue_start_words(
            &Waiting { position: 1, after: vec!["a1".to_owned()], ..Waiting::default() },
            &[("a1", "Ada")],
            now,
        )
        .unwrap_or_default();
        assert_eq!(after.key, "queue.startsAfter");
        assert_eq!(after.values.get("after").map(String::as_str), Some("Ada"));
        assert_eq!(
            queue_start_words(
                &Waiting { position: 2, after: vec!["a1".to_owned()], ..Waiting::default() },
                &[("a1", "Ada")],
                now
            ),
            None
        );
        // the turn's one line, behind the one ahead
        let queue = Queue {
            waiting: vec![
                Waiting { agent_id: "a1".to_owned(), position: 1, ..Waiting::default() },
                Waiting { agent_id: "a2".to_owned(), position: 2, ..Waiting::default() },
            ],
            ..Queue::default()
        };
        let after = queue_wait_words(&queue, Some(&queue.waiting[1]), &[("a1", "Ada")]);
        assert_eq!(after.key, "queue.waitingAfter");
        assert_eq!(after.values.get("name").map(String::as_str), Some("Ada"));
        assert_eq!(queue_wait_words(&queue, Some(&queue.waiting[0]), &[]).key, "queue.waiting");
        assert_eq!(queue_wait_words(&queue, None, &[]).key, "queue.waiting");
        // an agent's place for a message: by its run first, else by this conversation
        let receipt = Receipt { run_of: vec![("a1".to_owned(), "r1".to_owned())], ..Receipt::default() };
        assert_eq!(waiting_for(Some(&queue), Some(&receipt), "a1", "c1").map(|row| row.agent_id), None);
        let with_run = Queue {
            waiting: vec![Waiting {
                agent_id: "a1".to_owned(),
                run_id: "r1".to_owned(),
                position: 3,
                ..Waiting::default()
            }],
            ..Queue::default()
        };
        assert_eq!(waiting_for(Some(&with_run), Some(&receipt), "a1", "c1").map(|row| row.position), Some(3));
        let by_channel = Queue {
            waiting: vec![Waiting {
                agent_id: "a1".to_owned(),
                run_id: "r9".to_owned(),
                channel_id: "c1".to_owned(),
                ..Waiting::default()
            }],
            ..Queue::default()
        };
        assert_eq!(waiting_for(Some(&by_channel), None, "a1", "c1").map(|row| row.run_id.as_str()), Some("r9"));
        assert_eq!(waiting_for(None, None, "a1", "c1"), None);
        // the waits a conversation shows
        let receipts = vec![
            (
                true,
                Receipt {
                    agents: vec![
                        ("a1".to_owned(), "queued".to_owned()),
                        ("a2".to_owned(), "handled".to_owned()),
                        ("a3".to_owned(), "waiting".to_owned()),
                    ],
                    run_of: vec![("a1".to_owned(), "r1".to_owned()), ("a2".to_owned(), "r2".to_owned())],
                    ..Receipt::default()
                },
            ),
            (
                false,
                Receipt {
                    agents: vec![("a4".to_owned(), "queued".to_owned())],
                    run_of: vec![("a4".to_owned(), "r7".to_owned())],
                    ..Receipt::default()
                },
            ),
            (false, Receipt { agents: vec![("a5".to_owned(), "queued".to_owned())], ..Receipt::default() }),
        ];
        let waits = conversation_waits(&receipts, &[]);
        assert_eq!(waits.len(), 2);
        assert_eq!(waits[0], ("r7".to_owned(), Some("r7".to_owned())));
        assert_eq!(waits[1], ("a5".to_owned(), None));
        let done = conversation_waits(&receipts, &["r7".to_owned()]);
        assert_eq!(done, [("a5".to_owned(), None)]);
        // away time, and a phase's state
        assert_eq!(away_ms(now - 180_000, now), 180_000);
        assert_eq!(away_ms(now + 5_000, now), 0);
        assert_eq!(fan_state_of("handled"), Some(FanState::Answered));
        assert_eq!(fan_state_of("passed"), Some(FanState::Failed));
        assert_eq!(fan_state_of("claimed"), Some(FanState::Working));
        assert_eq!(fan_state_of("x"), None);
    }

    #[test]
    fn the_fan_out() {
        let receipt = Receipt {
            agents: vec![
                ("a1".to_owned(), "queued".to_owned()),
                ("a2".to_owned(), "handled".to_owned()),
                ("a3".to_owned(), "waiting".to_owned()),
            ],
            run_of: vec![
                ("a1".to_owned(), "r1".to_owned()),
                ("a2".to_owned(), "r2".to_owned()),
                ("a3".to_owned(), "r3".to_owned()),
            ],
            mentioned: vec!["a1".to_owned(), "a2".to_owned(), "a3".to_owned()],
            ..Receipt::default()
        };
        let fan = fan_out_of(&receipt, None).unwrap_or_default();
        assert_eq!((fan.called, fan.answered, fan.working, fan.in_line, fan.failed), (3, 1, 1, 1, 0));
        assert_eq!(fan.agents.iter().map(|agent| agent.agent_id.as_str()).collect::<Vec<_>>(), ["a2", "a3", "a1"]);
        assert_eq!(fan.agents[2].position, None);
        // the queue gives the line's places and a turn at work
        let queue = Queue {
            working: vec![Working { run_id: "r3".to_owned(), ..Working::default() }],
            waiting: vec![Waiting { run_id: "r1".to_owned(), position: 2, ..Waiting::default() }],
            ..Queue::default()
        };
        let fan = fan_out_of(&receipt, Some(&queue)).unwrap_or_default();
        assert_eq!(
            fan.agents.iter().find(|agent| agent.agent_id == "a3").map(|agent| agent.state),
            Some(FanState::Working)
        );
        let line = fan.agents.iter().find(|agent| agent.agent_id == "a1").unwrap_or_default();
        assert_eq!((line.state, line.position), (FanState::InLine, Some(2)));
        // one agent alone, or blocked ones, show no strip
        let one = Receipt { agents: vec![("a1".to_owned(), "queued".to_owned())], ..Receipt::default() };
        assert_eq!(fan_out_of(&one, None), None);
        let blocked = Receipt { blocked: vec!["a2".to_owned(), "a3".to_owned()], ..receipt.clone() };
        assert_eq!(fan_out_of(&blocked, None), None);
        // whether a message shows it: an agent's, two runs, one still to come
        assert!(fan_shows(true, Some(&fan), Some(&receipt)));
        assert!(!fan_shows(false, Some(&fan), Some(&receipt)));
        assert!(!fan_shows(true, None, Some(&receipt)));
        let settled = FanOut { working: 0, in_line: 0, ..fan.clone() };
        assert!(!fan_shows(true, Some(&settled), Some(&receipt)));
        // one agent's chip
        let chip =
            fan_chip_words(&FanAgent { agent_id: "a1".to_owned(), state: FanState::InLine, position: Some(2) }, "en");
        assert_eq!(chip.key, "queue.nth.two");
        assert_eq!(chip.values.get("n").map(String::as_str), Some("2"));
        assert_eq!(
            fan_chip_words(&FanAgent { agent_id: "a1".to_owned(), state: FanState::InLine, position: None }, "en").key,
            "queue.fan.chip.inLine"
        );
        assert_eq!(
            fan_chip_words(&FanAgent { agent_id: "a1".to_owned(), state: FanState::Answered, position: None }, "en")
                .key,
            "queue.fan.chip.answered"
        );
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["eta"]["soon"], 2);
        assert_eq!(state["eta"]["past"], 1);
        assert_eq!(state["nth"]["one"], "queue.nth.one");
        assert_eq!(state["nth"]["other"], "queue.nth.other");
        assert_eq!(state["queue"]["working"], 2);
        assert_eq!(state["queue"]["waiting"], 2);
        assert_eq!(state["queue"]["mine"], 1);
        assert_eq!(state["queue"]["full"], true);
        assert_eq!(state["queue"]["allStarted"], 5);
        assert_eq!(state["fill"], json!([{ "kind": "agent", "count": 1 }, { "kind": "person", "count": 1 }]));
        assert_eq!(state["keys"]["button"], "queue.button");
        assert_eq!(state["keys"]["status"], "queue.waiting");
        assert_eq!(state["allStarted"], 5);
        assert_eq!(state["oneInLine"], null);
        assert_eq!(state["purpose"]["you"]["key"], "queue.purpose.you");
        assert_eq!(state["purpose"]["person"]["values"]["name"], "Theo");
        assert_eq!(state["purpose"]["someone"]["key"], "queue.purpose.someone");
        assert_eq!(state["purpose"]["agent"]["values"]["name"], "Ada");
        assert_eq!(state["purpose"]["routine"]["key"], "queue.purpose.routine");
        assert_eq!(state["where"]["channel"]["text"], "#dev");
        assert_eq!(state["where"]["thread"]["key"], "queue.where.thread");
        assert_eq!(state["where"]["dm"]["name"], "Theo");
        assert_eq!(state["where"]["mine"]["key"], "queue.where.yourDm");
        assert_eq!(state["where"]["agents"]["key"], "queue.where.agents");
        assert_eq!(state["where"]["hidden"]["key"], "queue.where.private");
        assert_eq!(state["left"]["left"]["key"], "queue.left");
        assert_eq!(state["left"]["overdue"]["key"], "queue.overdue");
        assert_eq!(state["left"]["none"], null);
        assert_eq!(state["start"]["in"]["key"], "queue.startsIn");
        assert_eq!(state["start"]["after"]["key"], "queue.startsAfter");
        assert_eq!(state["start"]["none"], null);
        assert_eq!(state["wait"]["after"]["key"], "queue.waitingAfter");
        assert_eq!(state["wait"]["head"]["key"], "queue.waiting");
        assert_eq!(state["waitingFor"]["run"]["agentId"], "a2");
        assert_eq!(state["waitingFor"]["channel"]["agentId"], "a3");
        assert_eq!(state["waitingFor"]["none"], null);
        assert_eq!(state["waits"]["count"], 2);
        assert_eq!(state["waits"]["items"][0]["key"], "r7");
        assert_eq!(state["waits"]["items"][1]["runId"], null);
        assert_eq!(state["away"]["away"], 180_000);
        assert_eq!(state["away"]["past"], 0);
        assert_eq!(state["fan"]["states"]["handled"], "answered");
        assert_eq!(state["fan"]["states"]["passed"], "failed");
        assert_eq!(state["fan"]["out"]["called"], 3);
        assert_eq!(state["fan"]["out"]["order"], json!(["a2", "a3", "a1"]));
        assert_eq!(state["fan"]["shows"]["agent"], true);
        assert_eq!(state["fan"]["shows"]["human"], false);
        assert_eq!(state["fan"]["chips"]["nth"]["key"], "queue.nth.two");
        assert_eq!(state["fan"]["chips"]["answered"]["key"], "queue.fan.chip.answered");
        assert_eq!(state["line"], "answered · 2");
        assert_eq!(state["summary"][0]["key"], "working");
    }
}
