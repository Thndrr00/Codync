#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/island/fsm.ts`: the island's open/close state
//! machine — transitions, delays and hover/alert rules. Only `botInsights` calls this.

use serde_json::{Value, json};

/// States of the island FSM (FsmState).
pub const FSM_STATES: [&str; 4] = ["hidden", "petit", "home", "coucou"];

/// Default delay from home to petit, in seconds (homeDelay).
pub const HOME_DELAY: f64 = 15.0;

/// Delay from petit to hidden, in seconds (petitToHiddenDelay).
pub const PETIT_DELAY: f64 = 60.0;

/// Greeting auto-collapse delay, in seconds.
pub const GREET_AUTO_DELAY: f64 = 0.6;

/// Greeting hover-collapse delay, in seconds.
pub const GREET_HOVER_DELAY: f64 = 10.0;

/// Grace period after the pointer leaves a hover-opened island.
pub const HOVER_CLOSE_DELAY: f64 = 0.6;

/// Rest time on the compact island before Open on hover fires.
pub const HOVER_OPEN_DELAY: f64 = 0.5;

/// Whether a delay is usable (Number.isFinite && >= 0).
pub fn valid_delay(seconds: f64) -> bool {
    seconds.is_finite() && seconds >= 0.0
}

/// Whether a transition changes the state.
pub fn changes(from: &str, to: &str) -> bool {
    from != to
}

/// Apply a transition, returning the resulting state.
pub fn transition(from: &str, to: &str) -> &str {
    if changes(from, to) { to } else { from }
}

/// State reached on mouse enter.
pub fn mouse_entered(state: &str, open_on_hover: bool, pinned: bool) -> &str {
    match state {
        "hidden" | "petit" => "petit",
        "coucou" if !open_on_hover || pinned => "coucou",
        _ => state,
    }
}

/// State reached on mouse leave.
pub fn mouse_left(state: &str, pinned: bool) -> &str {
    match state {
        "hidden" => "hidden",
        "petit" if pinned => "petit",
        "petit" => "petit",
        "home" if pinned => "home",
        "home" => "home",
        "coucou" => "petit",
        _ => state,
    }
}

/// State reached on a click on the compact island.
pub fn clicked(state: &str) -> &str {
    if state == "petit" { "home" } else { state }
}

/// Whether a heartbeat can fold the island (pinned blocks it).
pub fn can_collapse(state: &str, pinned: bool) -> bool {
    !pinned && (state == "home" || state == "petit" || state == "coucou")
}

/// Delay used to collapse a home island, in seconds.
pub fn collapse_delay(by_hover: bool, home_delay: f64) -> f64 {
    if by_hover { HOVER_CLOSE_DELAY } else { home_delay }
}

/// Due time of a collapse on the performance clock, in milliseconds.
pub fn collapse_due(now_ms: f64, delay_seconds: f64) -> f64 {
    now_ms + delay_seconds * 1_000.0
}

/// Whether a countdown has elapsed.
pub fn elapsed(now_ms: f64, due_ms: Option<f64>) -> bool {
    due_ms.is_some_and(|due| now_ms >= due)
}

/// Whether the island stays open while a card waits for an answer (isHeldOpen).
pub fn held_open(pinned: bool, state: &str) -> bool {
    pinned && (state == "petit" || state == "home")
}

/// State after a reveal from hidden.
pub fn reveal(state: &str) -> &str {
    if state == "hidden" { "petit" } else { state }
}

/// State after an explicit close (forcePetit / forceHidden).
pub fn force(state: &str, target: &str) -> &str {
    if FSM_STATES.contains(&target) { target } else { state }
}

/// Whether a hover-opened island became user-owned after an interaction.
pub fn user_interacted(by_hover: bool) -> bool {
    !by_hover
}

/// A summary of a machine state for the card.
pub fn machine(state: &str, open_on_hover: bool, pinned: bool) -> Value {
    json!({
        "state": state,
        "openOnHover": open_on_hover,
        "pinned": pinned,
        "hoverDelay": if open_on_hover { HOVER_CLOSE_DELAY } else { HOME_DELAY },
    })
}

/// One line describing a state (fsmLine).
pub fn fsm_line(state: &str, pinned: bool) -> String {
    format!("{state} · {}", if pinned { "pinned" } else { "free" })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(states: usize, delays: usize, collapses: usize, pinned: bool) -> Vec<(&'static str, String)> {
    vec![
        ("states", count_label(states)),
        ("delays", count_label(delays)),
        ("collapses", count_label(collapses)),
        ("pinned", if pinned { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_transitions() {
        assert_eq!(FSM_STATES.len(), 4);
        assert_eq!(HOME_DELAY, 15.0);
        assert_eq!(PETIT_DELAY, 60.0);
        assert_eq!(GREET_AUTO_DELAY, 0.6);
        assert_eq!(GREET_HOVER_DELAY, 10.0);
        assert_eq!(HOVER_CLOSE_DELAY, 0.6);
        assert_eq!(HOVER_OPEN_DELAY, 0.5);
        assert!(valid_delay(0.0));
        assert!(valid_delay(1.5));
        assert!(!valid_delay(-1.0));
        assert!(!valid_delay(f64::NAN));
        assert!(changes("hidden", "petit"));
        assert!(!changes("home", "home"));
        assert_eq!(transition("hidden", "petit"), "petit");
        assert_eq!(transition("home", "home"), "home");
    }

    #[test]
    fn inputs() {
        assert_eq!(mouse_entered("hidden", false, false), "petit");
        assert_eq!(mouse_entered("petit", false, false), "petit");
        assert_eq!(mouse_entered("home", false, false), "home");
        assert_eq!(mouse_left("coucou", false), "petit");
        assert_eq!(mouse_left("petit", true), "petit");
        assert_eq!(clicked("petit"), "home");
        assert_eq!(clicked("home"), "home");
        assert_eq!(reveal("hidden"), "petit");
        assert_eq!(reveal("home"), "home");
        assert_eq!(force("home", "hidden"), "hidden");
        assert_eq!(force("home", "bad"), "home");
        assert!(user_interacted(true));
        assert!(!user_interacted(false));
    }

    #[test]
    fn timers() {
        assert!(can_collapse("home", false));
        assert!(!can_collapse("home", true));
        assert!(!can_collapse("hidden", false));
        assert_eq!(collapse_delay(false, HOME_DELAY), 15.0);
        assert_eq!(collapse_delay(true, HOME_DELAY), HOVER_CLOSE_DELAY);
        assert_eq!(collapse_due(1_000.0, 0.6), 1_600.0);
        assert!(elapsed(2_000.0, Some(1_600.0)));
        assert!(!elapsed(1_000.0, Some(1_600.0)));
        assert!(!elapsed(2_000.0, None));
        assert!(held_open(true, "petit"));
        assert!(!held_open(false, "home"));
    }

    #[test]
    fn presentation() {
        let machine = machine("home", false, true);
        assert_eq!(machine["state"], "home");
        assert_eq!(machine["hoverDelay"], HOME_DELAY);
        assert!(fsm_line("home", true).contains("pinned"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(4, 6, 3, true).len(), 4);
    }
}
