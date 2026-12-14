#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/agent-work.ts` (Apache 2.0): an agent's work in the lists, the profile
//! card and a thread's chip, the same on every app: one state model (blue at work, amber when it waits on you, quiet
//! otherwise), one set of words, one clock.
//!
//! The tone a state draws in; an agent's work as this app knows it now (the list's, or before its next read a run this app
//! hears at work); what a hand-off waits on the viewer for; how long a state has held (nothing in its first minute); a
//! list's line (its status key, a shorter form, where it works, the time and the tone) and the same as one string; the
//! profile card's second part; a name's grammatical gender; a thread's chip's state, words and tone; and a return: when it
//! comes (`at`, `today`, `tomorrow`), its short clock, the returns a conversation's bar holds, the faces it opens with, and
//! its sentence's key.
//!
//! Words are translation keys (clients render them in the person's language), with the name, channel and day the sentence
//! needs beside them. Reuses `bdots_localfmt` for the locale's decimal sign, calendar days and ISO stamps; `formatLineTime`
//! comes from `lib/format.ts` and `isFeminineName` from `@agenteschat/i18n` (both Apache 2.0). Times are epoch
//! milliseconds, already parsed. Only `botInsights` uses this.

use serde_json::{Value, json};

use crate::bdots_localfmt::{days_between, format_decimal, ms_to_iso};

/// Lists and chips show no time in a state's first minute, then tick once a minute.
pub const WORK_TICK_MS: i64 = 60_000;

/// More than this far ahead, a return's words say its day: they never turn at midnight.
pub const RETURN_DAY_AFTER_MS: i64 = 12 * 3_600_000;

/// The faces a return bar opens with: one per agent, three at most.
pub const RETURNS_SHOWN: usize = 3;

/// Starter names that are feminine without ending in "a".
const FEMININE: [&str; 2] = ["iris", "gabi"];

/// The tone a state draws in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkTone {
    Working,
    You,
    #[default]
    Neutral,
}

impl WorkTone {
    /// The word the tone is drawn by.
    pub fn as_str(self) -> &'static str {
        match self {
            WorkTone::Working => "working",
            WorkTone::You => "you",
            WorkTone::Neutral => "neutral",
        }
    }
}

/// An agent's work state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkState {
    You,
    #[default]
    Working,
    Approval,
    Answer,
    Computer,
    Outage,
    Queued,
    Later,
}

impl WorkState {
    /// The word the state is stored and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            WorkState::You => "you",
            WorkState::Working => "working",
            WorkState::Approval => "approval",
            WorkState::Answer => "answer",
            WorkState::Computer => "computer",
            WorkState::Outage => "outage",
            WorkState::Queued => "queued",
            WorkState::Later => "later",
        }
    }

    /// A state read from its word.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "you" => Some(WorkState::You),
            "working" => Some(WorkState::Working),
            "approval" => Some(WorkState::Approval),
            "answer" => Some(WorkState::Answer),
            "computer" => Some(WorkState::Computer),
            "outage" => Some(WorkState::Outage),
            "queued" => Some(WorkState::Queued),
            "later" => Some(WorkState::Later),
            _ => None,
        }
    }
}

/// An agent's work as the list or a run knows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentWork {
    pub state: WorkState,
    /// With `you`: on what ("approval" or "answer").
    pub ask: Option<&'static str>,
    /// Working: since the hand-off, else since it started; waiting: since the wait began.
    pub since: Option<i64>,
    pub run_id: String,
    pub channel_id: Option<String>,
    /// `channel`, `dm`, `task`, `file`, `code` or none.
    pub channel_kind: Option<String>,
    pub channel_name: Option<String>,
    pub thread_id: Option<String>,
    pub message_id: Option<String>,
    pub for_agent_id: Option<String>,
    /// A routine's work: no conversation holds it.
    pub routine: bool,
    /// Its conversation is one you don't read: nowhere to open.
    pub private: bool,
    /// How many runs it has on.
    pub count: i64,
    /// With `later`: when it comes back.
    pub at: Option<i64>,
}

/// A run this app hears at work, before the list's next read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Live {
    pub channel_id: String,
    pub thread_id: Option<String>,
    pub since: Option<i64>,
}

/// The names a list's line needs beyond the work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Names<'a> {
    /// An agent's name by id (the one it works for).
    pub agents: &'a [(&'a str, &'a str)],
    /// A channel's name by id, when the work doesn't carry it.
    pub channels: &'a [(&'a str, &'a str)],
    /// The conversation the list is about: its own work there reads "here".
    pub here: Option<&'a str>,
}

/// A line's place, a profile's second part, or a return's time: a key, its name or channel, and the day.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Note {
    pub key: &'static str,
    pub channel: Option<String>,
    pub name: Option<String>,
    /// `female` where the person's language writes one.
    pub context: Option<&'static str>,
    pub at: Option<i64>,
}

/// A list's line: its status, a shorter form, where the work is, the time and the tone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkLine {
    /// The status key: "agentWork.working", "agentWork.you", "chat.consultPair.waitingApproval", "followUps…".
    pub text: &'static str,
    pub short: &'static str,
    /// "22 min"; none in the first minute.
    pub time: Option<String>,
    pub tone: WorkTone,
    /// Where it works or for whom: the row's title and the profile say it, never the status.
    pub place: Option<Note>,
    /// A return's time, for the "later" words.
    pub at: Option<i64>,
}

