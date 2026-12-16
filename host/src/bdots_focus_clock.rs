#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/CoucoudoroEngine.swift`: a work/rest
//! countdown anchored to a deadline, so a late tick does not stretch the session, and a Mac that
//! slept does not replay the phases it missed.
//!
//! Everything takes the clock as a parameter (milliseconds); nothing here reads the time. Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// The default work length, in minutes.
pub const DEFAULT_WORK_MIN: u64 = 25;

/// The default rest length, in minutes.
pub const DEFAULT_REST_MIN: u64 = 5;

/// What a saved length may be, in minutes.
pub const BOUNDS_MIN: (u64, u64) = (1, 60);

/// The shortest phase, whatever a caller asks (a length under a second is pulled up).
pub const MIN_PHASE_MS: u64 = 1_000;

/// The phases a session moves through.
pub const PHASES: [&str; 3] = ["idle", "work", "rest"];

/// The moment a phase begins.
pub const EVENTS: [&str; 2] = ["workStarts", "restStarts"];

/// Where a session stands. A deadline anchors the phase; a pause freezes what is left.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub phase: &'static str,
    pub paused: bool,
    pub deadline: Option<u64>,
    pub paused_remaining: Option<u64>,
    pub notice: Option<&'static str>,
}

impl Snapshot {
    /// The state before anything started.
    pub fn idle() -> Self {
        Snapshot { phase: "idle", paused: false, deadline: None, paused_remaining: None, notice: None }
    }

    /// Whether a session is running (or paused).
    pub fn is_active(&self) -> bool {
        self.phase != "idle"
    }
}

/// A session's lengths in milliseconds, each pulled up to the shortest phase.
pub fn sanitize(work_ms: u64, rest_ms: u64) -> (u64, u64) {
    (work_ms.max(MIN_PHASE_MS), rest_ms.max(MIN_PHASE_MS))
}

/// A fresh work phase, from the full work length, whatever came before.
pub fn start(work_ms: u64, rest_ms: u64, now: u64) -> (Snapshot, Vec<&'static str>) {
    let (work, _) = sanitize(work_ms, rest_ms);
    let snap = Snapshot {
        phase: "work",
        paused: false,
        deadline: Some(now.saturating_add(work)),
        paused_remaining: None,
        notice: Some("workStarts"),
    };
    (snap, vec!["workStarts"])
}

/// Stopping leaves the idle state.
pub fn stop() -> Snapshot {
    Snapshot::idle()
}

/// Pausing freezes what is left and clears the deadline until a resume.
pub fn pause(snapshot: &Snapshot, now: u64) -> Snapshot {
    if !snapshot.is_active() || snapshot.paused {
        return snapshot.clone();
    }
    let mut next = snapshot.clone();
    next.paused = true;
    next.paused_remaining = Some(left_ms(snapshot, now).unwrap_or(0));
    next.deadline = None;
    next
}

/// Resuming puts the frozen time back on a new deadline.
pub fn resume(snapshot: &Snapshot, now: u64) -> Snapshot {
    if !snapshot.paused {
        return snapshot.clone();
    }
    let left = snapshot.paused_remaining.unwrap_or(0);
    let mut next = snapshot.clone();
    next.paused = false;
    next.paused_remaining = None;
    next.deadline = Some(now.saturating_add(left));
    next
}

/// What is left of the phase, when there is one (`None` while idle).
pub fn left_ms(snapshot: &Snapshot, now: u64) -> Option<u64> {
    if snapshot.paused {
        return snapshot.paused_remaining;
    }
    if !snapshot.is_active() {
        return None;
    }
    snapshot.deadline.map(|deadline| deadline.saturating_sub(now))
}

/// Move the session to `now`. A phase runs until its deadline, then the next one starts and is
/// announced once. A Mac that slept does not replay what it missed: only the phase that holds `now`.
pub fn tick(snapshot: &Snapshot, work_ms: u64, rest_ms: u64, now: u64) -> (Snapshot, Vec<&'static str>) {
    let Some(deadline) = snapshot.deadline else {
        return (snapshot.clone(), Vec::new());
    };
    if !snapshot.is_active() || snapshot.paused || now < deadline {
        return (snapshot.clone(), Vec::new());
    }
    let (work, rest) = sanitize(work_ms, rest_ms);
    let (phase, next_deadline, event) = land(snapshot.phase, deadline, now, work, rest);
    let mut next = snapshot.clone();
    next.phase = phase;
    next.deadline = Some(next_deadline);
    next.notice = Some(event);
    (next, vec![event])
}

