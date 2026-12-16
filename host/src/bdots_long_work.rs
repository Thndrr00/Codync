#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/long-work.ts` (Apache 2.0): long work (ADR 0121) as every app draws it.
//!
//! Minutes as people say them (a key with the count); the line under a work's anchor (its tone, its words' key and values,
//! whether it still updates, the question it waits on as plain text, its task, stopping it, its end message and where its
//! updates are); when it says more; a handed work's line under the reply that handed it (its state and facts); a reply's
//! hand-off lines (two or more that failed for one reason are one line); the ends posted home for failed hand-offs that
//! their line already says; whether it waits on a person or is over; whether an end can be continued from; how far its plan
//! is; the agent's status line on background work; the legacy `talker_status` line's wait; the server's own update of a
//! silent work; a card's blocked badge; and the end posted home for a work that failed or was stopped.
//!
//! Words reuse `bdots_routine_view::Words`; a question is read as a line of plain text with `bdots_markdown::plain_lines`.
//! Durations travel as minutes for the client to word. Times are epoch milliseconds, already parsed. Only `botInsights`
//! uses this.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::bdots_markdown::plain_lines;
use crate::bdots_routine_view::Words;

/// The tone a work's line draws in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkTone {
    #[default]
    Working,
    Waiting,
    Queued,
    Done,
    Failed,
    Stopped,
}

impl WorkTone {
    /// The word the tone is drawn and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            WorkTone::Working => "working",
            WorkTone::Waiting => "waiting",
            WorkTone::Queued => "queued",
            WorkTone::Done => "done",
            WorkTone::Failed => "failed",
            WorkTone::Stopped => "stopped",
        }
    }
}

/// The reader and what the line needs to know about them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Context {
    /// The reader; none: nobody signed in.
    pub me_id: Option<String>,
    pub agent_name: String,
    /// Who may stop it.
    pub can_stop: bool,
    /// Shown inside the thread its updates go to: the line doesn't repeat the last one.
    pub in_updates_thread: bool,
}

/// The question a work waits on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    pub text: String,
    pub message_id: Option<String>,
    /// Asked of this person; none: of whoever asked for the work.
    pub requested_for_user_id: Option<String>,
}

/// The task a work has a card for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Issue {
    pub id: String,
    pub number: i64,
}

/// One step of a work's plan.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanStep {
    /// `done`, `doing` or `todo`.
    pub state: String,
}

/// A long work, as its line reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// `queued`, `working`, `done`, `failed` or `canceled`.
    pub status: String,
    /// `queued`, `waiting_approval`, `waiting_input`, `waiting_computer` or `paused`.
    pub state: Option<String>,
    pub started_at: i64,
    pub finished_at: Option<i64>,
    pub requested_by_user_id: Option<String>,
    pub run_id: Option<String>,
    pub question: Option<Question>,
    pub issue: Option<Issue>,
    pub thread_id: Option<String>,
    pub last_update: Option<String>,
    pub result_message_id: Option<String>,
    pub queue_position: Option<i64>,
    pub paused_until: Option<i64>,
    pub next_update_at: Option<i64>,
    pub canceled_by_agent_id: Option<String>,
    pub canceled_by_user_id: Option<String>,
    /// Who stopped it, already resolved.
    pub canceled_by_name: Option<String>,
    pub error_code: Option<String>,
    pub plan: Vec<PlanStep>,
    /// The step it is on, already worded.
    pub plan_step: Option<String>,
}

/// The line under a work's anchor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkLine {
    pub tone: WorkTone,
    /// Its words' key.
    pub key: &'static str,
    pub values: BTreeMap<String, String>,
    /// The latest update, as a second line; none once over or inside its own thread.
    pub update: Option<String>,
    /// What it waits to hear, in place of that update.
    pub question: Option<Question>,
    /// "Task #42", when it has a card.
    pub task_number: Option<i64>,
    /// Stopping it, while it isn't over.
    pub stop_run_id: Option<String>,
    /// Its end message, and the key of that link's words.
    pub result_message_id: Option<String>,
    pub result_key: Option<&'static str>,
    pub thread_id: Option<String>,
    /// When it says more, while it works.
    pub next: Option<Words>,
    /// When a paused work comes back.
    pub paused_until: Option<i64>,
}

/// A handed work's line under the reply of the agent that handed it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HandedLine {
    pub tone: WorkTone,
    /// The coloured word's key.
    pub state_key: &'static str,
    /// What follows it, each fact on one line.
    pub facts: Vec<Words>,
    /// Failed: why, when it has short words.
    pub why_key: Option<&'static str>,
    pub stop_run_id: Option<String>,
    pub result_message_id: Option<String>,
    pub question: Option<Question>,
}

/// A reply's hand-off line: one work, or several that failed for one reason.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HandedRow {
    /// `one` or `failed`.
    pub kind: &'static str,
    /// Its work, by index into the list.
    pub works: Vec<usize>,
    /// A group's words' key.
    pub key: Option<&'static str>,
}

/// The agent's status line on background work.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkStatus {
    pub count: Option<i64>,
    /// `approval`, `input`, `computer` or another wait.
    pub wait: Option<String>,
    pub subject: Option<String>,
    pub second: Option<String>,
    pub since: Option<i64>,
}

/// A card's blocked badge.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Blocked {
    /// `waiting_approval`, `waiting_input`, `waiting_computer`, `paused` or `failed`.
    pub reason: String,
}

fn words(key: &str) -> Words {
    Words { key: key.to_owned(), values: BTreeMap::new(), fallback: None }
}

fn words_with(key: &str, values: BTreeMap<String, String>) -> Words {
    Words { key: key.to_owned(), values, fallback: None }
}

