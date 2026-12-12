#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/goals.ts`
//! (Apache 2.0): a goal's states and what each user action does to it, when it pauses (turns,
//! time, stop, error), how long a step waits and how a resumed goal gets more room. Only `botInsights` uses it.

use serde_json::{Value, json};

/// How long after a turn ends the goal's next one starts.
pub const GOAL_GAP_MS: u64 = 1_500;

/// After a restart, how long before goals still on carry on.
pub const GOAL_RESUME_MS: u64 = 10_000;

/// Turns a resumed goal gets when it had used all of its own.
pub const GOAL_MORE_TURNS: u64 = 10;

/// Default turns a goal allows.
pub const GOAL_TURNS_DEFAULT: u64 = 20;

/// Hours given back when a goal's time ran out and it is resumed.
pub const GOAL_MORE_HOURS: u64 = 1;

/// The goal is working.
pub const STATUS_ACTIVE: &str = "active";

/// The goal is waiting for the user.
pub const STATUS_PAUSED: &str = "paused";

/// The bot reached it.
pub const STATUS_DONE: &str = "done";

/// The bot needs the user.
pub const STATUS_BLOCKED: &str = "blocked";

/// The user stopped it.
pub const STATUS_STOPPED: &str = "stopped";

/// What the user can do from the bar above the composer.
pub const ACTIONS: [&str; 4] = ["pause", "resume", "stop", "clear"];

/// Whether a status is one a goal has.
pub fn status_ok(status: &str) -> bool {
    matches!(status, STATUS_ACTIVE | STATUS_PAUSED | STATUS_DONE | STATUS_BLOCKED | STATUS_STOPPED)
}

/// Whether a goal still carries on by itself.
pub fn is_running(status: &str) -> bool {
    status == STATUS_ACTIVE
}

/// Whether a goal waits for the user.
pub fn is_paused(status: &str) -> bool {
    status == STATUS_PAUSED
}

/// Whether a goal ended on its own terms.
pub fn is_finished(status: &str) -> bool {
    matches!(status, STATUS_DONE | STATUS_BLOCKED)
}

/// Whether an action is one the bar offers.
pub fn action_ok(action: &str) -> bool {
    ACTIONS.contains(&action)
}

/// A goal as started: counting the turn that proposed it.
pub fn new_goal(objective: &str, max_turns: u64, now: u64, hours: Option<u64>) -> Value {
    let mut goal = json!({
        "objective": objective.trim(),
        "status": STATUS_ACTIVE,
        "turns": 0,
        "maxTurns": max_turns,
        "startedAt": now,
        "updatedAt": now,
    });
    if let Some(hours) = hours.filter(|hours| *hours > 0) {
        goal["until"] = Value::from(now.saturating_add(hours.saturating_mul(3_600_000)));
    }
    goal
}

/// The status a user action leaves the goal in.
pub fn action_status(action: &str) -> Option<&'static str> {
    match action {
        "pause" => Some(STATUS_PAUSED),
        "resume" => Some(STATUS_ACTIVE),
        "stop" => Some(STATUS_STOPPED),
        "clear" => None,
        _ => None,
    }
}

/// Whether an action stops the goal's own running turn.
pub fn stops_turn(action: &str, status: &str) -> bool {
    match action {
        "stop" => true,
        "clear" => status == STATUS_ACTIVE,
        _ => false,
    }
}

/// The turns a goal gets when resumed: a little more when it had used them all.
pub fn resumed_turns(turns: u64, max_turns: u64) -> u64 {
    if turns >= max_turns { turns.saturating_add(GOAL_MORE_TURNS) } else { max_turns }
}

/// The time a goal gets when resumed: an hour more when its time already ran out.
pub fn resumed_until(until: Option<u64>, now: u64) -> Option<u64> {
    match until {
        Some(until) if until <= now => Some(now.saturating_add(GOAL_MORE_HOURS.saturating_mul(3_600_000))),
        other => other,
    }
}

/// Why a turn's end pauses a goal, if it does.
pub fn pause_reason(turn_status: &str, has_queued: bool) -> Option<&'static str> {
    if has_queued {
        return None;
    }
    match turn_status {
        "cancelled" => Some("stopped"),
        "error" => Some("error"),
        _ => None,
    }
}

/// Why a goal runs out, if it does: turns first, then time.
pub fn out_reason(turns: u64, max_turns: u64, until: Option<u64>, now: u64) -> Option<&'static str> {
    if turns >= max_turns {
        return Some("turns");
    }
    if until.is_some_and(|until| now >= until) {
        return Some("time");
    }
    None
}

/// The note a pause leaves, in words.
pub fn pause_note(reason: &str, max_turns: u64) -> String {
    match reason {
        "stopped" => "Stopped by you".to_owned(),
        "error" => "A turn failed".to_owned(),
        "turns" => format!("Used all {max_turns} turns"),
        "time" => "Out of time".to_owned(),
        "paused" => "Paused by you".to_owned(),
        "start" => "Couldn't carry on".to_owned(),
        _ => "Waiting".to_owned(),
    }
}

/// Whether the goal's next turn may start now.
pub fn may_step(status: &str, has_work: bool, exists: bool) -> bool {
    exists && is_running(status) && !has_work
}

/// Seconds left of a goal's time, if it has a limit.
pub fn seconds_left(until: Option<u64>, now: u64) -> Option<u64> {
    until.map(|until| until.saturating_sub(now) / 1_000)
}