/// What a thread's chip says, one state at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadWorkState {
    NeedsYou,
    Working,
    Approval,
    Input,
    Computer,
    Queued,
    Later,
}

impl ThreadWorkState {
    /// The word the chip's state is stored and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            ThreadWorkState::NeedsYou => "needsYou",
            ThreadWorkState::Working => "working",
            ThreadWorkState::Approval => "approval",
            ThreadWorkState::Input => "input",
            ThreadWorkState::Computer => "computer",
            ThreadWorkState::Queued => "queued",
            ThreadWorkState::Later => "later",
        }
    }

    /// A chip's state read from a thread wait's word.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "needsYou" => Some(ThreadWorkState::NeedsYou),
            "working" => Some(ThreadWorkState::Working),
            "approval" => Some(ThreadWorkState::Approval),
            "input" => Some(ThreadWorkState::Input),
            "computer" => Some(ThreadWorkState::Computer),
            "queued" => Some(ThreadWorkState::Queued),
            "later" => Some(ThreadWorkState::Later),
            _ => None,
        }
    }
}

/// A return an agent set, still to come.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Return {
    pub agent_id: String,
    /// None: the conversation's main timeline.
    pub thread_id: Option<String>,
    pub at: i64,
    /// Its wake found what the agent asked there unanswered, and it waits for the answer.
    pub held: bool,
}

/// The tone a state draws in.
pub fn work_tone(state: WorkState) -> WorkTone {
    match state {
        WorkState::You => WorkTone::You,
        WorkState::Working => WorkTone::Working,
        _ => WorkTone::Neutral,
    }
}

/// An agent's work as this app knows it now: the list's, or before its next read a run this app hears at work. Waiting
/// on you stays.
pub fn agent_work(status: Option<&AgentWork>, live: Option<&Live>, now: i64) -> Option<AgentWork> {
    let work = status.cloned();
    let Some(live) = live else { return work };
    if work.as_ref().is_some_and(|work| matches!(work.state, WorkState::You | WorkState::Working)) {
        return work;
    }
    Some(AgentWork {
        state: WorkState::Working,
        ask: None,
        since: Some(live.since.unwrap_or(now)),
        run_id: work.as_ref().map(|work| work.run_id.clone()).unwrap_or_default(),
        channel_id: Some(live.channel_id.clone()),
        channel_kind: None,
        channel_name: None,
        thread_id: live.thread_id.clone(),
        message_id: None,
        for_agent_id: None,
        routine: false,
        private: false,
        count: work.as_ref().map_or(1, |work| work.count.max(1)),
        at: None,
    })
}

/// What a hand-off's run waits on the viewer for, only when the work is that run.
pub fn handoff_ask<'a>(work: Option<&'a AgentWork>, run_id: Option<&str>) -> Option<&'a str> {
    let work = work.filter(|work| work.state == WorkState::You)?;
    let run_id = run_id?;
    if work.run_id != run_id { None } else { work.ask }
}

/// How long a state has held, as lists say it ("22 min", "1,5 h"); none in its first minute.
pub fn work_time(locale: &str, since: Option<i64>, now: i64) -> Option<String> {
    let since = since?;
    let elapsed = now - since;
    if elapsed < WORK_TICK_MS {
        return None;
    }
    Some(format_line_time(locale, elapsed))
}

/// A list's line, or none with no work: a status, never a place, so every row reads the same way.
pub fn work_line(locale: &str, work: Option<&AgentWork>, names: &Names, now: i64) -> Option<WorkLine> {
    let work = work?;
    let time = work_time(locale, work.since, now);
    let tone = work_tone(work.state);
    match work.state {
        WorkState::You => {
            Some(WorkLine { text: "agentWork.you", short: "agentWork.waiting", time, tone, place: None, at: None })
        }
        WorkState::Working => {
            let place = work_place(work, names);
            let shown = place.key != "agentWork.working" || place.channel.is_some();
            Some(WorkLine {
                text: "agentWork.working",
                short: "agentWork.working",
                time,
                tone,
                place: shown.then_some(place),
                at: None,
            })
        }
        WorkState::Queued => {
            Some(WorkLine { text: "agentWork.queued", short: "agentWork.queued", time, tone, place: None, at: None })
        }
        // A return says when, never for how long.
        WorkState::Later => Some(WorkLine {
            text: "agentWork.later",
            short: "agentWork.laterShort",
            time: None,
            tone,
            place: None,
            at: Some(work.at.or(work.since).unwrap_or(now)),
        }),
        other => {
            Some(WorkLine { text: wait_word(other), short: "agentWork.waiting", time, tone, place: None, at: None })
        }
    }
}

/// The line as one string: "agentWork.working · 22 min".
pub fn work_line_text(line: &WorkLine) -> String {
    match &line.time {
        Some(time) => format!("{} · {time}", line.text),
        None => line.text.to_owned(),
    }
}