fn minutes_of(ms: i64) -> i64 {
    (ms as f64 / 60_000.0).round().max(1.0) as i64
}

fn put(values: &mut BTreeMap<String, String>, key: &str, value: impl ToString) {
    values.insert(key.to_owned(), value.to_string());
}

/// Minutes as people say them: a key with the count (or hours and minutes).
pub fn work_duration_words(ms: i64) -> Words {
    let minutes = minutes_of(ms);
    if minutes < 60 {
        let mut values = BTreeMap::new();
        put(&mut values, "count", minutes);
        return words_with("work.duration.minutes", values);
    }
    let hours = minutes / 60;
    let rest = minutes % 60;
    let mut values = BTreeMap::new();
    if rest > 0 {
        put(&mut values, "h", hours);
        put(&mut values, "m", rest);
        words_with("work.duration.hoursMinutes", values)
    } else {
        put(&mut values, "count", hours);
        words_with("work.duration.hours", values)
    }
}

/// The question read as a line of plain text (its card draws the Markdown).
pub fn question_text(question: &Question) -> String {
    let lines = plain_lines(&question.text).join(" ");
    if lines.is_empty() { question.text.clone() } else { lines }
}

/// The line under a work's anchor.
pub fn work_line(work: &Work, context: &Context, now: i64) -> WorkLine {
    let mine = context.me_id.is_some() && context.me_id == work.requested_by_user_id;
    let over = work_is_over(&work.status);
    let stop_run_id = if !over && context.can_stop { work.run_id.clone() } else { None };
    let asked = work.state.as_deref() == Some("waiting_input").then(|| work.question.clone()).flatten();
    let question = asked.map(|question| Question { text: question_text(&question), ..question });
    let update = if over || question.is_some() || context.in_updates_thread { None } else { work.last_update.clone() };
    let base = WorkLine {
        update,
        question,
        task_number: work.issue.as_ref().map(|issue| issue.number),
        stop_run_id,
        thread_id: work.thread_id.clone(),
        ..WorkLine::default()
    };
    let took = minutes_of(work.finished_at.unwrap_or(now) - work.started_at);
    let duration = |key: &'static str| {
        let mut values = BTreeMap::new();
        put(&mut values, "minutes", took);
        WorkLine { tone: WorkTone::Working, key, values, ..base.clone() }
    };
    if work.status == "done" {
        let mut line = duration("work.line.done");
        line.tone = WorkTone::Done;
        line.result_key = work.result_message_id.as_ref().map(|_| "work.result");
        line.result_message_id = work.result_message_id.clone();
        return line;
    }
    if work.status == "failed" {
        let mut line =
            WorkLine { tone: WorkTone::Failed, key: "work.line.failed", values: BTreeMap::new(), ..base.clone() };
        line.result_key = work.result_message_id.as_ref().map(|_| "work.whatHappened");
        line.result_message_id = work.result_message_id.clone();
        return line;
    }
    if work.status == "canceled" {
        let mut values = BTreeMap::new();
        put(&mut values, "minutes", took);
        let key = match &work.canceled_by_name {
            Some(name) => {
                put(&mut values, "name", name);
                "work.line.canceled"
            }
            None => "work.line.canceledAnon",
        };
        return WorkLine { tone: WorkTone::Stopped, key, values, ..base.clone() };
    }
    if work.state.as_deref() == Some("queued") || work.status == "queued" {
        let mut values = BTreeMap::new();
        put(&mut values, "agent", &context.agent_name);
        put(&mut values, "position", work.queue_position.unwrap_or(1));
        return WorkLine { tone: WorkTone::Queued, key: "work.line.queued", values, ..base.clone() };
    }
    if work.state.as_deref() == Some("paused") {
        return match work.paused_until {
            Some(paused_until) => WorkLine {
                tone: WorkTone::Waiting,
                key: "work.line.pausedUntil",
                values: BTreeMap::new(),
                paused_until: Some(paused_until),
                ..base.clone()
            },
            None => {
                WorkLine { tone: WorkTone::Waiting, key: "work.line.paused", values: BTreeMap::new(), ..base.clone() }
            }
        };
    }
    let wait = match work.state.as_deref() {
        Some("waiting_approval") => {
            Some(if mine { "work.line.waitingApprovalYou" } else { "work.line.waitingApproval" })
        }
        Some("waiting_input") => {
            let me = work.question.as_ref().and_then(|question| question.requested_for_user_id.as_deref());
            let for_me = match me {
                Some(id) => Some(id) == context.me_id.as_deref(),
                None => mine,
            };
            Some(if for_me { "work.line.waitingAnswerYou" } else { "work.line.waitingAnswer" })
        }
        Some("waiting_computer") => Some("work.line.waitingComputer"),
        _ => None,
    };
    if let Some(key) = wait {
        return WorkLine { tone: WorkTone::Waiting, key, values: BTreeMap::new(), ..base.clone() };
    }
    let mut values = BTreeMap::new();
    put(&mut values, "minutes", minutes_of(now - work.started_at));
    WorkLine { tone: WorkTone::Working, key: "work.line.working", values, next: next_update_words(work, now), ..base }
}

/// When a working agent says more, as a line of its own; none when it promised none.
pub fn next_update_words(work: &Work, now: i64) -> Option<Words> {
    let left = work.next_update_at? - now;
    let mut values = BTreeMap::new();
    if left > 60_000 {
        put(&mut values, "minutes", (left as f64 / 60_000.0).round() as i64);
        Some(words_with("work.line.next", values))
    } else {
        Some(words("work.line.nextSoon"))
    }
}