/// From a phase that ended at `phase_end`, the phase that holds `now`. The next deadline stays on
/// the original schedule, not `now` plus a length, so a late tick does not stretch the session.
fn land(phase: &str, phase_end: u64, now: u64, work_ms: u64, rest_ms: u64) -> (&'static str, u64, &'static str) {
    let work = work_ms.max(MIN_PHASE_MS);
    let rest = rest_ms.max(MIN_PHASE_MS);
    match phase {
        "rest" => {
            let work_end = phase_end.saturating_add(work);
            if now < work_end {
                return ("work", work_end, "workStarts");
            }
            let over = now - work_end;
            let cycle = work + rest;
            let cycles = over / cycle;
            let into = over % cycle;
            let origin = work_end + cycles * cycle;
            // after that work the cycle is rest then work
            if into < rest {
                ("rest", origin.saturating_add(rest), "restStarts")
            } else {
                ("work", origin.saturating_add(rest).saturating_add(work), "workStarts")
            }
        }
        _ => {
            // work (and the idle case, which starts a work phase)
            let rest_end = phase_end.saturating_add(rest);
            if now < rest_end {
                return ("rest", rest_end, "restStarts");
            }
            let over = now - rest_end;
            let cycle = work + rest;
            let cycles = over / cycle;
            let into = over % cycle;
            let origin = rest_end + cycles * cycle;
            if into < work {
                ("work", origin.saturating_add(work), "workStarts")
            } else {
                ("rest", origin.saturating_add(work).saturating_add(rest), "restStarts")
            }
        }
    }
}

/// The clock a person reads: "25:00". Minutes grow past 99 without a leading zero.
pub fn clock(ms: u64) -> String {
    let whole = ms / 1_000;
    let minutes = whole / 60;
    let seconds = whole % 60;
    if minutes >= 100 { format!("{minutes}:{seconds:02}") } else { format!("{minutes:02}:{seconds:02}") }
}

/// A saved length of minutes, clamped to what the settings allow.
pub fn clamp_minutes(minutes: u64) -> u64 {
    minutes.clamp(BOUNDS_MIN.0, BOUNDS_MIN.1)
}

/// The lengths of a session, from saved minutes with their defaults.
pub fn config(work_min: Option<u64>, rest_min: Option<u64>) -> (u64, u64) {
    let work = clamp_minutes(work_min.unwrap_or(DEFAULT_WORK_MIN));
    let rest = clamp_minutes(rest_min.unwrap_or(DEFAULT_REST_MIN));
    (work * 60_000, rest * 60_000)
}

/// How a phase reads for a person.
pub fn phase_label(phase: &str, paused: bool) -> &'static str {
    match (phase, paused) {
        ("work", true) => "Work, paused",
        ("work", false) => "Working",
        ("rest", true) => "Rest, paused",
        ("rest", false) => "Resting",
        _ => "Idle",
    }
}

/// The tone a phase paints with.
pub fn phase_tone(phase: &str, paused: bool) -> &'static str {
    match (phase, paused) {
        ("work", false) => "accent",
        ("rest", false) => "good",
        (_, true) => "attention",
        _ => "secondary",
    }
}

/// The line a card shows: the phase and what is left.
pub fn timer_line(snapshot: &Snapshot, now: u64) -> String {
    if !snapshot.is_active() {
        return "Not started".to_owned();
    }
    let left = left_ms(snapshot, now).unwrap_or(0);
    format!("{} · {}", phase_label(snapshot.phase, snapshot.paused), clock(left))
}

