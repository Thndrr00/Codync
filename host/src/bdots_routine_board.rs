#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/routines/logic.ts` (Apache 2.0): the routines
//! board on the phone — which routines are live, paused or done, what each row says under its "when", the icons, and
//! the horizon of the next hours.
//!
//! A one-off that fired is done (or live while its run works); paused is inactive and not a one-off. An email or
//! connector routine whose mailbox needs reconnecting says so. The line under the "when" prefers a run at work, then a
//! one-off's fired time, then paused, then an event's week, then how soon the clock brings the next one. Only
//! `botInsights` uses this.
//!
//! `bdots_routines` summarizes a set of routines; `bdots_cron` reads schedules; this is one routine's board row.

use serde_json::{Value, json};

/// The list's status filters.
pub const STATUS_FILTERS: &[&str] = &["all", "active", "paused", "event"];

/// The runs' strip slots.
pub const RUN_SLOTS: usize = 14;

/// The horizon's hours back.
pub const HORIZON_BACK_MS: i64 = 4 * 3_600_000;

/// The horizon's hours ahead.
pub const HORIZON_AHEAD_MS: i64 = 20 * 3_600_000;

/// A run of a routine, newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    /// `ok`, `failed`, `silent`, `canceled`…
    pub status: String,
    pub at: i64,
}

/// A routine as the board reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Routine {
    pub id: String,
    pub name: String,
    pub prompt: String,
    pub agent_id: String,
    pub active: bool,
    /// `idle`, `running`, `waiting_person`, `waiting_computer`, `usage_paused`…
    pub state: String,
    /// `schedule`, `once`, `event`, `email`, `webhook`, `connector`.
    pub trigger: String,
    /// `dm`, `conversation`, `artifact`, `widget`.
    pub target: String,
    pub reminder: bool,
    pub last_run_at: Option<i64>,
    pub next_run_at: Option<i64>,
    pub recent_runs: Vec<Run>,
}

/// The line under the "when".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NextLine {
    Running,
    Fired(i64),
    Canceled,
    Paused,
    Event { week: usize },
    Email { week: usize },
    Webhook { week: usize },
    None,
    Soon,
    Minutes(u64),
    Hours(u64, u64),
    At(i64),
}

/// A tick of the horizon's scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tick {
    pub at: i64,
    pub day: bool,
    pub pos: f64,
}

/// Started by something happening, not by the clock.
pub fn is_event_driven(trigger: &str) -> bool {
    trigger != "schedule" && trigger != "once"
}

/// An email or connector routine whose mailbox needs reconnecting, or none.
pub fn mail_trouble(trigger: &str, status: Option<&str>) -> Option<String> {
    if (trigger == "email" || trigger == "connector") && status.is_some_and(|status| status != "active") {
        status.map(str::to_owned)
    } else {
        None
    }
}

/// A run of it is working now.
pub fn is_running(state: &str) -> bool {
    state == "running"
}

/// A run of it is at work: working, waiting for a person or its computer, or paused near its plan's limit.
pub fn is_at_work(state: &str) -> bool {
    matches!(state, "running" | "waiting_person" | "waiting_computer" | "usage_paused")
}

/// A one-off that already fired (or was cancelled).
pub fn has_fired(trigger: &str, active: bool) -> bool {
    trigger == "once" && !active
}

/// A one-off that fired and whose run ended: shown muted, apart.
pub fn is_done_once(trigger: &str, active: bool, state: &str) -> bool {
    has_fired(trigger, active) && !is_at_work(state)
}

/// Paused: inactive and not a one-off.
pub fn is_paused(trigger: &str, active: bool) -> bool {
    !active && trigger != "once"
}

/// A plain reminder from the chat: a message at a time, no run.
pub fn is_reminder(target: &str, reminder: bool) -> bool {
    target == "conversation" && reminder
}

/// A title for the row.
pub fn routine_title(name: &str, prompt: &str) -> String {
    let name = name.trim();
    if name != prompt.trim() && name.chars().count() <= 80 {
        return name.to_owned();
    }
    let first = name.lines().next().unwrap_or(name).trim();
    if first.chars().count() <= 60 {
        return first.to_owned();
    }
    let cut: String = first.chars().take(60).collect();
    let at = cut.rfind(' ').map_or(40, |at| at.max(40));
    format!("{}…", cut[..at].trim_end())
}

