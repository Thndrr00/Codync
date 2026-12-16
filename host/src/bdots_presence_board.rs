#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/status/logic.ts` and the client's `presence.ts` (Apache 2.0): what
//! a person picks (availability and a written line), when it clears, the suggestions, and an agent's face — free, idle,
//! at work, waiting on you, out of office or offline — with the line under it.
//!
//! A line whose end has passed reads as none. At work an agent has an AI whatever the AIs' list reads for this person;
//! a run of its this app hears keeps it at work unless the operators hold it. Only `botInsights` uses this.
//!
//! `bdots_reminders` gives the local day's start; this clears a line at its end.

use serde_json::{Value, json};

/// What a person picks, in the order the apps list it.
pub const AVAILABILITIES: &[Availability] =
    &[Availability::Auto, Availability::Away, Availability::Busy, Availability::Out, Availability::Hidden];

/// When a written line clears.
pub const UNTIL_CHOICES: &[&str] = &["never", "m30", "h1", "h2", "h4", "today", "week"];

/// The suggestions under the field: a line, its emoji, when it clears and how you appear.
pub const STATUS_SUGGESTIONS: &[Suggestion] = &[
    Suggestion { key: "meeting", emoji: "📅", until: "h1", availability: Availability::Busy },
    Suggestion { key: "lunch", emoji: "🍽️", until: "m30", availability: Availability::Away },
    Suggestion { key: "focus", emoji: "🎯", until: "h2", availability: Availability::Busy },
    Suggestion { key: "sick", emoji: "🤒", until: "today", availability: Availability::Away },
    Suggestion { key: "vacation", emoji: "🏖️", until: "week", availability: Availability::Out },
];

/// What a person picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Availability {
    Auto,
    Away,
    Busy,
    Out,
    Hidden,
}

impl Availability {
    pub fn as_str(self) -> &'static str {
        match self {
            Availability::Auto => "auto",
            Availability::Away => "away",
            Availability::Busy => "busy",
            Availability::Out => "out",
            Availability::Hidden => "hidden",
        }
    }

    pub fn of(value: &str) -> Availability {
        match value {
            "away" => Availability::Away,
            "busy" => Availability::Busy,
            "out" => Availability::Out,
            "hidden" => Availability::Hidden,
            _ => Availability::Auto,
        }
    }
}

/// A suggestion under the field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Suggestion {
    pub key: &'static str,
    pub emoji: &'static str,
    pub until: &'static str,
    pub availability: Availability,
}

/// What an agent's face says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentFace {
    Online,
    Away,
    Working,
    Waiting,
    Out,
    Offline,
}

impl AgentFace {
    pub fn as_str(self) -> &'static str {
        match self {
            AgentFace::Online => "online",
            AgentFace::Away => "away",
            AgentFace::Working => "working",
            AgentFace::Waiting => "waiting",
            AgentFace::Out => "out",
            AgentFace::Offline => "offline",
        }
    }
}

/// Why an agent's face says what it says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentWhy {
    Out,
    Offline,
    NoAi,
}

impl AgentWhy {
    pub fn as_str(self) -> &'static str {
        match self {
            AgentWhy::Out => "out",
            AgentWhy::Offline => "offline",
            AgentWhy::NoAi => "noAi",
        }
    }
}

/// What of an agent's status row its face reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PresenceStatus {
    pub presence: String,
    /// The server's own word for a run, when it sends one.
    pub working: Option<bool>,
    /// `you` when its work waits on this person.
    pub work_state: Option<String>,
}

/// The status form as the screen edits it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusDraft {
    pub availability: Availability,
    pub emoji: Option<String>,
    pub text: String,
    /// When it clears, as the saved status has it.
    pub until: Option<String>,
}

impl Default for Availability {
    fn default() -> Availability {
        Availability::Auto
    }
}

/// How you appear for what you picked (to yourself: hidden stays hidden).
pub fn presence_of_availability(availability: Availability) -> &'static str {
    if availability == Availability::Auto { "online" } else { availability.as_str() }
}

/// What you picked, read back from how you appear to yourself (connected or not, "auto" is online).
pub fn availability_of(presence: Option<&str>) -> Availability {
    match presence {
        Some("away") => Availability::Away,
        Some("busy") => Availability::Busy,
        Some("out") => Availability::Out,
        Some("hidden") => Availability::Hidden,
        _ => Availability::Auto,
    }
}