/// A handed work's line under the reply of the agent that handed it.
pub fn handed_line(work: &Work, context: &Context, now: i64) -> HandedLine {
    let base = work_line(work, context, now);
    let took = work_duration_words(work.finished_at.unwrap_or(now) - work.started_at);
    let out = HandedLine {
        tone: base.tone,
        stop_run_id: base.stop_run_id,
        result_message_id: base.result_message_id,
        question: base.question,
        ..HandedLine::default()
    };
    if work.status == "done" {
        return HandedLine { state_key: "work.handed.ready", facts: vec![took], ..out };
    }
    if work.status == "failed" {
        let why_key = (work.error_code.as_deref() == Some("run.no_ai")).then_some("work.handed.noAi");
        return HandedLine { state_key: "work.handed.failed", why_key, ..out };
    }
    if work.status == "canceled" {
        return HandedLine { state_key: "work.handed.stopped", facts: vec![took], ..out };
    }
    if base.tone == WorkTone::Queued {
        return HandedLine { state_key: "work.handed.queued", ..out };
    }
    let mine = context.me_id.is_some() && context.me_id == work.requested_by_user_id;
    let for_me = match work.question.as_ref().and_then(|question| question.requested_for_user_id.as_deref()) {
        Some(id) => Some(id) == context.me_id.as_deref(),
        None => mine,
    };
    let wait = match work.state.as_deref() {
        Some("waiting_input") => Some(if for_me { "work.handed.waitingYou" } else { "work.handed.waiting" }),
        Some("waiting_approval") => {
            Some(if mine { "work.handed.waitingApprovalYou" } else { "work.handed.waitingApproval" })
        }
        Some("waiting_computer") => Some("work.handed.waitingComputer"),
        Some("paused") => Some("work.handed.paused"),
        _ => None,
    };
    if let Some(state_key) = wait {
        return HandedLine { state_key, facts: vec![took], ..out };
    }
    let mut facts = Vec::new();
    if let Some(step) = &work.plan_step {
        let mut values = BTreeMap::new();
        put(&mut values, "step", step);
        facts.push(words_with("work.handed.step", values));
    }
    facts.push(took);
    HandedLine { state_key: "work.handed.working", facts, ..out }
}

/// A reply's hand-off lines: two or more that failed for one reason are one line, where the first was.
pub fn handed_rows(works: &[Work]) -> Vec<HandedRow> {
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for (index, work) in works.iter().enumerate() {
        if work.status != "failed" {
            continue;
        }
        let code = work.error_code.clone().unwrap_or_default();
        match groups.iter_mut().find(|(known, _)| *known == code) {
            Some((_, indexes)) => indexes.push(index),
            None => groups.push((code, vec![index])),
        }
    }
    let mut rows = Vec::new();
    for index in 0..works.len() {
        let group = groups.iter().find(|(_, indexes)| indexes.contains(&index));
        match group {
            Some((_, indexes)) if indexes.len() > 1 => {
                if indexes.first() == Some(&index) {
                    rows.push(HandedRow {
                        kind: "failed",
                        works: indexes.clone(),
                        key: Some("work.handed.failedGroup"),
                    });
                }
            }
            _ => {
                rows.push(HandedRow { kind: "one", works: vec![index], key: None });
            }
        }
    }
    rows
}

/// The ends posted home for failed hand-offs whose line under the reply already says it: the ids to hide.
pub fn handed_reports_shown(rows: &[(String, Vec<String>, bool)]) -> Vec<String> {
    let mut reports: Vec<String> = Vec::new();
    for (_, ids, _) in rows {
        for id in ids {
            if !reports.contains(id) {
                reports.push(id.clone());
            }
        }
    }
    if reports.is_empty() {
        return Vec::new();
    }
    rows.iter()
        .filter(|(id, _, continuable)| reports.contains(id) && !continuable)
        .map(|(id, _, _)| id.clone())
        .collect()
}

/// Held on a person's answer or approval, whose card is in its thread.
pub fn work_waits_on_person(state: Option<&str>) -> bool {
    matches!(state, Some("waiting_input") | Some("waiting_approval"))
}

/// A work that ended (done, failed or stopped): its anchor is dimmed and keeps no promise.
pub fn work_is_over(status: &str) -> bool {
    matches!(status, "done" | "failed" | "canceled")
}

/// A work's end posted home after its AI provider failed: whether Continuar goes on from there, and whether it was.
pub fn work_continuable(meta: &Value) -> (bool, Option<String>) {
    let Some(end) = meta.get("workEnd").and_then(Value::as_object) else { return (false, None) };
    if end.get("status").and_then(Value::as_str) != Some("failed") {
        return (false, None);
    }
    let Some(code) = end.get("errorCode").and_then(Value::as_str) else { return (false, None) };
    let provider = end
        .get("errorParams")
        .and_then(Value::as_object)
        .and_then(|params| params.get("provider"))
        .is_some_and(|provider| !provider.is_null());
    if !code.starts_with("run.provider_") && !(code == "run.our_error" && provider) {
        return (false, None);
    }
    (true, end.get("continuedRunId").and_then(Value::as_str).map(str::to_owned))
}

/// How far along its plan is: the steps done and the total; none without a plan.
pub fn work_plan_progress(plan: &[PlanStep]) -> Option<(i64, i64)> {
    if plan.is_empty() {
        return None;
    }
    Some((plan.iter().filter(|step| step.state == "done").count() as i64, plan.len() as i64))
}