/// The profile card's second part: whom it helps or where it works, what it waits on you for, when it comes back, or none.
pub fn work_detail(work: Option<&AgentWork>, names: &Names, now: i64) -> Option<Note> {
    let work = work?;
    if work.state == WorkState::You {
        let key = if work.ask == Some("approval") { "agentWork.yourApproval" } else { "agentWork.yourAnswer" };
        return Some(Note { key, ..Note::default() });
    }
    if work.state == WorkState::Later {
        return Some(Note {
            key: "agentWork.later",
            at: Some(work.at.or(work.since).unwrap_or(now)),
            ..Note::default()
        });
    }
    // A private conversation: the card's line already says so.
    if work.state != WorkState::Working || work.private {
        return None;
    }
    let place = work_place(work, names);
    if place.key == "agentWork.working" && place.channel.is_none() { None } else { Some(place) }
}

/// A name's grammatical gender: names ending in "a" are feminine, and the starters that aren't.
pub fn is_feminine_name(name: &str) -> bool {
    let plain = fold_latin(&name.trim().to_lowercase());
    plain.ends_with('a') || FEMININE.contains(&plain.as_str())
}

/// What a thread's chip says: what waits on you, then work, then what the work waits on, then a return still to come.
pub fn thread_work_state(
    needs_you: bool,
    working: bool,
    wait: Option<&str>,
    later_at: Option<i64>,
    live: bool,
) -> Option<ThreadWorkState> {
    if needs_you {
        return Some(ThreadWorkState::NeedsYou);
    }
    if live || (working && wait.is_none()) {
        return Some(ThreadWorkState::Working);
    }
    if let Some(wait) = wait {
        return ThreadWorkState::parse(wait);
    }
    if working {
        return Some(ThreadWorkState::Working);
    }
    if later_at.is_some() {
        return Some(ThreadWorkState::Later);
    }
    None
}

/// The chip's words for a state.
pub fn thread_work_word_key(state: ThreadWorkState) -> &'static str {
    match state {
        ThreadWorkState::NeedsYou => "threads.status.needsYou",
        ThreadWorkState::Working => "threads.status.working",
        ThreadWorkState::Approval => "threads.status.approval",
        ThreadWorkState::Input => "threads.status.input",
        ThreadWorkState::Computer => "threads.status.computer",
        ThreadWorkState::Queued => "threads.status.queued",
        ThreadWorkState::Later => "threads.status.later",
    }
}

/// The chip's tone.
pub fn thread_work_tone(state: ThreadWorkState) -> WorkTone {
    match state {
        ThreadWorkState::NeedsYou => WorkTone::You,
        ThreadWorkState::Working => WorkTone::Working,
        _ => WorkTone::Neutral,
    }
}

/// When a return comes: "at" its time, or more than 12 h away with its day ("today" or "tomorrow").
pub fn return_when_key(at: i64, now: i64, label: bool) -> &'static str {
    if at - now <= RETURN_DAY_AFTER_MS {
        return if label { "followUps.whenLabel.at" } else { "followUps.when.at" };
    }
    let today = days_between(&ms_to_iso(at), &ms_to_iso(now)) == 0;
    match (label, today) {
        (false, true) => "followUps.when.today",
        (false, false) => "followUps.when.tomorrow",
        (true, true) => "followUps.whenLabel.today",
        (true, false) => "followUps.whenLabel.tomorrow",
    }
}

/// A return's time where room is short: the time itself (none), or the key for "today at" or "tomorrow at".
pub fn return_clock_key(at: i64, now: i64) -> Option<&'static str> {
    if at - now <= RETURN_DAY_AFTER_MS {
        return None;
    }
    Some(if days_between(&ms_to_iso(at), &ms_to_iso(now)) == 0 { "format.todayAt" } else { "format.tomorrowAt" })
}

/// The returns a conversation's bar holds: a thread's own, or the main timeline's.
pub fn returns_here(all: &[Return], thread_id: Option<&str>) -> Vec<Return> {
    all.iter().filter(|item| item.thread_id.as_deref() == thread_id).cloned().collect()
}

/// The faces the bar opens with: one per agent, the soonest return's first, three at most.
pub fn return_faces(returns: &[Return]) -> Vec<String> {
    let mut faces: Vec<String> = Vec::new();
    for item in returns {
        if !faces.contains(&item.agent_id) {
            faces.push(item.agent_id.clone());
        }
    }
    faces.truncate(RETURNS_SHOWN);
    faces
}

/// The bar's sentence for the soonest return: held on an answer, the short form, or its time.
pub fn return_sentence_key(item: &Return, can_answer: bool, short: bool) -> &'static str {
    if item.held {
        return if can_answer { "followUps.bar.heldYou" } else { "followUps.bar.held" };
    }
    if short { "followUps.bar.short" } else { "followUps.bar.at" }
}

/// A neutral wait's key in a list's words.
fn wait_word(state: WorkState) -> &'static str {
    match state {
        WorkState::Approval => "chat.consultPair.waitingApproval",
        WorkState::Answer => "chat.consultPair.waitingInput",
        WorkState::Computer => "chat.consultPair.waitingComputer",
        WorkState::Outage => "chat.consultPair.waitingProvider",
        _ => "agentWork.waiting",
    }
}