/// Every N minutes for a routine kept as a cron (`*/N * * * *`, no rule); none otherwise.
pub fn every_minutes(cron: &str) -> Option<u32> {
    let cron = cron.trim();
    if cron == "* * * * *" {
        return Some(1);
    }
    let step = cron.strip_prefix("*/")?.split_once(' ')?.0;
    if !cron.ends_with(" * * * *") {
        return None;
    }
    step.parse::<u32>().ok().filter(|step| *step > 0)
}

/// The list's counts: what the list holds (done one-offs apart), live, paused and event-driven.
pub fn status_counts(routines: &[Routine]) -> (usize, usize, usize, usize) {
    let current: Vec<&Routine> =
        routines.iter().filter(|routine| !is_done_once(&routine.trigger, routine.active, &routine.state)).collect();
    (
        current.len(),
        current.iter().filter(|routine| routine.active).count(),
        current.iter().filter(|routine| is_paused(&routine.trigger, routine.active)).count(),
        current.iter().filter(|routine| is_event_driven(&routine.trigger)).count(),
    )
}

/// The routines broken by agent, the agents A to Z by name, each keeping the list's order.
pub fn by_agent(routines: &[Routine], names: &[(&str, &str)]) -> Vec<(String, Vec<String>)> {
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for routine in routines {
        match groups.iter_mut().find(|(agent, _)| agent == &routine.agent_id) {
            Some((_, ids)) => ids.push(routine.id.clone()),
            None => groups.push((routine.agent_id.clone(), vec![routine.id.clone()])),
        }
    }
    let name_of = |agent: &str| {
        names.iter().find(|(id, _)| *id == agent).map_or(agent.to_owned(), |(_, name)| (*name).to_owned())
    };
    groups.sort_by(|left, right| name_of(&left.0).to_lowercase().cmp(&name_of(&right.0).to_lowercase()));
    groups
}

/// Where it delivers: a DM, a thread, a channel or the Drive.
pub fn target_icon(target: &str, thread: bool) -> &'static str {
    match target {
        "dm" => "chat",
        "conversation" if thread => "reply",
        "artifact" => "doc",
        "widget" => "chart",
        _ => "hash",
    }
}

/// What starts it: an event, an email, a reminder, the clock.
pub fn when_icon(trigger: &str, reminder: bool) -> &'static str {
    match trigger {
        "event" => "bolt",
        "email" | "connector" => "mail",
        "webhook" => "globe",
        "once" if reminder => "bell",
        _ => "clock",
    }
}

/// The line under the "when".
pub fn next_line(routine: &Routine, now: i64) -> NextLine {
    if is_running(&routine.state) {
        return NextLine::Running;
    }
    if has_fired(&routine.trigger, routine.active) {
        return routine.last_run_at.map_or(NextLine::Canceled, NextLine::Fired);
    }
    if !routine.active {
        return NextLine::Paused;
    }
    if is_event_driven(&routine.trigger) {
        let week = routine.recent_runs.iter().filter(|run| now - run.at < 7 * 86_400_000).count();
        return match routine.trigger.as_str() {
            "connector" | "email" => NextLine::Email { week },
            "webhook" => NextLine::Webhook { week },
            _ => NextLine::Event { week },
        };
    }
    let Some(next) = routine.next_run_at else { return NextLine::None };
    let ms = next - now;
    if ms <= 60_000 {
        NextLine::Soon
    } else if ms < 3_600_000 {
        NextLine::Minutes((ms / 60_000) as u64)
    } else if ms < 20 * 3_600_000 {
        NextLine::Hours((ms / 3_600_000) as u64, (ms % 3_600_000 / 60_000) as u64)
    } else {
        NextLine::At(next)
    }
}

/// The runs' caption beside the strip: `(kind, count, total, at)`.
pub fn run_caption(routine: &Routine) -> (&'static str, usize, usize, i64) {
    if is_running(&routine.state) {
        return ("running", 0, 0, 0);
    }
    let runs: Vec<Run> = if routine.recent_runs.is_empty() {
        routine.last_run_at.map(|at| vec![Run { status: "ok".to_owned(), at }]).unwrap_or_default()
    } else {
        routine.recent_runs.clone()
    };
    let Some(last) = runs.first() else { return ("never", 0, 0, 0) };
    let silent = runs.iter().filter(|run| run.status == "silent").count();
    if last.status == "silent" && silent > 1 {
        return ("silentOf", silent, runs.len(), last.at);
    }
    if routine.recent_runs.first().is_some_and(|run| run.status == "canceled" && run.at == last.at) {
        return ("stopped", 0, 0, last.at);
    }
    ("last", 0, 0, last.at)
}