/// The agent's status line on background work: the time leads, so a cut line loses the title's end, never the time.
pub fn work_status_words(status: &WorkStatus, now: i64) -> Words {
    let count = status.count.unwrap_or(1);
    let duration = status.since.map(|since| minutes_of(now - since));
    if count == 1 {
        if let Some(wait) = &status.wait {
            let key = if wait.is_empty() { "work.status.wait".to_owned() } else { format!("work.status.wait.{wait}") };
            return match &status.subject {
                Some(subject) => {
                    let mut values = BTreeMap::new();
                    put(&mut values, "subject", subject);
                    words_with(&format!("{key}Titled"), values)
                }
                None => words(&key),
            };
        }
        if let Some(minutes) = duration {
            let mut values = BTreeMap::new();
            put(&mut values, "minutes", minutes);
            return match &status.subject {
                Some(subject) => {
                    put(&mut values, "subject", subject);
                    words_with("work.status.oneFor", values)
                }
                None => words_with("work.status.oneUntitledFor", values),
            };
        }
        return match &status.subject {
            Some(subject) => {
                let mut values = BTreeMap::new();
                put(&mut values, "subject", subject);
                words_with("work.status.one", values)
            }
            None => words("work.status.oneUntitled"),
        };
    }
    if count == 2 {
        if let (Some(first), Some(second)) = (&status.subject, &status.second) {
            let mut values = BTreeMap::new();
            put(&mut values, "first", first);
            put(&mut values, "second", second);
            return words_with("work.status.two", values);
        }
    }
    let mut values = BTreeMap::new();
    put(&mut values, "count", count);
    match &status.subject {
        Some(subject) => {
            put(&mut values, "subject", subject);
            put(&mut values, "more", count - 1);
            words_with("work.status.many", values)
        }
        None => words_with("work.status.manyUntitled", values),
    }
}

/// The legacy `talker_status` line's wait: parked on a plan or budget, away, queued, or working until its turn.
pub fn talker_wait_words(params: &Value) -> Words {
    match params.get("wait").and_then(Value::as_str) {
        Some("budget") => words("work.statusReplyBudget"),
        Some("plan") => words("work.statusReplyPlan"),
        Some("away") => words("work.statusReplyAway"),
        Some("queued") => words("work.statusReplyQueued"),
        _ if params.get("reads").and_then(Value::as_str) == Some("turn") => words("work.statusReplyTurn"),
        _ => words("work.statusReply"),
    }
}

/// The server's own update of a silent work: "Still working on it (22 min)."
pub fn auto_update_words(params: &Value) -> Words {
    let minutes = params.get("minutes").and_then(Value::as_i64).unwrap_or(0);
    let mut values = BTreeMap::new();
    put(&mut values, "minutes", minutes);
    words_with("work.autoUpdate", values)
}

/// A card's blocked badge: its reason's words; a failure's own words when it has them.
pub fn blocked_words(blocked: Option<&Blocked>) -> Option<Words> {
    let blocked = blocked?;
    if blocked.reason == "failed" {
        return Some(words("work.blocked.failed"));
    }
    let known = ["waiting_approval", "waiting_input", "waiting_computer", "paused"];
    let reason = if known.contains(&blocked.reason.as_str()) { blocked.reason.as_str() } else { "waiting_approval" };
    Some(words(&format!("work.blocked.{reason}")))
}

/// The end posted home for a work that failed or was stopped: its head's key.
pub fn work_end_key(code: &str, has_why: bool, has_name: bool) -> &'static str {
    if code == "work_end_failed" {
        return if has_why { "chat.body.work_end_failedWhy" } else { "chat.body.work_end_failed" };
    }
    if has_name { "chat.body.work_end_canceledBy" } else { "chat.body.work_end_canceled" }
}

fn words_json(words: &Words) -> Value {
    json!({ "key": words.key, "values": words.values, "fallback": words.fallback })
}

fn continuable_json(pair: (bool, Option<String>)) -> Value {
    json!({ "go": pair.0, "continuedRunId": pair.1 })
}

fn line_json(line: &WorkLine) -> Value {
    json!({
        "tone": line.tone.as_str(),
        "key": line.key,
        "values": line.values,
        "update": line.update,
        "question": line.question.as_ref().map(|question| json!({
            "text": question.text,
            "messageId": question.message_id,
        })),
        "taskNumber": line.task_number,
        "stopRunId": line.stop_run_id,
        "resultMessageId": line.result_message_id,
        "resultKey": line.result_key,
        "threadId": line.thread_id,
        "next": line.next.as_ref().map(words_json),
        "pausedUntil": line.paused_until,
    })
}