/// Where its work is, in a list's line: "helping Ada", "#sales", "here", "in a routine", "in a private conversation".
fn work_place(work: &AgentWork, names: &Names) -> Note {
    if work.routine {
        return Note { key: "agentWork.routine", ..Note::default() };
    }
    if work.private {
        return Note { key: "agentWork.private", ..Note::default() };
    }
    if let Some(name) = work.for_agent_id.as_deref().and_then(|id| lookup(names.agents, id)) {
        let context = is_feminine_name(&name).then_some("female");
        return Note { key: "chat.consultPanel.helping", name: Some(name), context, ..Note::default() };
    }
    if let (Some(channel), Some(here)) = (work.channel_id.as_deref(), names.here) {
        if channel == here {
            return Note { key: "agentWork.here", ..Note::default() };
        }
    }
    let channel = if work.channel_kind.as_deref().is_none_or(|kind| kind == "channel") {
        work.channel_name.clone().or_else(|| work.channel_id.as_deref().and_then(|id| lookup(names.channels, id)))
    } else {
        None
    };
    match channel {
        Some(channel) => Note { channel: Some(format!("#{channel}")), ..Note::default() },
        None => Note { key: "agentWork.working", ..Note::default() },
    }
}

fn lookup(pairs: &[(&str, &str)], id: &str) -> Option<String> {
    pairs.iter().find(|(known, _)| *known == id).map(|(_, name)| (*name).to_owned())
}

/// How long something took, as a list says it: ms, seconds, minutes or hours with the locale's decimal sign.
fn format_line_time(locale: &str, ms: i64) -> String {
    if ms < 1_000 {
        return format!("{} ms", (ms as f64).round().max(1.0) as i64);
    }
    if ms < 60_000 {
        return format!("{} s", format_decimal(locale, round_to(ms as f64 / 1_000.0, 1)));
    }
    if ms < 3_600_000 {
        return format!("{} min", (ms as f64 / 60_000.0).round() as i64);
    }
    let digits = if ms < 36_000_000 { 1 } else { 0 };
    format!("{} h", format_decimal(locale, round_to(ms as f64 / 3_600_000.0, digits)))
}

/// A value rounded to some fraction digits (numberFormat's maximumFractionDigits).
fn round_to(value: f64, digits: u32) -> f64 {
    let factor = 10f64.powi(digits as i32);
    (value * factor).round() / factor
}