/// The routines the horizon draws: active, on the clock, not a one-off that already ran.
pub fn horizon_lanes(routines: &[Routine]) -> Vec<String> {
    routines
        .iter()
        .filter(|routine| {
            routine.active
                && !is_done_once(&routine.trigger, routine.active, &routine.state)
                && !is_event_driven(&routine.trigger)
        })
        .map(|routine| routine.id.clone())
        .collect()
}

/// The calendar range asked for the coming runs: from this hour on, `(from, to)`.
pub fn horizon_range(now: i64) -> (i64, i64) {
    let start = now.div_euclid(3_600_000) * 3_600_000;
    (start, start + HORIZON_AHEAD_MS + 3_600_000)
}

/// A routine's coming runs on the horizon; before it answers, its next run alone.
pub fn future_runs(routine: &Routine, slots: &[(String, i64)], now: i64, to: i64) -> Vec<i64> {
    let mut at: Vec<i64> =
        slots.iter().filter(|(id, at)| id == &routine.id && *at > now && *at <= to).map(|(_, at)| *at).collect();
    if at.is_empty() {
        if let Some(next) = routine.next_run_at.filter(|next| *next <= to) {
            at.push(next);
        }
    }
    at.sort();
    at
}

/// Where an instant falls across the horizon, 0 to 1.
pub fn horizon_pos(at: i64, from: i64, to: i64) -> f64 {
    if to == from { 0.0 } else { (at - from) as f64 / (to - from) as f64 }
}