/// The whole state as the card reads it.
pub fn state(snapshot: &Snapshot, now: u64) -> Value {
    json!({
        "phase": snapshot.phase,
        "paused": snapshot.paused,
        "active": snapshot.is_active(),
        "left": left_ms(snapshot, now),
        "clock": left_ms(snapshot, now).map_or_else(|| "--:--".to_owned(), clock),
        "line": timer_line(snapshot, now),
        "notice": snapshot.notice,
    })
}

/// Summary rows for the card.
pub fn summary(work_min: u64, rest_min: u64, left: Option<u64>) -> Vec<(&'static str, String)> {
    vec![
        ("work", format!("{work_min} min")),
        ("rest", format!("{rest_min} min")),
        ("left", left.map_or_else(|| "--:--".to_owned(), clock)),
        ("phases", crate::bdots_desk::compact_count(PHASES.len() as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: u64 = 25 * 60_000;
    const REST: u64 = 5 * 60_000;

    #[test]
    fn constants() {
        assert_eq!(DEFAULT_WORK_MIN, 25);
        assert_eq!(DEFAULT_REST_MIN, 5);
        assert_eq!(BOUNDS_MIN, (1, 60));
        assert_eq!(MIN_PHASE_MS, 1_000);
        assert_eq!(PHASES.len(), 3);
        assert_eq!(EVENTS.len(), 2);
    }

    #[test]
    fn sanitising_and_config() {
        assert_eq!(sanitize(0, 0), (MIN_PHASE_MS, MIN_PHASE_MS));
        assert_eq!(sanitize(WORK, REST), (WORK, REST));
        assert_eq!(clamp_minutes(0), 1);
        assert_eq!(clamp_minutes(25), 25);
        assert_eq!(clamp_minutes(999), 60);
        assert_eq!(config(None, None), (25 * 60_000, 5 * 60_000));
        assert_eq!(config(Some(0), Some(999)), (60_000, 60 * 60_000));
    }

    #[test]
    fn starting_and_stopping() {
        let (snap, events) = start(WORK, REST, 1_000);
        assert_eq!(snap.phase, "work");
        assert!(!snap.paused);
        assert_eq!(snap.deadline, Some(1_000 + WORK));
        assert_eq!(events, ["workStarts"]);
        assert_eq!(stop(), Snapshot::idle());
        assert!(!stop().is_active());
        // a zero work length still starts a work phase of a second
        let (snap, _) = start(0, 0, 0);
        assert_eq!(snap.deadline, Some(MIN_PHASE_MS));
    }

    #[test]
    fn pausing_and_resuming() {
        let (snap, _) = start(WORK, REST, 0);
        let paused = pause(&snap, 60_000);
        assert!(paused.paused);
        assert_eq!(paused.deadline, None);
        assert_eq!(paused.paused_remaining, Some(WORK - 60_000));
        // what is left is frozen while paused
        assert_eq!(left_ms(&paused, 10 * 60_000), Some(WORK - 60_000));
        // pausing twice does nothing
        assert_eq!(pause(&paused, 120_000), paused);
        let resumed = resume(&paused, 120_000);
        assert!(!resumed.paused);
        assert_eq!(resumed.deadline, Some(120_000 + WORK - 60_000));
        // resuming a running session does nothing
        assert_eq!(resume(&snap, 1_000), snap);
        // an idle session cannot be paused
        assert_eq!(pause(&Snapshot::idle(), 0), Snapshot::idle());
    }

    #[test]
    fn what_is_left() {
        let (snap, _) = start(WORK, REST, 0);
        assert_eq!(left_ms(&snap, 0), Some(WORK));
        assert_eq!(left_ms(&snap, WORK / 2), Some(WORK / 2));
        // past the deadline it reads zero, never negative
        assert_eq!(left_ms(&snap, WORK * 2), Some(0));
        assert_eq!(left_ms(&Snapshot::idle(), 0), None);
    }

    #[test]
    fn ticking_on_schedule() {
        let (snap, _) = start(WORK, REST, 0);
        // before the deadline nothing moves
        let (same, events) = tick(&snap, WORK, REST, WORK - 1);
        assert_eq!(same, snap);
        assert!(events.is_empty());
        // the deadline lands on rest, and the deadline is the original one plus the rest
        let (rest, events) = tick(&snap, WORK, REST, WORK);
        assert_eq!(rest.phase, "rest");
        assert_eq!(rest.deadline, Some(WORK + REST));
        assert_eq!(events, ["restStarts"]);
        // then work again
        let (work, events) = tick(&rest, WORK, REST, WORK + REST);
        assert_eq!(work.phase, "work");
        assert_eq!(events, ["workStarts"]);
        // a paused session does not tick
        let paused = pause(&snap, 1_000);
        assert_eq!(tick(&paused, WORK, REST, WORK * 3).0, paused);
        // an idle session does not tick either
        assert_eq!(tick(&Snapshot::idle(), WORK, REST, 1).0, Snapshot::idle());
    }

    #[test]
    fn a_late_tick_does_not_stretch() {
        let (snap, _) = start(WORK, REST, 0);
        // the app was asleep and wakes 10 minutes into the work phase that follows the rest
        let late = WORK + REST + 10 * 60_000;
        let (next, events) = tick(&snap, WORK, REST, late);
        assert_eq!(next.phase, "work");
        assert_eq!(events, ["workStarts"]);
        // the deadline stays on the original schedule: two whole cycles from the start
        assert_eq!(next.deadline, Some(2 * (WORK + REST)));
        // and what is left is that deadline minus now
        assert_eq!(left_ms(&next, late), Some(WORK - 10 * 60_000));
    }

    #[test]
    fn waking_inside_the_missed_rest() {
        let (snap, _) = start(WORK, REST, 0);
        // wakes two minutes into the rest that followed work
        let (next, events) = tick(&snap, WORK, REST, WORK + 2 * 60_000);
        assert_eq!(next.phase, "rest");
        assert_eq!(events, ["restStarts"]);
        assert_eq!(next.deadline, Some(WORK + REST));
    }

    #[test]
    fn landing_on_the_rest_of_a_later_cycle() {
        // a rest that ended, and now sits inside the rest of the next cycle
        let (snap, _) = start(WORK, REST, 0);
        let (rest, _) = tick(&snap, WORK, REST, WORK);
        let at = WORK + REST + WORK + 60_000;
        let (next, events) = tick(&rest, WORK, REST, at);
        assert_eq!(next.phase, "rest");
        assert_eq!(events, ["restStarts"]);
        assert_eq!(next.deadline, Some(WORK + REST + WORK + REST));
    }

    #[test]
    fn clocks() {
        assert_eq!(clock(0), "00:00");
        assert_eq!(clock(59_000), "00:59");
        assert_eq!(clock(60_000), "01:00");
        assert_eq!(clock(WORK), "25:00");
        assert_eq!(clock(99 * 60_000), "99:00");
        assert_eq!(clock(100 * 60_000), "100:00");
        assert_eq!(clock(6_000_000 + 5_000), "100:05");
        // a fraction of a second rounds down
        assert_eq!(clock(1_900), "00:01");
    }

    #[test]
    fn words_and_state() {
        let (snap, _) = start(WORK, REST, 0);
        assert_eq!(phase_label("work", false), "Working");
        assert_eq!(phase_label("work", true), "Work, paused");
        assert_eq!(phase_label("rest", false), "Resting");
        assert_eq!(phase_label("idle", false), "Idle");
        assert_eq!(phase_tone("work", false), "accent");
        assert_eq!(phase_tone("rest", false), "good");
        assert_eq!(phase_tone("work", true), "attention");
        assert_eq!(phase_tone("idle", false), "secondary");
        assert_eq!(timer_line(&Snapshot::idle(), 0), "Not started");
        assert_eq!(timer_line(&snap, 0), "Working · 25:00");
        let paused = pause(&snap, 60_000);
        assert_eq!(timer_line(&paused, 0), "Work, paused · 24:00");
        let state = state(&snap, 60_000);
        assert_eq!(state["clock"], "24:00");
        assert_eq!(state["active"], true);
        assert_eq!(state(Snapshot::idle(), 0)["clock"], "--:--");
        assert_eq!(summary(25, 5, Some(WORK)).len(), 4);
        assert_eq!(summary(25, 5, None)[2].1, "--:--");
    }
}