/// The screen starts from your saved availability and line.
pub fn draft_of(
    presence: Option<&str>,
    availability: Option<&str>,
    emoji: Option<&str>,
    text: Option<&str>,
    until: Option<&str>,
) -> StatusDraft {
    StatusDraft {
        availability: availability.map_or_else(|| availability_of(presence), Availability::of),
        emoji: emoji.map(str::to_owned),
        text: text.unwrap_or("").to_owned(),
        until: until.map(str::to_owned),
    }
}

/// Whether the draft holds a suggestion as it was picked.
pub fn is_suggestion(draft: &StatusDraft, text: &str, emoji: &str) -> bool {
    draft.text.trim() == text && draft.emoji.as_deref() == Some(emoji)
}

/// When a line picked with `choice` at `now` clears (epoch ms), or none; "today"/"week" end at local 23:59.
pub fn until_for(choice: &str, now: i64, offset: i64) -> Option<i64> {
    let plus = |ms: i64| Some(now + ms);
    match choice {
        "never" => None,
        "m30" => plus(30 * 60_000),
        "h1" => plus(3_600_000),
        "h2" => plus(2 * 3_600_000),
        "h4" => plus(4 * 3_600_000),
        "today" => Some(crate::bdots_reminders::day_start(now, offset) + 86_340_000),
        "week" => {
            let local_days = (now + offset * 60_000).div_euclid(86_400_000);
            let weekday = (local_days + 4).rem_euclid(7);
            let delta = (7 - weekday).rem_euclid(7);
            Some(crate::bdots_reminders::day_start(now, offset) + delta * 86_400_000 + 86_340_000)
        }
        _ => None,
    }
}

/// A person's line as one string: the emoji first, when there is one.
pub fn member_status_text(emoji: Option<&str>, text: &str) -> String {
    match emoji {
        Some(emoji) if !emoji.is_empty() => format!("{emoji} {text}"),
        _ => text.to_owned(),
    }
}

/// Out of office: its plan or its budget hit the limit, so it sleeps until it is back.
pub fn is_out_of_office(kind: Option<&str>) -> bool {
    matches!(kind, Some("out_of_plan" | "out_of_budget"))
}

/// An agent's face as the apps draw it: held, out of office, no AI, waiting on you, at work, idle, else free.
pub fn agent_presence_shown(status: Option<&PresenceStatus>, has_ai: bool, working: bool) -> AgentFace {
    let presence = status.map_or("away", |status| status.presence.as_str());
    if presence == "offline" {
        return AgentFace::Offline;
    }
    if presence == "out" && !working {
        return AgentFace::Out;
    }
    // The server's `busy` stands for work only from an older server, which sends no `working`.
    let at_work = working || status.and_then(|status| status.working).unwrap_or(presence == "busy");
    if !has_ai && !at_work {
        return AgentFace::Offline;
    }
    if status.and_then(|status| status.work_state.as_deref()) == Some("you") {
        return AgentFace::Waiting;
    }
    if at_work {
        AgentFace::Working
    } else if presence == "away" {
        AgentFace::Away
    } else {
        AgentFace::Online
    }
}

/// An agent's face and whether it has no AI, from the shared lists.
pub fn agent_face_of(status: Option<&PresenceStatus>, ai_state: Option<&str>, working: bool) -> (AgentFace, bool) {
    // At work it has an AI, whatever the AIs' list reads for this person.
    let no_ai = ai_state == Some("no_ai") && !working && status.and_then(|status| status.working) != Some(true);
    (agent_presence_shown(status, !no_ai, working), no_ai)
}

/// Off for now: out of office, held, or with no AI.
pub fn is_agent_off(face: AgentFace) -> bool {
    matches!(face, AgentFace::Out | AgentFace::Offline)
}

/// Why an agent's face says what it says; none for its work or while it is free.
pub fn agent_why_key(face: AgentFace, no_ai: bool) -> Option<AgentWhy> {
    if no_ai {
        return Some(AgentWhy::NoAi);
    }
    match face {
        AgentFace::Out => Some(AgentWhy::Out),
        AgentFace::Offline => Some(AgentWhy::Offline),
        _ => None,
    }
}

/// The line under an agent in a members list: its work, its own line, or why it is off; none for the list's words.
pub fn agent_member_line(work: bool, line: bool, why: Option<AgentWhy>) -> Option<&'static str> {
    if work {
        Some("work")
    } else if line {
        Some("line")
    } else if why.is_some() {
        Some("why")
    } else {
        None
    }
}

/// A line whose end has passed reads as none.
pub fn line_live(until: Option<i64>, now: i64) -> bool {
    until.map_or(true, |until| until > now)
}