fn handed_json(line: &HandedLine) -> Value {
    json!({
        "tone": line.tone.as_str(),
        "stateKey": line.state_key,
        "facts": line.facts.iter().map(words_json).collect::<Vec<_>>(),
        "whyKey": line.why_key,
        "stopRunId": line.stop_run_id,
        "resultMessageId": line.result_message_id,
        "question": line.question.as_ref().map(|question| json!({ "text": question.text, "messageId": question.message_id })),
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_700_000_000_000;
    let context = Context {
        me_id: Some("u1".to_owned()),
        agent_name: "Atlas".to_owned(),
        can_stop: true,
        in_updates_thread: false,
    };
    let working = Work {
        status: "working".to_owned(),
        started_at: now - 22 * 60_000,
        requested_by_user_id: Some("u1".to_owned()),
        run_id: Some("r1".to_owned()),
        thread_id: Some("t1".to_owned()),
        last_update: Some("Running the tests".to_owned()),
        next_update_at: Some(now + 9 * 60_000),
        issue: Some(Issue { id: "i1".to_owned(), number: 42 }),
        plan_step: Some("step 3 of 5".to_owned()),
        ..Work::default()
    };
    let asking = Work {
        status: "working".to_owned(),
        state: Some("waiting_input".to_owned()),
        started_at: now - 5 * 60_000,
        requested_by_user_id: Some("u2".to_owned()),
        question: Some(Question {
            text: "**Which branch?**\nThe old one?".to_owned(),
            message_id: Some("m1".to_owned()),
            requested_for_user_id: Some("u1".to_owned()),
        }),
        last_update: Some("Waiting".to_owned()),
        ..Work::default()
    };
    let done = Work {
        status: "done".to_owned(),
        started_at: now - 38 * 60_000,
        finished_at: Some(now),
        result_message_id: Some("m2".to_owned()),
        last_update: Some("Done".to_owned()),
        ..Work::default()
    };
    let failed = Work { status: "failed".to_owned(), error_code: Some("run.no_ai".to_owned()), ..done.clone() };
    let canceled = Work { status: "canceled".to_owned(), canceled_by_name: Some("Ada".to_owned()), ..done.clone() };
    let queued = Work { status: "queued".to_owned(), queue_position: Some(2), started_at: now, ..Work::default() };
    let paused = Work {
        status: "working".to_owned(),
        state: Some("paused".to_owned()),
        paused_until: Some(now + 3_600_000),
        started_at: now,
        ..Work::default()
    };
    let waiting_approval = Work {
        status: "working".to_owned(),
        state: Some("waiting_approval".to_owned()),
        requested_by_user_id: Some("u1".to_owned()),
        started_at: now,
        ..Work::default()
    };
    let line = work_line(&working, &context, now);
    let hand = handed_line(&working, &context, now);
    let hand_done = handed_line(&done, &context, now);
    let rows = handed_rows(&[failed.clone(), failed.clone(), done.clone()]);
    let reports = handed_reports_shown(&[
        ("m2".to_owned(), vec!["m3".to_owned()], false),
        ("m3".to_owned(), vec![], false),
        ("m4".to_owned(), vec!["m4".to_owned()], true),
    ]);
    let status = WorkStatus {
        count: Some(2),
        wait: None,
        subject: Some("Deploy".to_owned()),
        second: Some("Tests".to_owned()),
        since: None,
    };
    let status_many = WorkStatus {
        count: Some(4),
        subject: Some("Deploy".to_owned()),
        since: Some(now - 20 * 60_000),
        ..WorkStatus::default()
    };
    json!({
        "headline": "6 tones · 17 lines",
        "tone": "accent",
        "icon": "hourglass",
        "tones": [
            WorkTone::Working.as_str(),
            WorkTone::Waiting.as_str(),
            WorkTone::Queued.as_str(),
            WorkTone::Done.as_str(),
            WorkTone::Failed.as_str(),
            WorkTone::Stopped.as_str(),
        ],
        "duration": {
            "minutes": work_duration_words(12 * 60_000),
            "hours": work_duration_words(60 * 60_000),
            "hoursMinutes": work_duration_words(80 * 60_000),
        },
        "lines": {
            "working": line_json(&line),
            "asking": line_json(&work_line(&asking, &context, now)),
            "done": line_json(&work_line(&done, &context, now)),
            "failed": line_json(&work_line(&failed, &context, now)),
            "canceled": line_json(&work_line(&canceled, &context, now)),
            "queued": line_json(&work_line(&queued, &context, now)),
            "paused": line_json(&work_line(&paused, &context, now)),
            "approval": line_json(&work_line(&waiting_approval, &context, now)),
        },
        "question": { "text": question_text(&Question { text: "**Which branch?**\nThe old one?".to_owned(), ..Question::default() }) },
        "next": next_update_words(&working, now).as_ref().map(words_json),
        "nextNone": next_update_words(&done, now).as_ref().map(words_json),
        "handed": {
            "working": handed_json(&hand),
            "done": handed_json(&hand_done),
        },
        "rows": rows.iter().map(|row| json!({ "kind": row.kind, "works": row.works, "key": row.key })).collect::<Vec<_>>(),
        "reports": reports,
        "flags": {
            "waits": [work_waits_on_person(Some("waiting_input")), work_waits_on_person(Some("queued"))],
            "over": [work_is_over("done"), work_is_over("working")],
        },
        "continuable": {
            "provider": continuable_json(work_continuable(&json!({ "workEnd": { "status": "failed", "errorCode": "run.provider_error", "errorParams": { "provider": "anthropic" } } }))),
            "continued": continuable_json(work_continuable(&json!({ "workEnd": { "status": "failed", "errorCode": "run.our_error", "errorParams": { "provider": "anthropic" }, "continuedRunId": "r9" } }))),
            "other": continuable_json(work_continuable(&json!({ "workEnd": { "status": "failed", "errorCode": "run.stuck" } }))),
            "none": continuable_json(work_continuable(&json!({}))),
        },
        "plan": {
            "progress": work_plan_progress(&[PlanStep { state: "done".to_owned() }, PlanStep { state: "doing".to_owned() }, PlanStep { state: "done".to_owned() }]).map(|(done, total)| json!({ "done": done, "total": total })),
            "none": work_plan_progress(&[]),
        },
        "status": {
            "two": words_json(&work_status_words(&status, now)),
            "many": words_json(&work_status_words(&status_many, now)),
            "wait": words_json(&work_status_words(&WorkStatus { wait: Some("computer".to_owned()), ..WorkStatus::default() }, now)),
        },
        "talker": {
            "budget": words_json(&talker_wait_words(&json!({ "wait": "budget" }))),
            "turn": words_json(&talker_wait_words(&json!({ "reads": "turn" }))),
        },
        "auto": words_json(&auto_update_words(&json!({ "minutes": 22 }))),
        "blocked": {
            "failed": blocked_words(Some(&Blocked { reason: "failed".to_owned() })).as_ref().map(words_json),
            "paused": blocked_words(Some(&Blocked { reason: "paused".to_owned() })).as_ref().map(words_json),
            "unknown": blocked_words(Some(&Blocked { reason: "x".to_owned() })).as_ref().map(words_json),
            "none": blocked_words(None).as_ref().map(words_json),
        },
        "ends": {
            "failedWhy": work_end_key("work_end_failed", true, false),
            "failed": work_end_key("work_end_failed", false, false),
            "canceledBy": work_end_key("work_end_canceled", false, true),
            "canceled": work_end_key("work_end_canceled", false, false),
        },
        "line": format!("{} · {}", WorkTone::Working.as_str(), line.key),
        "summary": [
            { "key": "working", "value": line.key.to_owned() },
            { "key": "rows", "value": rows.len().to_string() },
            { "key": "reports", "value": reports.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> Context {
        Context {
            me_id: Some("u1".to_owned()),
            agent_name: "Atlas".to_owned(),
            can_stop: true,
            in_updates_thread: false,
        }
    }

    fn work(status: &str) -> Work {
        Work { status: status.to_owned(), started_at: 0, ..Work::default() }
    }

    #[test]
    fn the_durations_and_the_line() {
        // minutes as people say them
        assert_eq!(work_duration_words(12 * 60_000).key, "work.duration.minutes");
        assert_eq!(work_duration_words(12 * 60_000).values.get("count").map(String::as_str), Some("12"));
        assert_eq!(work_duration_words(30_000).values.get("count").map(String::as_str), Some("1"));
        assert_eq!(work_duration_words(60 * 60_000).key, "work.duration.hours");
        let mixed = work_duration_words(80 * 60_000);
        assert_eq!(mixed.key, "work.duration.hoursMinutes");
        assert_eq!(mixed.values.get("h").map(String::as_str), Some("1"));
        assert_eq!(mixed.values.get("m").map(String::as_str), Some("20"));
        // a question as plain text
        assert_eq!(
            question_text(&Question { text: "**Which branch?**\nThe old one?".to_owned(), ..Question::default() }),
            "Which branch? The old one?"
        );
        assert_eq!(question_text(&Question::default()), "");
        // a working line: its update, what it says next and its task
        let now = 1_700_000_000_000;
        let working = Work {
            status: "working".to_owned(),
            started_at: now - 22 * 60_000,
            requested_by_user_id: Some("u1".to_owned()),
            run_id: Some("r1".to_owned()),
            thread_id: Some("t1".to_owned()),
            last_update: Some("Running".to_owned()),
            next_update_at: Some(now + 9 * 60_000),
            issue: Some(Issue { id: "i1".to_owned(), number: 42 }),
            ..Work::default()
        };
        let line = work_line(&working, &context(), now);
        assert_eq!((line.tone, line.key), (WorkTone::Working, "work.line.working"));
        assert_eq!(line.values.get("minutes").map(String::as_str), Some("22"));
        assert_eq!(line.update.as_deref(), Some("Running"));
        assert_eq!(line.task_number, Some(42));
        assert_eq!(line.stop_run_id.as_deref(), Some("r1"));
        assert_eq!(line.thread_id.as_deref(), Some("t1"));
        assert_eq!(line.next.as_ref().map(|next| next.key.as_str()), Some("work.line.next"));
        assert_eq!(line.next.as_ref().and_then(|next| next.values.get("minutes")).map(String::as_str), Some("9"));
        // inside its own thread the last update would repeat
        let in_thread = work_line(&working, &Context { in_updates_thread: true, ..context() }, now);
        assert_eq!(in_thread.update, None);
        // a question replaces the update, as plain text
        let asking = Work {
            status: "working".to_owned(),
            state: Some("waiting_input".to_owned()),
            started_at: now,
            requested_by_user_id: Some("u2".to_owned()),
            question: Some(Question {
                text: "**Which?**\nThis one?".to_owned(),
                message_id: Some("m1".to_owned()),
                requested_for_user_id: Some("u1".to_owned()),
            }),
            ..Work::default()
        };
        let line = work_line(&asking, &context(), now);
        assert_eq!((line.tone, line.key), (WorkTone::Waiting, "work.line.waitingAnswerYou"));
        assert_eq!(line.question.as_ref().map(|question| question.text.as_str()), Some("Which? This one?"));
        assert_eq!(line.update, None);
        let for_other = work_line(&asking, &Context { me_id: Some("u9".to_owned()), ..context() }, now);
        assert_eq!(for_other.key, "work.line.waitingAnswer");
        // done, failed, canceled, queued, paused and approval
        let done = Work {
            status: "done".to_owned(),
            started_at: now - 38 * 60_000,
            finished_at: Some(now),
            result_message_id: Some("m2".to_owned()),
            ..Work::default()
        };
        let line = work_line(&done, &context(), now);
        assert_eq!((line.tone, line.key), (WorkTone::Done, "work.line.done"));
        assert_eq!(line.result_key, Some("work.result"));
        assert_eq!(line.stop_run_id, None);
        assert_eq!(line.update, None);
        assert_eq!(work_line(&work("failed"), &context(), now).result_key, None);
        let failed = Work { result_message_id: Some("m3".to_owned()), ..work("failed") };
        assert_eq!(work_line(&failed, &context(), now).result_key, Some("work.whatHappened"));
        let canceled = Work {
            status: "canceled".to_owned(),
            canceled_by_name: Some("Ada".to_owned()),
            started_at: 0,
            ..Work::default()
        };
        let line = work_line(&canceled, &context(), now);
        assert_eq!((line.tone, line.key), (WorkTone::Stopped, "work.line.canceled"));
        assert_eq!(line.values.get("name").map(String::as_str), Some("Ada"));
        assert_eq!(work_line(&work("canceled"), &context(), now).key, "work.line.canceledAnon");
        let queued = Work { status: "queued".to_owned(), queue_position: Some(2), ..Work::default() };
        let line = work_line(&queued, &context(), now);
        assert_eq!((line.tone, line.key), (WorkTone::Queued, "work.line.queued"));
        assert_eq!(line.values.get("position").map(String::as_str), Some("2"));
        let paused = Work {
            status: "working".to_owned(),
            state: Some("paused".to_owned()),
            paused_until: Some(now + 1_000),
            ..Work::default()
        };
        let line = work_line(&paused, &context(), now);
        assert_eq!((line.tone, line.key), (WorkTone::Waiting, "work.line.pausedUntil"));
        assert_eq!(line.paused_until, Some(now + 1_000));
        let approval = Work {
            status: "working".to_owned(),
            state: Some("waiting_approval".to_owned()),
            requested_by_user_id: Some("u1".to_owned()),
            ..Work::default()
        };
        assert_eq!(work_line(&approval, &context(), now).key, "work.line.waitingApprovalYou");
        let theirs = Work { requested_by_user_id: Some("u2".to_owned()), ..approval.clone() };
        assert_eq!(work_line(&theirs, &context(), now).key, "work.line.waitingApproval");
        // no stop for who may not, nor once over
        let no_stop = work_line(&working, &Context { can_stop: false, ..context() }, now);
        assert_eq!(no_stop.stop_run_id, None);
        // when it says more
        assert_eq!(next_update_words(&work("working"), now), None);
        let soon = Work { next_update_at: Some(now + 30_000), ..working.clone() };
        assert_eq!(next_update_words(&soon, now).map(|words| words.key), Some("work.line.nextSoon".to_owned()));
    }

    #[test]
    fn the_handed_lines_and_the_rest() {
        let now = 1_700_000_000_000;
        let context = context();
        let done =
            Work { status: "done".to_owned(), started_at: now - 5 * 60_000, finished_at: Some(now), ..Work::default() };
        let hand = handed_line(&done, &context, now);
        assert_eq!((hand.tone, hand.state_key), (WorkTone::Done, "work.handed.ready"));
        assert_eq!(hand.facts.first().map(|fact| fact.key.as_str()), Some("work.duration.minutes"));
        let failed = Work { status: "failed".to_owned(), error_code: Some("run.no_ai".to_owned()), ..done.clone() };
        assert_eq!(handed_line(&failed, &context, now).why_key, Some("work.handed.noAi"));
        let canceled = Work { status: "canceled".to_owned(), ..done.clone() };
        assert_eq!(handed_line(&canceled, &context, now).state_key, "work.handed.stopped");
        let queued = Work { status: "queued".to_owned(), ..Work::default() };
        assert_eq!(handed_line(&queued, &context, now).state_key, "work.handed.queued");
        let waiting = Work {
            status: "working".to_owned(),
            state: Some("waiting_input".to_owned()),
            requested_by_user_id: Some("u2".to_owned()),
            ..Work::default()
        };
        assert_eq!(handed_line(&waiting, &context, now).state_key, "work.handed.waiting");
        let mine = Work { requested_by_user_id: Some("u1".to_owned()), ..waiting.clone() };
        assert_eq!(handed_line(&mine, &context, now).state_key, "work.handed.waitingYou");
        let stepping = Work {
            status: "working".to_owned(),
            plan_step: Some("step 3 of 5".to_owned()),
            started_at: now - 120_000,
            ..Work::default()
        };
        let hand = handed_line(&stepping, &context, now);
        assert_eq!(hand.state_key, "work.handed.working");
        assert_eq!(hand.facts.len(), 2);
        assert_eq!(hand.facts[0].key, "work.handed.step");
        // a reply's hand-off lines: two failures for one reason are one line
        let rows = handed_rows(&[failed.clone(), done.clone(), failed.clone()]);
        assert_eq!(rows.len(), 2);
        assert_eq!((rows[0].kind, rows[0].works.clone()), ("failed", vec![0, 2]));
        assert_eq!((rows[1].kind, rows[1].works.clone()), ("one", vec![1]));
        let alone = handed_rows(&[failed.clone()]);
        assert_eq!(alone[0].kind, "one");
        // the ends posted home that a row already says
        let shown = handed_reports_shown(&[
            ("m1".to_owned(), vec!["m2".to_owned()], false),
            ("m2".to_owned(), vec![], false),
            ("m3".to_owned(), vec!["m3".to_owned()], true),
        ]);
        assert_eq!(shown, ["m2"]);
        assert!(handed_reports_shown(&[]).is_empty());
        // waits and ends
        assert!(work_waits_on_person(Some("waiting_input")));
        assert!(work_waits_on_person(Some("waiting_approval")));
        assert!(!work_waits_on_person(Some("queued")));
        assert!(work_is_over("done"));
        assert!(work_is_over("canceled"));
        assert!(!work_is_over("working"));
        // a failed end that can be continued from
        let provider = json!({ "workEnd": { "status": "failed", "errorCode": "run.provider_error", "errorParams": { "provider": "anthropic" } } });
        assert_eq!(work_continuable(&provider), (true, None));
        let continued =
            json!({ "workEnd": { "status": "failed", "errorCode": "run.provider_error", "continuedRunId": "r9" } });
        assert_eq!(work_continuable(&continued), (true, Some("r9".to_owned())));
        assert_eq!(
            work_continuable(&json!({ "workEnd": { "status": "failed", "errorCode": "run.stuck" } })),
            (false, None)
        );
        assert_eq!(work_continuable(&json!({})), (false, None));
        // how far its plan is, and the status line
        let plan = [PlanStep { state: "done".to_owned() }, PlanStep { state: "doing".to_owned() }];
        assert_eq!(work_plan_progress(&plan), Some((1, 2)));
        assert_eq!(work_plan_progress(&[]), None);
        let status = WorkStatus {
            count: Some(2),
            subject: Some("A".to_owned()),
            second: Some("B".to_owned()),
            ..WorkStatus::default()
        };
        assert_eq!(work_status_words(&status, now).key, "work.status.two");
        let one = WorkStatus { subject: Some("A".to_owned()), since: Some(now - 20 * 60_000), ..WorkStatus::default() };
        let words = work_status_words(&one, now);
        assert_eq!(words.key, "work.status.oneFor");
        assert_eq!(words.values.get("minutes").map(String::as_str), Some("20"));
        assert_eq!(work_status_words(&WorkStatus::default(), now).key, "work.status.oneUntitled");
        let wait =
            WorkStatus { wait: Some("computer".to_owned()), subject: Some("A".to_owned()), ..WorkStatus::default() };
        assert_eq!(work_status_words(&wait, now).key, "work.status.wait.computerTitled");
        // legacy waits, the server's own update and a blocked card
        assert_eq!(talker_wait_words(&json!({ "wait": "budget" })).key, "work.statusReplyBudget");
        assert_eq!(talker_wait_words(&json!({ "reads": "turn" })).key, "work.statusReplyTurn");
        assert_eq!(talker_wait_words(&json!({})).key, "work.statusReply");
        assert_eq!(auto_update_words(&json!({ "minutes": 22 })).values.get("minutes").map(String::as_str), Some("22"));
        assert_eq!(
            blocked_words(Some(&Blocked { reason: "failed".to_owned() })).map(|words| words.key),
            Some("work.blocked.failed".to_owned())
        );
        assert_eq!(
            blocked_words(Some(&Blocked { reason: "paused".to_owned() })).map(|words| words.key),
            Some("work.blocked.paused".to_owned())
        );
        assert_eq!(
            blocked_words(Some(&Blocked { reason: "x".to_owned() })).map(|words| words.key),
            Some("work.blocked.waiting_approval".to_owned())
        );
        assert_eq!(blocked_words(None), None);
        assert_eq!(work_end_key("work_end_failed", true, false), "chat.body.work_end_failedWhy");
        assert_eq!(work_end_key("work_end_failed", false, false), "chat.body.work_end_failed");
        assert_eq!(work_end_key("work_end_canceled", false, true), "chat.body.work_end_canceledBy");
        assert_eq!(work_end_key("work_end_canceled", false, false), "chat.body.work_end_canceled");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["tones"].as_array().unwrap().len(), 6);
        assert_eq!(state["duration"]["minutes"]["key"], "work.duration.minutes");
        assert_eq!(state["duration"]["hours"]["key"], "work.duration.hours");
        assert_eq!(state["duration"]["hoursMinutes"]["key"], "work.duration.hoursMinutes");
        assert_eq!(state["lines"]["working"]["tone"], "working");
        assert_eq!(state["lines"]["working"]["values"]["minutes"], "22");
        assert_eq!(state["lines"]["working"]["taskNumber"], 42);
        assert_eq!(state["lines"]["working"]["next"]["key"], "work.line.next");
        assert_eq!(state["lines"]["asking"]["question"]["text"], "Which branch? The old one?");
        assert_eq!(state["lines"]["done"]["tone"], "done");
        assert_eq!(state["lines"]["done"]["resultKey"], "work.result");
        assert_eq!(state["lines"]["failed"]["tone"], "failed");
        assert_eq!(state["lines"]["canceled"]["values"]["name"], "Ada");
        assert_eq!(state["lines"]["queued"]["tone"], "queued");
        assert_eq!(state["lines"]["paused"]["pausedUntil"], 1_700_003_600_000_i64);
        assert_eq!(state["lines"]["approval"]["key"], "work.line.waitingApprovalYou");
        assert_eq!(state["question"]["text"], "Which branch? The old one?");
        assert_eq!(state["next"]["key"], "work.line.next");
        assert_eq!(state["nextNone"], null);
        assert_eq!(state["handed"]["working"]["stateKey"], "work.handed.working");
        assert_eq!(state["handed"]["working"]["facts"].as_array().unwrap().len(), 2);
        assert_eq!(state["handed"]["done"]["stateKey"], "work.handed.ready");
        assert_eq!(state["rows"].as_array().unwrap().len(), 2);
        assert_eq!(state["rows"][0]["kind"], "failed");
        assert_eq!(state["reports"], json!(["m2"]));
        assert_eq!(state["flags"]["waits"], json!([true, false]));
        assert_eq!(state["flags"]["over"], json!([true, false]));
        assert_eq!(state["continuable"]["provider"]["go"], true);
        assert_eq!(state["continuable"]["provider"]["continuedRunId"], null);
        assert_eq!(state["continuable"]["continued"]["continuedRunId"], "r9");
        assert_eq!(state["continuable"]["other"]["go"], false);
        assert_eq!(state["plan"]["progress"]["done"], 2);
        assert_eq!(state["plan"]["progress"]["total"], 3);
        assert_eq!(state["plan"]["none"], null);
        assert_eq!(state["status"]["two"]["key"], "work.status.two");
        assert_eq!(state["status"]["many"]["key"], "work.status.many");
        assert_eq!(state["status"]["wait"]["key"], "work.status.wait.computer");
        assert_eq!(state["talker"]["budget"]["key"], "work.statusReplyBudget");
        assert_eq!(state["auto"]["key"], "work.autoUpdate");
        assert_eq!(state["blocked"]["paused"]["key"], "work.blocked.paused");
        assert_eq!(state["blocked"]["none"], null);
        assert_eq!(state["ends"]["canceledBy"], "chat.body.work_end_canceledBy");
        assert_eq!(state["line"], "working · work.line.working");
        assert_eq!(state["summary"][0]["key"], "working");
    }
}