/// The same letters without their accents, enough for the names' gender.
fn fold_latin(text: &str) -> String {
    text.chars()
        .map(|ch| match ch {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

fn note_json(note: &Note) -> Value {
    json!({
        "key": note.key,
        "channel": note.channel,
        "name": note.name,
        "context": note.context,
        "at": note.at,
    })
}

fn line_json(line: &WorkLine) -> Value {
    json!({
        "text": line.text,
        "short": line.short,
        "time": line.time,
        "tone": line.tone.as_str(),
        "place": line.place.as_ref().map(note_json),
        "at": line.at,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_700_000_000_000;
    // 2023-11-14T00:30Z, for a return more than 12 h away that still falls today.
    let early = 1_699_921_800_000;
    let names = Names { agents: &[("a1", "Ada")], channels: &[("c1", "vendas")], here: Some("c1") };
    let working = AgentWork {
        state: WorkState::Working,
        since: Some(now - 22 * 60_000),
        run_id: "r1".to_owned(),
        channel_id: Some("c1".to_owned()),
        channel_kind: Some("channel".to_owned()),
        ..AgentWork::default()
    };
    let elsewhere = AgentWork { channel_id: Some("c2".to_owned()), ..working.clone() };
    let handing = AgentWork { for_agent_id: Some("a1".to_owned()), ..working.clone() };
    let routine = AgentWork { routine: true, ..working.clone() };
    let private = AgentWork { private: true, ..working.clone() };
    let you = AgentWork {
        state: WorkState::You,
        ask: Some("approval"),
        since: Some(now - 40 * 60_000),
        run_id: "r1".to_owned(),
        ..AgentWork::default()
    };
    let queued = AgentWork { state: WorkState::Queued, since: Some(now - 90_000), ..AgentWork::default() };
    let outage = AgentWork { state: WorkState::Outage, since: Some(now - 5 * 60_000), ..AgentWork::default() };
    let later = AgentWork {
        state: WorkState::Later,
        since: Some(now - 60_000),
        at: Some(now + 14 * 3_600_000),
        ..AgentWork::default()
    };
    let live = Live { channel_id: "c1".to_owned(), thread_id: Some("t1".to_owned()), since: Some(now - 10_000) };
    let live_work = agent_work(None, Some(&live), now);
    let returns = vec![
        Return { agent_id: "a1".to_owned(), thread_id: Some("t1".to_owned()), at: now + 14 * 3_600_000, held: false },
        Return { agent_id: "a2".to_owned(), thread_id: Some("t1".to_owned()), at: now + 15 * 3_600_000, held: true },
        Return { agent_id: "a1".to_owned(), thread_id: None, at: now + 16 * 3_600_000, held: false },
        Return { agent_id: "a3".to_owned(), thread_id: Some("t1".to_owned()), at: now + 17 * 3_600_000, held: false },
        Return { agent_id: "a4".to_owned(), thread_id: Some("t1".to_owned()), at: now + 18 * 3_600_000, held: false },
    ];
    let far = now + 14 * 3_600_000;
    let near = now + 3_600_000;
    let today_at = early + 14 * 3_600_000;
    let working_line = work_line("pt-BR", Some(&working), &names, now).unwrap_or_default();
    json!({
        "headline": format!("{} states · {} tones", 8, 3),
        "tone": "accent",
        "icon": "person.wave.2",
        "tickMs": WORK_TICK_MS,
        "returnDayAfterMs": RETURN_DAY_AFTER_MS,
        "returnsShown": RETURNS_SHOWN,
        "tones": { "working": WorkTone::Working.as_str(), "you": WorkTone::You.as_str(), "neutral": WorkTone::Neutral.as_str() },
        "states": [
            WorkState::You.as_str(),
            WorkState::Working.as_str(),
            WorkState::Approval.as_str(),
            WorkState::Answer.as_str(),
            WorkState::Computer.as_str(),
            WorkState::Outage.as_str(),
            WorkState::Queued.as_str(),
            WorkState::Later.as_str(),
        ],
        "line": {
            "working": line_json(&working_line),
            "elsewhere": work_line("pt-BR", Some(&elsewhere), &names, now).as_ref().map(line_json),
            "you": work_line("pt-BR", Some(&you), &names, now).as_ref().map(line_json),
            "queued": work_line("pt-BR", Some(&queued), &names, now).as_ref().map(line_json),
            "later": work_line("pt-BR", Some(&later), &names, now).as_ref().map(line_json),
            "outage": work_line("pt-BR", Some(&outage), &names, now).as_ref().map(line_json),
            "handing": work_line("pt-BR", Some(&handing), &names, now).as_ref().map(line_json),
            "routine": work_line("pt-BR", Some(&routine), &names, now).as_ref().map(line_json),
            "private": work_line("pt-BR", Some(&private), &names, now).as_ref().map(line_json),
            "none": work_line("pt-BR", None, &names, now).as_ref().map(line_json),
        },
        "times": {
            "minutes": work_time("pt-BR", Some(now - 22 * 60_000), now),
            "hours": work_time("pt-BR", Some(now - 5_400_000), now),
            "long": work_time("pt-BR", Some(now - 12 * 3_600_000), now),
            "fresh": work_time("pt-BR", Some(now - 30_000), now),
        },
        "text": work_line_text(&working_line),
        "detail": {
            "approval": work_detail(Some(&you), &names, now).as_ref().map(note_json),
            "answer": work_detail(Some(&AgentWork { ask: Some("answer"), ..you.clone() }), &names, now).as_ref().map(note_json),
            "later": work_detail(Some(&later), &names, now).as_ref().map(note_json),
            "routine": work_detail(Some(&routine), &names, now).as_ref().map(note_json),
            "private": work_detail(Some(&private), &names, now).as_ref().map(note_json),
            "queued": work_detail(Some(&queued), &names, now).as_ref().map(note_json),
        },
        "handoff": {
            "same": handoff_ask(Some(&you), Some("r1")),
            "other": handoff_ask(Some(&you), Some("r2")),
            "working": handoff_ask(Some(&working), Some("r1")),
            "none": handoff_ask(None, Some("r1")),
        },
        "live": live_work.map(|work| json!({ "state": work.state.as_str(), "channel": work.channel_id, "count": work.count })),
        "grammar": {
            "ada": is_feminine_name("Ada"),
            "theo": is_feminine_name("Theo"),
            "iris": is_feminine_name("Íris"),
            "beatriz": is_feminine_name("Beatriz"),
        },
        "thread": {
            "needsYou": thread_work_state(true, true, Some("approval"), Some(far), false).map(ThreadWorkState::as_str),
            "working": thread_work_state(false, true, None, None, false).map(ThreadWorkState::as_str),
            "waiting": thread_work_state(false, true, Some("approval"), None, false).map(ThreadWorkState::as_str),
            "live": thread_work_state(false, false, None, None, true).map(ThreadWorkState::as_str),
            "later": thread_work_state(false, false, None, Some(far), false).map(ThreadWorkState::as_str),
            "none": thread_work_state(false, false, None, None, false).map(ThreadWorkState::as_str),
            "word": thread_work_word_key(ThreadWorkState::Later),
            "tone": thread_work_tone(ThreadWorkState::NeedsYou).as_str(),
        },
        "returns": {
            "here": returns_here(&returns, Some("t1")).len(),
            "other": returns_here(&returns, None).len(),
            "faces": return_faces(&returns),
            "when": return_when_key(far, now, false),
            "whenLabel": return_when_key(far, now, true),
            "near": return_when_key(near, now, false),
            "today": return_when_key(today_at, early, false),
            "clock": return_clock_key(far, now),
            "clockNear": return_clock_key(near, now),
            "todayClock": return_clock_key(today_at, early),
            "held": return_sentence_key(&returns[1], true, false),
            "heldElse": return_sentence_key(&returns[1], false, false),
            "short": return_sentence_key(&returns[0], true, true),
            "at": return_sentence_key(&returns[0], true, false),
        },
        "lineText": format!("{} states · {} returns", 8, returns.len()),
        "summary": [
            { "key": "states", "value": "8" },
            { "key": "tones", "value": "3" },
            { "key": "returns", "value": returns.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names() -> Names<'static> {
        Names { agents: &[("a1", "Ada")], channels: &[("c1", "vendas")], here: Some("c1") }
    }

    fn working(since: i64) -> AgentWork {
        AgentWork {
            state: WorkState::Working,
            since: Some(since),
            run_id: "r1".to_owned(),
            channel_id: Some("c1".to_owned()),
            channel_kind: Some("channel".to_owned()),
            ..AgentWork::default()
        }
    }

    #[test]
    fn the_tones_and_the_clock() {
        assert_eq!(work_tone(WorkState::Working), WorkTone::Working);
        assert_eq!(work_tone(WorkState::You), WorkTone::You);
        assert_eq!(work_tone(WorkState::Approval), WorkTone::Neutral);
        assert_eq!(work_tone(WorkState::Later), WorkTone::Neutral);
        assert_eq!(WorkTone::Neutral.as_str(), "neutral");
        assert_eq!(WorkState::parse("queued"), Some(WorkState::Queued));
        assert_eq!(WorkState::parse("nope"), None);
        // a line's time, with the locale's decimal sign
        let now = 1_700_000_000_000;
        assert_eq!(work_time("pt-BR", Some(now - 22 * 60_000), now).as_deref(), Some("22 min"));
        assert_eq!(work_time("pt-BR", Some(now - 5_400_000), now).as_deref(), Some("1,5 h"));
        assert_eq!(work_time("en-US", Some(now - 5_400_000), now).as_deref(), Some("1.5 h"));
        assert_eq!(work_time("pt-BR", Some(now - 12 * 3_600_000), now).as_deref(), Some("12 h"));
        assert_eq!(work_time("pt-BR", Some(now - 30_000), now), None);
        assert_eq!(work_time("pt-BR", None, now), None);
        assert_eq!(work_time("pt-BR", Some(now + 60_000), now), None);
        // the shorter units behind it
        assert_eq!(format_line_time("en-US", 1_500), "1.5 s");
        assert_eq!(format_line_time("en-US", 500), "500 ms");
        assert_eq!(format_line_time("en-US", 1_350_000), "23 min");
        assert_eq!(format_line_time("en-US", 4_500_000), "1.3 h");
    }

    #[test]
    fn the_work_and_its_line() {
        let now = 1_700_000_000_000;
        // waiting on you stays, and a run this app hears fills in before the list's next read
        let you =
            AgentWork { state: WorkState::You, ask: Some("approval"), run_id: "r1".to_owned(), ..AgentWork::default() };
        let heard = Live { channel_id: "c9".to_owned(), thread_id: Some("t9".to_owned()), since: Some(now - 5_000) };
        assert_eq!(agent_work(Some(&you), Some(&heard), now), Some(you.clone()));
        let live = agent_work(None, Some(&heard), now).unwrap_or_default();
        assert_eq!(live.state, WorkState::Working);
        assert_eq!(live.channel_id.as_deref(), Some("c9"));
        assert_eq!(live.thread_id.as_deref(), Some("t9"));
        assert_eq!(live.since, Some(now - 5_000));
        assert_eq!(live.count, 1);
        let queued = AgentWork { state: WorkState::Queued, run_id: "r7".to_owned(), count: 3, ..AgentWork::default() };
        let filled = agent_work(Some(&queued), Some(&heard), now).unwrap_or_default();
        assert_eq!(filled.state, WorkState::Working);
        assert_eq!(filled.run_id, "r7");
        assert_eq!(filled.count, 3);
        assert_eq!(agent_work(None, None, now), None);
        // what a hand-off waits on you for
        assert_eq!(handoff_ask(Some(&you), Some("r1")), Some("approval"));
        assert_eq!(handoff_ask(Some(&you), Some("r2")), None);
        assert_eq!(handoff_ask(Some(&working(now)), Some("r1")), None);
        assert_eq!(handoff_ask(None, Some("r1")), None);
        // the line
        let names = names();
        let line = work_line("pt-BR", Some(&working(now - 22 * 60_000)), &names, now).unwrap_or_default();
        assert_eq!(line.text, "agentWork.working");
        assert_eq!(line.short, "agentWork.working");
        assert_eq!(line.time.as_deref(), Some("22 min"));
        assert_eq!(line.tone, WorkTone::Working);
        // it works where the list is: "here"
        assert_eq!(line.place.as_ref().map(|place| place.key), Some("agentWork.here"));
        assert_eq!(work_line_text(&line), "agentWork.working · 22 min");
        // another conversation: its name; with no name and no id it is just "working"
        let elsewhere = AgentWork { channel_id: Some("c2".to_owned()), ..working(now) };
        let line = work_line("pt-BR", Some(&elsewhere), &names, now).unwrap_or_default();
        assert!(line.place.is_none());
        let named = AgentWork { channel_name: Some("sales".to_owned()), ..elsewhere };
        let line = work_line("pt-BR", Some(&named), &names, now).unwrap_or_default();
        assert_eq!(line.place.as_ref().and_then(|place| place.channel.as_deref()), Some("#sales"));
        // helping an agent, with the name's gender
        let handing = AgentWork { for_agent_id: Some("a1".to_owned()), ..working(now) };
        let line = work_line("pt-BR", Some(&handing), &names, now).unwrap_or_default();
        let place = line.place.unwrap_or_default();
        assert_eq!(place.key, "chat.consultPanel.helping");
        assert_eq!(place.name.as_deref(), Some("Ada"));
        assert_eq!(place.context, Some("female"));
        // a routine, a private conversation, and nothing more than working
        let routine = AgentWork { routine: true, ..working(now) };
        assert_eq!(
            work_line("pt-BR", Some(&routine), &names, now).and_then(|line| line.place).map(|p| p.key),
            Some("agentWork.routine")
        );
        let private = AgentWork { private: true, ..working(now) };
        assert_eq!(
            work_line("pt-BR", Some(&private), &names, now).and_then(|line| line.place).map(|p| p.key),
            Some("agentWork.private")
        );
        let bare = AgentWork { channel_id: None, channel_kind: None, ..working(now) };
        assert!(work_line("pt-BR", Some(&bare), &names, now).and_then(|line| line.place).is_none());
        // waiting on you, in line, and a return
        let line = work_line("pt-BR", Some(&you), &names, now).unwrap_or_default();
        assert_eq!(line.text, "agentWork.you");
        assert_eq!(line.short, "agentWork.waiting");
        assert!(line.place.is_none());
        let queued_line = work_line("pt-BR", Some(&queued), &names, now).unwrap_or_default();
        assert_eq!(queued_line.text, "agentWork.queued");
        let later = AgentWork {
            state: WorkState::Later,
            since: Some(now),
            at: Some(now + 14 * 3_600_000),
            ..AgentWork::default()
        };
        let line = work_line("pt-BR", Some(&later), &names, now).unwrap_or_default();
        assert_eq!(line.text, "agentWork.later");
        assert_eq!(line.short, "agentWork.laterShort");
        assert_eq!(line.time, None);
        assert_eq!(line.at, Some(now + 14 * 3_600_000));
        let outage = AgentWork { state: WorkState::Outage, ..AgentWork::default() };
        let line = work_line("pt-BR", Some(&outage), &names, now).unwrap_or_default();
        assert_eq!(line.text, "chat.consultPair.waitingProvider");
        assert_eq!(line.short, "agentWork.waiting");
        assert_eq!(work_line("pt-BR", None, &names, now), None);
        // the profile card's second part
        let detail = work_detail(Some(&you), &names, now).unwrap_or_default();
        assert_eq!(detail.key, "agentWork.yourApproval");
        let answer = AgentWork { ask: Some("answer"), ..you.clone() };
        assert_eq!(work_detail(Some(&answer), &names, now).map(|detail| detail.key), Some("agentWork.yourAnswer"));
        assert_eq!(work_detail(Some(&later), &names, now).and_then(|detail| detail.at), Some(now + 14 * 3_600_000));
        assert_eq!(work_detail(Some(&routine), &names, now).map(|detail| detail.key), Some("agentWork.routine"));
        assert_eq!(work_detail(Some(&private), &names, now), None);
        assert_eq!(work_detail(Some(&queued), &names, now), None);
        assert_eq!(work_detail(None, &names, now), None);
    }

    #[test]
    fn the_names_and_the_chip() {
        assert!(is_feminine_name("Ada"));
        assert!(is_feminine_name("  Ana  "));
        assert!(is_feminine_name("Íris"));
        assert!(is_feminine_name("Gabi"));
        assert!(is_feminine_name("Sofía"));
        assert!(!is_feminine_name("Theo"));
        assert!(!is_feminine_name("Beatriz"));
        // the chip: what waits on you, then work, then what the work waits on, then a return
        assert_eq!(thread_work_state(true, true, Some("approval"), None, false), Some(ThreadWorkState::NeedsYou));
        assert_eq!(thread_work_state(false, true, None, None, false), Some(ThreadWorkState::Working));
        assert_eq!(thread_work_state(false, true, Some("approval"), None, false), Some(ThreadWorkState::Approval));
        assert_eq!(thread_work_state(false, true, Some("input"), None, false), Some(ThreadWorkState::Input));
        assert_eq!(thread_work_state(false, true, Some("computer"), None, false), Some(ThreadWorkState::Computer));
        assert_eq!(thread_work_state(false, true, Some("queued"), None, false), Some(ThreadWorkState::Queued));
        assert_eq!(thread_work_state(false, false, None, None, true), Some(ThreadWorkState::Working));
        assert_eq!(thread_work_state(false, false, None, Some(1), false), Some(ThreadWorkState::Later));
        assert_eq!(thread_work_state(false, false, None, None, false), None);
        assert_eq!(thread_work_state(false, true, Some("nope"), None, false), None);
        assert_eq!(thread_work_word_key(ThreadWorkState::Later), "threads.status.later");
        assert_eq!(thread_work_word_key(ThreadWorkState::NeedsYou), "threads.status.needsYou");
        assert_eq!(thread_work_tone(ThreadWorkState::NeedsYou), WorkTone::You);
        assert_eq!(thread_work_tone(ThreadWorkState::Working), WorkTone::Working);
        assert_eq!(thread_work_tone(ThreadWorkState::Approval), WorkTone::Neutral);
        assert_eq!(ThreadWorkState::parse("input"), Some(ThreadWorkState::Input));
        assert_eq!(ThreadWorkState::parse("nope"), None);
    }

    #[test]
    fn the_returns() {
        let now = 1_700_000_000_000;
        let far = now + 14 * 3_600_000;
        let near = now + 3_600_000;
        // more than 12 h away, a return says its day; near, its time alone
        assert_eq!(return_when_key(near, now, false), "followUps.when.at");
        assert_eq!(return_when_key(near, now, true), "followUps.whenLabel.at");
        assert_eq!(return_when_key(far, now, false), "followUps.when.tomorrow");
        assert_eq!(return_when_key(far, now, true), "followUps.whenLabel.tomorrow");
        // 2023-11-14T00:30Z, 14 h later still today
        let early = 1_699_921_800_000;
        assert_eq!(return_when_key(early + 14 * 3_600_000, early, false), "followUps.when.today");
        assert_eq!(return_clock_key(near, now), None);
        assert_eq!(return_clock_key(far, now), Some("format.tomorrowAt"));
        assert_eq!(return_clock_key(early + 14 * 3_600_000, early), Some("format.todayAt"));
        // the returns a conversation's bar holds, and its faces
        let returns = vec![
            Return { agent_id: "a1".to_owned(), thread_id: Some("t1".to_owned()), at: far, held: false },
            Return { agent_id: "a2".to_owned(), thread_id: Some("t1".to_owned()), at: far + 1, held: true },
            Return { agent_id: "a1".to_owned(), thread_id: None, at: far + 2, held: false },
            Return { agent_id: "a3".to_owned(), thread_id: Some("t1".to_owned()), at: far + 3, held: false },
            Return { agent_id: "a4".to_owned(), thread_id: Some("t1".to_owned()), at: far + 4, held: false },
        ];
        assert_eq!(returns_here(&returns, Some("t1")).len(), 4);
        assert_eq!(returns_here(&returns, None).len(), 1);
        assert_eq!(returns_here(&[], Some("t1")), Vec::<Return>::new());
        assert_eq!(return_faces(&returns), ["a1", "a2", "a3"]);
        assert!(return_faces(&[]).is_empty());
        // its sentence: held on an answer, the short form, or its time
        assert_eq!(return_sentence_key(&returns[1], true, false), "followUps.bar.heldYou");
        assert_eq!(return_sentence_key(&returns[1], false, false), "followUps.bar.held");
        assert_eq!(return_sentence_key(&returns[0], true, true), "followUps.bar.short");
        assert_eq!(return_sentence_key(&returns[0], true, false), "followUps.bar.at");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["tickMs"], 60_000);
        assert_eq!(state["returnDayAfterMs"], 43_200_000);
        assert_eq!(state["returnsShown"], 3);
        assert_eq!(state["states"].as_array().unwrap().len(), 8);
        assert_eq!(state["tones"]["neutral"], "neutral");
        assert_eq!(state["line"]["working"]["text"], "agentWork.working");
        assert_eq!(state["line"]["working"]["time"], "22 min");
        assert_eq!(state["line"]["working"]["place"]["key"], "agentWork.here");
        assert_eq!(state["line"]["handing"]["place"]["name"], "Ada");
        assert_eq!(state["line"]["handing"]["place"]["context"], "female");
        assert_eq!(state["line"]["routine"]["place"]["key"], "agentWork.routine");
        assert_eq!(state["line"]["private"]["place"]["key"], "agentWork.private");
        assert_eq!(state["line"]["you"]["short"], "agentWork.waiting");
        assert_eq!(state["line"]["later"]["at"], 1_700_050_400_000_i64);
        assert_eq!(state["line"]["none"], null);
        assert_eq!(state["times"]["minutes"], "22 min");
        assert_eq!(state["times"]["hours"], "1,5 h");
        assert_eq!(state["times"]["long"], "12 h");
        assert_eq!(state["times"]["fresh"], null);
        assert_eq!(state["text"], "agentWork.working · 22 min");
        assert_eq!(state["detail"]["approval"]["key"], "agentWork.yourApproval");
        assert_eq!(state["detail"]["private"], null);
        assert_eq!(state["handoff"]["same"], "approval");
        assert_eq!(state["handoff"]["other"], null);
        assert_eq!(state["live"]["state"], "working");
        assert_eq!(state["live"]["count"], 1);
        assert_eq!(state["grammar"]["ada"], true);
        assert_eq!(state["grammar"]["beatriz"], false);
        assert_eq!(state["thread"]["needsYou"], "needsYou");
        assert_eq!(state["thread"]["waiting"], "approval");
        assert_eq!(state["thread"]["none"], null);
        assert_eq!(state["thread"]["word"], "threads.status.later");
        assert_eq!(state["returns"]["here"], 4);
        assert_eq!(state["returns"]["other"], 1);
        assert_eq!(state["returns"]["faces"], json!(["a1", "a2", "a3"]));
        assert_eq!(state["returns"]["when"], "followUps.when.tomorrow");
        assert_eq!(state["returns"]["near"], "followUps.when.at");
        assert_eq!(state["returns"]["today"], "followUps.when.today");
        assert_eq!(state["returns"]["clock"], "format.tomorrowAt");
        assert_eq!(state["returns"]["clockNear"], null);
        assert_eq!(state["returns"]["held"], "followUps.bar.heldYou");
        assert_eq!(state["returns"]["short"], "followUps.bar.short");
        assert_eq!(state["lineText"], "8 states · 5 returns");
        assert_eq!(state["summary"][0]["key"], "states");
    }
}