/// An agent's face in a word's key: "presence.available", "presence.idle", or its own.
pub fn agent_face_word_key(face: AgentFace) -> &'static str {
    match face {
        AgentFace::Online => "presence.available",
        AgentFace::Away => "presence.idle",
        AgentFace::Working => "presence.working",
        AgentFace::Waiting => "presence.waiting",
        AgentFace::Out => "presence.out",
        AgentFace::Offline => "presence.offline",
    }
}

/// A draft for the card.
fn draft_json(draft: &StatusDraft) -> Value {
    json!({
        "availability": draft.availability.as_str(),
        "emoji": draft.emoji,
        "text": draft.text,
        "until": draft.until,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_792_287_000_000_i64;
    let offset = -180_i64;
    let status = |presence: &str, working: Option<bool>, work_state: Option<&str>| PresenceStatus {
        presence: presence.to_owned(),
        working,
        work_state: work_state.map(str::to_owned),
    };
    let busy = status("busy", None, None);
    let held = status("offline", None, None);
    let out = status("out", None, None);
    let waiting = status("online", Some(true), Some("you"));
    let working = status("online", Some(true), None);
    let free = status("online", Some(false), None);
    let (no_ai_face, no_ai) = agent_face_of(Some(&free), Some("no_ai"), false);
    let draft = draft_of(Some("busy"), Some("busy"), Some("📅"), Some("En reunión"), Some("h1"));
    let past = now - 1_000;
    json!({
        "headline": format!("{} choices · {} suggestions", AVAILABILITIES.len(), STATUS_SUGGESTIONS.len()),
        "tone": "accent",
        "icon": "person.crop.circle.badge.clock",
        "availability": AVAILABILITIES.iter().map(|choice| json!({
            "choice": choice.as_str(),
            "presence": presence_of_availability(*choice),
        })).collect::<Vec<_>>(),
        "readBack": [
            availability_of(Some("away")).as_str(),
            availability_of(Some("hidden")).as_str(),
            availability_of(Some("online")).as_str(),
            availability_of(None).as_str(),
        ],
        "suggestions": STATUS_SUGGESTIONS.iter().map(|suggestion| json!({
            "key": suggestion.key,
            "emoji": suggestion.emoji,
            "until": suggestion.until,
            "availability": suggestion.availability.as_str(),
        })).collect::<Vec<_>>(),
        "until": {
            "never": until_for("never", now, offset),
            "m30": until_for("m30", now, offset),
            "h1": until_for("h1", now, offset),
            "h2": until_for("h2", now, offset),
            "h4": until_for("h4", now, offset),
            "today": until_for("today", now, offset),
            "week": until_for("week", now, offset),
        },
        "draft": draft_json(&draft),
        "suggestion": is_suggestion(&draft, "En reunión", "📅"),
        "other": is_suggestion(&draft, "En reunión", "🎯"),
        "text": {
            "emoji": member_status_text(Some("📅"), "En reunión"),
            "plain": member_status_text(None, "En reunión"),
        },
        "faces": {
            "busy": agent_presence_shown(Some(&busy), true, false).as_str(),
            "held": agent_presence_shown(Some(&held), true, false).as_str(),
            "out": agent_presence_shown(Some(&out), true, false).as_str(),
            "waiting": agent_presence_shown(Some(&waiting), true, false).as_str(),
            "working": agent_presence_shown(Some(&working), true, false).as_str(),
            "free": agent_presence_shown(Some(&free), true, false).as_str(),
            "runKeeps": agent_presence_shown(Some(&out), false, true).as_str(),
            "noAi": no_ai_face.as_str(),
            "noAiFlag": no_ai,
        },
        "why": {
            "out": agent_why_key(AgentFace::Out, false).map(AgentWhy::as_str),
            "offline": agent_why_key(AgentFace::Offline, false).map(AgentWhy::as_str),
            "noAi": agent_why_key(AgentFace::Online, true).map(AgentWhy::as_str),
            "work": agent_why_key(AgentFace::Working, false).map(AgentWhy::as_str),
            "off": is_agent_off(AgentFace::Out),
        },
        "lines": {
            "work": agent_member_line(true, true, Some(AgentWhy::Out)),
            "line": agent_member_line(false, true, Some(AgentWhy::Out)),
            "why": agent_member_line(false, false, Some(AgentWhy::Out)),
            "none": agent_member_line(false, false, None),
        },
        "live": {
            "future": line_live(Some(now + 1_000), now),
            "past": line_live(Some(past), now),
            "never": line_live(None, now),
        },
        "words": {
            "online": agent_face_word_key(AgentFace::Online),
            "idle": agent_face_word_key(AgentFace::Away),
            "waiting": agent_face_word_key(AgentFace::Waiting),
        },
        "notices": {
            "outOfOffice": is_out_of_office(Some("out_of_plan")),
            "budget": is_out_of_office(Some("out_of_budget")),
            "other": is_out_of_office(Some("task")),
        },
        "line": format!("{} · {}", draft.availability.as_str(), member_status_text(Some("📅"), "En reunión")),
        "summary": [
            { "key": "choices", "value": AVAILABILITIES.len().to_string() },
            { "key": "suggestions", "value": STATUS_SUGGESTIONS.len().to_string() },
            { "key": "until", "value": UNTIL_CHOICES.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(presence: &str, working: Option<bool>, work_state: Option<&str>) -> PresenceStatus {
        PresenceStatus { presence: presence.to_owned(), working, work_state: work_state.map(str::to_owned) }
    }

    #[test]
    fn the_choices() {
        assert_eq!(AVAILABILITIES.len(), 5);
        assert_eq!(UNTIL_CHOICES.len(), 7);
        assert_eq!(STATUS_SUGGESTIONS.len(), 5);
        assert_eq!(presence_of_availability(Availability::Auto), "online");
        assert_eq!(presence_of_availability(Availability::Busy), "busy");
        assert_eq!(presence_of_availability(Availability::Hidden), "hidden");
        assert_eq!(availability_of(Some("away")), Availability::Away);
        assert_eq!(availability_of(Some("hidden")), Availability::Hidden);
        assert_eq!(availability_of(Some("online")), Availability::Auto);
        assert_eq!(availability_of(None), Availability::Auto);
        assert_eq!(Availability::of("busy"), Availability::Busy);
        assert_eq!(Availability::of("nope"), Availability::Auto);
        assert_eq!(Availability::Auto.as_str(), "auto");
    }

    #[test]
    fn the_until_times() {
        let now = 1_792_287_000_000_i64;
        let offset = -180_i64;
        assert_eq!(until_for("never", now, offset), None);
        assert_eq!(until_for("m30", now, offset), Some(now + 30 * 60_000));
        assert_eq!(until_for("h1", now, offset), Some(now + 3_600_000));
        assert_eq!(until_for("h2", now, offset), Some(now + 7_200_000));
        assert_eq!(until_for("h4", now, offset), Some(now + 14_400_000));
        // 23:59 local today (22:30 -03:00)
        assert_eq!(until_for("today", now, offset), Some(1_792_292_340_000));
        // Sunday night, the week ending with the weekend (Saturday 22:30)
        assert_eq!(until_for("week", now, offset), Some(1_792_378_740_000));
        assert_eq!(until_for("nope", now, offset), None);
        // a person's line, with its emoji first
        assert_eq!(member_status_text(Some("📅"), "En reunión"), "📅 En reunión");
        assert_eq!(member_status_text(Some(""), "En reunión"), "En reunión");
        assert_eq!(member_status_text(None, "En reunión"), "En reunión");
    }

    #[test]
    fn the_draft() {
        let draft = draft_of(Some("busy"), None, Some("📅"), Some("En reunión"), Some("h1"));
        assert_eq!(draft.availability, Availability::Busy);
        assert_eq!(draft.emoji.as_deref(), Some("📅"));
        assert_eq!(draft.text, "En reunión");
        assert_eq!(draft.until.as_deref(), Some("h1"));
        // an explicit availability wins over the presence
        let explicit = draft_of(Some("away"), Some("hidden"), None, None, None);
        assert_eq!(explicit.availability, Availability::Hidden);
        assert_eq!(explicit.text, "");
        assert_eq!(draft_of(None, None, None, None, None).availability, Availability::Auto);
        // a suggestion as it was picked
        assert!(is_suggestion(&draft, "En reunión", "📅"));
        assert!(is_suggestion(&draft, "  En reunión  ", "📅"));
        assert!(!is_suggestion(&draft, "En reunión", "🎯"));
        assert!(!is_suggestion(&draft, "Otra", "📅"));
    }

    #[test]
    fn the_faces() {
        // held by the operators
        assert_eq!(agent_presence_shown(Some(&status("offline", None, None)), true, false), AgentFace::Offline);
        // out of office, unless a run of its this app hears keeps it at work
        assert_eq!(agent_presence_shown(Some(&status("out", None, None)), true, false), AgentFace::Out);
        assert_eq!(agent_presence_shown(Some(&status("out", None, None)), false, true), AgentFace::Working);
        // waiting on you, at work, idle, free
        assert_eq!(
            agent_presence_shown(Some(&status("online", Some(true), Some("you"))), true, false),
            AgentFace::Waiting
        );
        assert_eq!(agent_presence_shown(Some(&status("online", Some(true), None)), true, false), AgentFace::Working);
        assert_eq!(agent_presence_shown(Some(&status("away", Some(false), None)), true, false), AgentFace::Away);
        assert_eq!(agent_presence_shown(Some(&status("online", Some(false), None)), true, false), AgentFace::Online);
        // no AI is offline, unless it is at work, and a run keeps it at work
        assert_eq!(agent_presence_shown(Some(&status("online", Some(false), None)), false, false), AgentFace::Offline);
        assert_eq!(agent_presence_shown(Some(&status("online", Some(false), None)), false, true), AgentFace::Working);
        // an older server's busy stands for work
        assert_eq!(agent_presence_shown(Some(&status("busy", None, None)), true, false), AgentFace::Working);
        // the face and its no-AI flag
        let (face, no_ai) = agent_face_of(Some(&status("online", Some(false), None)), Some("no_ai"), false);
        assert_eq!(face, AgentFace::Offline);
        assert!(no_ai);
        let (face, no_ai) = agent_face_of(Some(&status("online", Some(true), None)), Some("no_ai"), false);
        assert_eq!(face, AgentFace::Working);
        assert!(!no_ai);
        // off: out or offline
        assert!(is_agent_off(AgentFace::Out) && is_agent_off(AgentFace::Offline));
        assert!(!is_agent_off(AgentFace::Working));
        // the why, the line and the word
        assert_eq!(agent_why_key(AgentFace::Out, false), Some(AgentWhy::Out));
        assert_eq!(agent_why_key(AgentFace::Offline, false), Some(AgentWhy::Offline));
        assert_eq!(agent_why_key(AgentFace::Online, true), Some(AgentWhy::NoAi));
        assert_eq!(agent_why_key(AgentFace::Working, false), None);
        assert_eq!(agent_member_line(true, true, Some(AgentWhy::Out)), Some("work"));
        assert_eq!(agent_member_line(false, true, Some(AgentWhy::Out)), Some("line"));
        assert_eq!(agent_member_line(false, false, Some(AgentWhy::Out)), Some("why"));
        assert_eq!(agent_member_line(false, false, None), None);
        assert_eq!(agent_face_word_key(AgentFace::Online), "presence.available");
        assert_eq!(agent_face_word_key(AgentFace::Away), "presence.idle");
        assert_eq!(agent_face_word_key(AgentFace::Waiting), "presence.waiting");
    }

    #[test]
    fn the_live_line_and_the_limits() {
        let now = 1_000;
        assert!(line_live(Some(now + 1), now));
        assert!(!line_live(Some(now), now));
        assert!(!line_live(Some(now - 1), now));
        assert!(line_live(None, now));
        assert!(is_out_of_office(Some("out_of_plan")));
        assert!(is_out_of_office(Some("out_of_budget")));
        assert!(!is_out_of_office(Some("task")));
        assert!(!is_out_of_office(None));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["availability"][0]["choice"], "auto");
        assert_eq!(state["availability"][0]["presence"], "online");
        assert_eq!(state["readBack"], json!(["away", "hidden", "auto", "auto"]));
        assert_eq!(state["suggestions"].as_array().unwrap().len(), 5);
        assert_eq!(state["until"]["today"], 1_792_292_340_000_i64);
        assert_eq!(state["until"]["week"], 1_792_378_740_000_i64);
        assert_eq!(state["until"]["never"], null);
        assert_eq!(state["draft"]["availability"], "busy");
        assert_eq!(state["suggestion"], true);
        assert_eq!(state["other"], false);
        assert_eq!(state["faces"]["waiting"], "waiting");
        assert_eq!(state["faces"]["runKeeps"], "working");
        assert_eq!(state["faces"]["noAi"], "offline");
        assert_eq!(state["faces"]["noAiFlag"], true);
        assert_eq!(state["why"]["out"], "out");
        assert_eq!(state["why"]["work"], null);
        assert_eq!(state["lines"]["work"], "work");
        assert_eq!(state["lines"]["none"], null);
        assert_eq!(state["live"]["past"], false);
        assert_eq!(state["words"]["idle"], "presence.idle");
        assert_eq!(state["notices"]["other"], false);
        assert_eq!(state["summary"][0]["key"], "choices");
    }
}