/// The scale's ticks every three hours on this clock, off the edges and "now".
pub fn horizon_ticks(from: i64, to: i64, now: i64) -> Vec<Tick> {
    let mut ticks = Vec::new();
    let hour = 3_600_000;
    let first = from.div_euclid(hour) * hour;
    let first = if first < from { first + hour } else { first };
    // Start at the first multiple of three hours at or after `from`.
    let mut at = first + (3 - first.div_euclid(hour).rem_euclid(3)) % 3 * hour;
    let step = 3 * hour;
    while at <= to {
        let pos = horizon_pos(at, from, to);
        let hour_of_day = at.div_euclid(hour).rem_euclid(24);
        if !(pos < 0.03 || pos > 0.97 || (at - now).abs() < 1.2 * hour as f64) {
            ticks.push(Tick { at, day: hour_of_day == 0, pos });
        }
        at += step;
    }
    ticks
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_766_000_000_000_i64;
    let routines = vec![
        Routine {
            id: "r1".to_owned(),
            name: "Daily report".to_owned(),
            prompt: "Sum the day".to_owned(),
            agent_id: "atlas".to_owned(),
            active: true,
            state: "idle".to_owned(),
            trigger: "schedule".to_owned(),
            target: "dm".to_owned(),
            next_run_at: Some(now + 2 * 3_600_000 + 5 * 60_000),
            recent_runs: vec![Run { status: "ok".to_owned(), at: now - 3_600_000 }],
            ..Routine::default()
        },
        Routine {
            id: "r2".to_owned(),
            name: "Watch mail".to_owned(),
            agent_id: "bea".to_owned(),
            active: true,
            state: "idle".to_owned(),
            trigger: "email".to_owned(),
            target: "conversation".to_owned(),
            recent_runs: vec![
                Run { status: "silent".to_owned(), at: now - 7_200_000 },
                Run { status: "silent".to_owned(), at: now - 10_800_000 },
            ],
            ..Routine::default()
        },
        Routine {
            id: "r3".to_owned(),
            name: "Old one-off".to_owned(),
            agent_id: "atlas".to_owned(),
            active: false,
            state: "idle".to_owned(),
            trigger: "once".to_owned(),
            target: "dm".to_owned(),
            last_run_at: Some(now - 86_400_000),
            ..Routine::default()
        },
    ];
    let counts = status_counts(&routines);
    let groups = by_agent(&routines, &[("atlas", "Atlas"), ("bea", "Bea")]);
    let (from, to) = horizon_range(now);
    let future = future_runs(&routines[0], &[("r1".to_owned(), now + 3_600_000)], now, to);
    let ticks = horizon_ticks(from, to, now);
    let caption = run_caption(&routines[1]);
    let line = next_line(&routines[0], now);
    json!({
        "headline": format!("{} live · {} paused", counts.1, counts.2),
        "tone": if counts.1 > 0 { "accent" } else { "secondary" },
        "icon": "clock",
        "counts": { "all": counts.0, "active": counts.1, "paused": counts.2, "event": counts.3 },
        "filters": STATUS_FILTERS,
        "title": routine_title(&routines[0].name, &routines[0].prompt),
        "every": every_minutes("*/5 * * * *"),
        "event": is_event_driven(&routines[1].trigger),
        "finished": is_done_once(&routines[2].trigger, routines[2].active, &routines[2].state),
        "trouble": mail_trouble("email", Some("needs_auth")),
        "groups": groups.iter().map(|(agent, ids)| json!({ "agent": agent, "routines": ids })).collect::<Vec<_>>(),
        "icons": {
            "target": target_icon("conversation", true),
            "when": when_icon("email", false),
            "reminder": when_icon("once", true),
        },
        "next": match &line {
            NextLine::Running => json!({ "kind": "running" }),
            NextLine::Fired(at) => json!({ "kind": "fired", "at": at }),
            NextLine::Canceled => json!({ "kind": "canceled" }),
            NextLine::Paused => json!({ "kind": "paused" }),
            NextLine::Event { week } => json!({ "kind": "event", "week": week }),
            NextLine::Email { week } => json!({ "kind": "email", "week": week }),
            NextLine::Webhook { week } => json!({ "kind": "webhook", "week": week }),
            NextLine::None => json!({ "kind": "none" }),
            NextLine::Soon => json!({ "kind": "soon" }),
            NextLine::Minutes(minutes) => json!({ "kind": "minutes", "minutes": minutes }),
            NextLine::Hours(h, m) => json!({ "kind": "hours", "h": h, "m": m }),
            NextLine::At(at) => json!({ "kind": "at", "at": at }),
        },
        "caption": { "kind": caption.0, "count": caption.1, "total": caption.2 },
        "lanes": horizon_lanes(&routines),
        "range": { "from": from, "to": to },
        "future": future,
        "ticks": ticks.iter().map(|tick| json!({ "at": tick.at, "day": tick.day, "pos": tick.pos })).collect::<Vec<_>>(),
        "runSlots": RUN_SLOTS,
        "back": HORIZON_BACK_MS,
        "ahead": HORIZON_AHEAD_MS,
        "line": format!("{} · {} ticks", counts.0, ticks.len()),
        "summary": [
            { "key": "live", "value": counts.1.to_string() },
            { "key": "paused", "value": counts.2.to_string() },
            { "key": "lanes", "value": horizon_lanes(&routines).len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn routine(id: &str, agent: &str, trigger: &str, active: bool) -> Routine {
        Routine {
            id: id.to_owned(),
            name: id.to_owned(),
            agent_id: agent.to_owned(),
            trigger: trigger.to_owned(),
            active,
            ..Routine::default()
        }
    }

    #[test]
    fn constants() {
        assert_eq!(STATUS_FILTERS, ["all", "active", "paused", "event"]);
        assert_eq!(RUN_SLOTS, 14);
        assert_eq!(HORIZON_BACK_MS, 14_400_000);
        assert_eq!(HORIZON_AHEAD_MS, 72_000_000);
    }

    #[test]
    fn what_a_routine_is() {
        assert!(!is_event_driven("schedule"));
        assert!(!is_event_driven("once"));
        assert!(is_event_driven("email"));
        assert_eq!(mail_trouble("email", Some("needs_auth")).as_deref(), Some("needs_auth"));
        assert_eq!(mail_trouble("email", Some("active")), None);
        assert_eq!(mail_trouble("schedule", Some("needs_auth")), None);
        assert!(is_running("running"));
        assert!(is_at_work("waiting_computer"));
        assert!(!is_at_work("idle"));
        assert!(has_fired("once", false));
        assert!(!has_fired("once", true));
        assert!(!has_fired("schedule", false));
        assert!(is_done_once("once", false, "idle"));
        // while its run works, a fired one-off is live
        assert!(!is_done_once("once", false, "running"));
        assert!(is_paused("schedule", false));
        assert!(!is_paused("once", false));
        assert!(is_reminder("conversation", true));
        assert!(!is_reminder("dm", true));
    }

    #[test]
    fn a_title() {
        assert_eq!(routine_title("Daily report", "Sum the day"), "Daily report");
        // named after its whole prompt: its first line, cut
        let long = format!("{}\nsecond", "word ".repeat(30));
        assert_eq!(routine_title(&long, &long).chars().count(), 60);
        assert!(routine_title(&long, &long).ends_with('…'));
        assert_eq!(routine_title(" Same ", "Same"), "Same");
        // a long first line is cut at a space and says so
        let line = "one ".repeat(30);
        let title = routine_title(&line, "other");
        assert!(title.ends_with('…'));
        assert!(title.chars().count() <= 61);
    }

    #[test]
    fn every_n_minutes() {
        assert_eq!(every_minutes("*/5 * * * *"), Some(5));
        assert_eq!(every_minutes("* * * * *"), Some(1));
        assert_eq!(every_minutes("*/0 * * * *"), None);
        assert_eq!(every_minutes("0 9 * * 1"), None);
        assert_eq!(every_minutes("*/5 9 * * *"), None);
    }

    #[test]
    fn the_counts_and_the_groups() {
        let mut done = routine("done", "atlas", "once", false);
        done.last_run_at = Some(1);
        let routines = vec![
            routine("a", "atlas", "schedule", true),
            routine("b", "bea", "event", true),
            routine("c", "bea", "schedule", false),
            done,
        ];
        // done one-offs are apart
        assert_eq!(status_counts(&routines), (3, 2, 1, 1));
        let groups = by_agent(&routines, &[("atlas", "Zed"), ("bea", "Ada")]);
        assert_eq!(groups[0].0, "bea");
        assert_eq!(groups[0].1, ["b", "c"]);
        assert_eq!(groups[1].0, "atlas");
        assert_eq!(groups[1].1, ["a", "done"]);
    }

    #[test]
    fn the_icons() {
        assert_eq!(target_icon("dm", false), "chat");
        assert_eq!(target_icon("conversation", true), "reply");
        assert_eq!(target_icon("conversation", false), "hash");
        assert_eq!(target_icon("artifact", false), "doc");
        assert_eq!(target_icon("widget", false), "chart");
        assert_eq!(when_icon("event", false), "bolt");
        assert_eq!(when_icon("connector", false), "mail");
        assert_eq!(when_icon("webhook", false), "globe");
        assert_eq!(when_icon("once", true), "bell");
        assert_eq!(when_icon("schedule", false), "clock");
    }

    #[test]
    fn the_line_under_the_when() {
        let now = 1_000_000_000_000_i64;
        let mut r = routine("r", "a", "schedule", true);
        r.state = "running".to_owned();
        assert_eq!(next_line(&r, now), NextLine::Running);
        let mut fired = routine("f", "a", "once", false);
        fired.last_run_at = Some(now - 10);
        assert_eq!(next_line(&fired, now), NextLine::Fired(now - 10));
        let fired = routine("f", "a", "once", false);
        assert_eq!(next_line(&fired, now), NextLine::Canceled);
        assert_eq!(next_line(&routine("p", "a", "schedule", false), now), NextLine::Paused);
        // an event's week counts its recent runs
        let mut event = routine("e", "a", "event", true);
        event.recent_runs = vec![
            Run { status: "ok".to_owned(), at: now - 86_400_000 },
            Run { status: "ok".to_owned(), at: now - 8 * 86_400_000 },
        ];
        assert_eq!(next_line(&event, now), NextLine::Event { week: 1 });
        assert_eq!(next_line(&routine("m", "a", "connector", true), now), NextLine::Email { week: 0 });
        assert_eq!(next_line(&routine("w", "a", "webhook", true), now), NextLine::Webhook { week: 0 });
        // the clock
        let mut clock = routine("c", "a", "schedule", true);
        assert_eq!(next_line(&clock, now), NextLine::None);
        clock.next_run_at = Some(now + 30_000);
        assert_eq!(next_line(&clock, now), NextLine::Soon);
        clock.next_run_at = Some(now + 25 * 60_000);
        assert_eq!(next_line(&clock, now), NextLine::Minutes(25));
        clock.next_run_at = Some(now + 2 * 3_600_000 + 15 * 60_000);
        assert_eq!(next_line(&clock, now), NextLine::Hours(2, 15));
        clock.next_run_at = Some(now + 30 * 3_600_000);
        assert_eq!(next_line(&clock, now), NextLine::At(now + 30 * 3_600_000));
    }

    #[test]
    fn the_runs_caption() {
        let now = 1_000_000_000_000_i64;
        let mut running = routine("r", "a", "schedule", true);
        running.state = "running".to_owned();
        assert_eq!(run_caption(&running).0, "running");
        assert_eq!(run_caption(&routine("n", "a", "schedule", true)).0, "never");
        // the last run alone
        let mut once = routine("o", "a", "once", false);
        once.last_run_at = Some(now);
        assert_eq!(run_caption(&once), ("last", 0, 0, now));
        // silent, more than once
        let mut silent = routine("s", "a", "schedule", true);
        silent.recent_runs =
            vec![Run { status: "silent".to_owned(), at: now }, Run { status: "silent".to_owned(), at: now - 60_000 }];
        assert_eq!(run_caption(&silent), ("silentOf", 2, 2, now));
        // a person stopped it
        let mut stopped = routine("x", "a", "schedule", true);
        stopped.recent_runs = vec![Run { status: "canceled".to_owned(), at: now }];
        assert_eq!(run_caption(&stopped), ("stopped", 0, 0, now));
        // the last one
        let mut last = routine("l", "a", "schedule", true);
        last.recent_runs = vec![Run { status: "failed".to_owned(), at: now }];
        assert_eq!(run_caption(&last), ("last", 0, 0, now));
    }

    #[test]
    fn the_horizon() {
        let now = 1_766_000_000_000_i64;
        let (from, to) = horizon_range(now);
        assert_eq!(from % 3_600_000, 0);
        assert_eq!(to, from + HORIZON_AHEAD_MS + 3_600_000);
        assert!(from <= now && now < from + 3_600_000);
        // lanes: active, on the clock
        let mut event = routine("e", "a", "event", true);
        event.state = "idle".to_owned();
        let done = routine("d", "a", "once", false);
        let routines = vec![routine("a", "a", "schedule", true), event, done, routine("p", "a", "schedule", false)];
        assert_eq!(horizon_lanes(&routines), ["a"]);
        // coming runs in the window
        let mut r = routine("r", "a", "schedule", true);
        r.next_run_at = Some(now + 3_600_000);
        let slots = vec![
            ("r".to_owned(), now + 3_600_000),
            ("r".to_owned(), now + 7_200_000),
            ("other".to_owned(), now + 3_600_000),
        ];
        assert_eq!(future_runs(&r, &slots, now, to), [now + 3_600_000, now + 7_200_000]);
        // with no answer: its next run alone
        assert_eq!(future_runs(&r, &[], now, to), [now + 3_600_000]);
        // past the window: nothing
        assert!(future_runs(&r, &[], now, now + 10).is_empty());
        // where it falls
        assert_eq!(horizon_pos(from, from, to), 0.0);
        assert_eq!(horizon_pos(to, from, to), 1.0);
        assert!((horizon_pos(from + (to - from) / 2, from, to) - 0.5).abs() < 1e-9);
        let ticks = horizon_ticks(from, to, from - 10 * 3_600_000);
        assert!(!ticks.is_empty());
        assert!(ticks.windows(2).all(|pair| pair[0].at < pair[1].at));
        assert!(ticks.iter().all(|tick| tick.pos >= 0.03 && tick.pos <= 0.97));
        // every three hours, and a midnight says the day
        assert!(ticks.iter().all(|tick| tick.at % (3 * 3_600_000) == 0));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["counts"]["all"], 2);
        assert_eq!(state["counts"]["active"], 2);
        assert_eq!(state["counts"]["paused"], 0);
        assert_eq!(state["title"], "Daily report");
        assert_eq!(state["every"], 5);
        assert_eq!(state["event"], true);
        assert_eq!(state["finished"], true);
        assert_eq!(state["trouble"], "needs_auth");
        assert_eq!(state["groups"][0]["agent"], "atlas");
        assert_eq!(state["icons"]["target"], "reply");
        assert_eq!(state["next"]["kind"], "hours");
        assert_eq!(state["caption"]["kind"], "silentOf");
        assert_eq!(state["lanes"].as_array().unwrap().len(), 1);
        assert_eq!(state["summary"][0]["key"], "live");
        assert!(state["line"].as_str().unwrap().contains("ticks"));
    }
}