/// The fraction of turns used, 0..100.
pub fn percent_used(turns: u64, max_turns: u64) -> u64 {
    if max_turns == 0 {
        return 100;
    }
    (turns.min(max_turns) * 100) / max_turns
}

/// A short label for a goal's status.
pub fn status_label(status: &str) -> &'static str {
    match status {
        STATUS_ACTIVE => "Working",
        STATUS_PAUSED => "Paused",
        STATUS_DONE => "Reached",
        STATUS_BLOCKED => "Needs you",
        STATUS_STOPPED => "Stopped",
        _ => "No goal",
    }
}

/// A row for the card.
pub fn goal_row(goal: &Value) -> Value {
    let status = goal["status"].as_str().unwrap_or("");
    json!({
        "objective": crate::bdots_agent_input::clip(goal["objective"].as_str().unwrap_or(""), 160),
        "status": status,
        "label": status_label(status),
        "turns": goal["turns"].as_u64().unwrap_or(0),
        "maxTurns": goal["maxTurns"].as_u64().unwrap_or(GOAL_TURNS_DEFAULT),
        "percent": percent_used(goal["turns"].as_u64().unwrap_or(0), goal["maxTurns"].as_u64().unwrap_or(GOAL_TURNS_DEFAULT)),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(goals: usize, active: usize, now: u64) -> Vec<(&'static str, String)> {
    vec![
        ("goals", count_label(goals)),
        ("active", count_label(active)),
        ("gap", count_label((GOAL_GAP_MS / 1_000) as usize)),
        ("turns", count_label(GOAL_TURNS_DEFAULT as usize)),
        ("now", count_label((now / 1_000) as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states() {
        assert_eq!(GOAL_GAP_MS, 1_500);
        assert_eq!(GOAL_RESUME_MS, 10_000);
        assert_eq!(GOAL_MORE_TURNS, 10);
        assert_eq!(GOAL_TURNS_DEFAULT, 20);
        assert_eq!(ACTIONS.len(), 4);
        assert!(status_ok("paused"));
        assert!(!status_ok("other"));
        assert!(is_running("active"));
        assert!(!is_running("paused"));
        assert!(is_paused("paused"));
        assert!(is_finished("done"));
        assert!(is_finished("blocked"));
        assert!(!is_finished("active"));
        assert!(action_ok("resume"));
        assert!(!action_ok("delete"));
        assert_eq!(status_label("active"), "Working");
        assert_eq!(status_label("done"), "Reached");
        assert_eq!(status_label("x"), "No goal");
    }

    #[test]
    fn starting_and_acting() {
        let goal = new_goal("  ship it  ", 10, 1_000, None);
        assert_eq!(goal["objective"], "ship it");
        assert_eq!(goal["status"], "active");
        assert_eq!(goal["turns"], 0);
        assert!(goal.get("until").is_none());
        let timed = new_goal("x", 5, 1_000, Some(2));
        assert_eq!(timed["until"], 1_000 + 2 * 3_600_000);
        assert!(new_goal("x", 5, 1_000, Some(0)).get("until").is_none());
        assert_eq!(action_status("pause"), Some("paused"));
        assert_eq!(action_status("resume"), Some("active"));
        assert_eq!(action_status("stop"), Some("stopped"));
        assert_eq!(action_status("clear"), None);
        assert_eq!(action_status("other"), None);
        assert!(stops_turn("stop", "active"));
        assert!(stops_turn("clear", "active"));
        assert!(!stops_turn("clear", "paused"));
        assert!(!stops_turn("pause", "active"));
        assert_eq!(resumed_turns(3, 20), 20);
        assert_eq!(resumed_turns(20, 20), 30);
        assert_eq!(resumed_until(Some(100), 50), Some(100));
        assert_eq!(resumed_until(Some(10), 50), Some(50 + 3_600_000));
        assert_eq!(resumed_until(None, 50), None);
    }

    #[test]
    fn pausing() {
        assert_eq!(pause_reason("cancelled", false), Some("stopped"));
        assert_eq!(pause_reason("error", false), Some("error"));
        assert_eq!(pause_reason("complete", false), None);
        assert_eq!(pause_reason("error", true), None);
        assert_eq!(out_reason(20, 20, None, 0), Some("turns"));
        assert_eq!(out_reason(2, 20, Some(10), 50), Some("time"));
        assert_eq!(out_reason(2, 20, Some(100), 50), None);
        assert_eq!(out_reason(2, 20, None, 50), None);
        assert_eq!(pause_note("turns", 20), "Used all 20 turns");
        assert_eq!(pause_note("time", 20), "Out of time");
        assert_eq!(pause_note("error", 20), "A turn failed");
        assert_eq!(pause_note("other", 20), "Waiting");
        assert!(may_step("active", false, true));
        assert!(!may_step("active", true, true));
        assert!(!may_step("paused", false, true));
        assert!(!may_step("active", false, false));
    }

    #[test]
    fn rows() {
        assert_eq!(seconds_left(Some(10_000), 4_000), Some(6));
        assert_eq!(seconds_left(None, 4_000), None);
        assert_eq!(percent_used(10, 20), 50);
        assert_eq!(percent_used(30, 20), 100);
        assert_eq!(percent_used(1, 0), 100);
        let row = goal_row(&json!({"objective": "ship", "status": "active", "turns": 4, "maxTurns": 10}));
        assert_eq!(row["label"], "Working");
        assert_eq!(row["percent"], 40);
        let bare = goal_row(&json!({}));
        assert_eq!(bare["maxTurns"], GOAL_TURNS_DEFAULT);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1, 5_000).len(), 5);
    }
}
