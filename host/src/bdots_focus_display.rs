#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/CoucoudoroController.swift`: what the
//! work/rest timer says — the sentence on its pill for a few seconds after a phase changes, the clock
//! otherwise, and the paint it leaves behind when it is paused or ends.
//!
//! `bdots_focus_clock` holds the timer itself (phases, deadlines, ticks); this holds what it shows.
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// How long a phase change stays on the pill before the clock comes back (seconds).
pub const NOTICE_S: u64 = 4;

/// What the timer says when nothing is running.
pub const IDLE_LABEL: &str = "Focus";

/// The sentences a phase change shows.
pub const NOTICES: [&str; 2] = ["Work", "Rest"];

/// What a timer is doing, as the pill reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Display {
    /// "idle", "work" or "rest".
    pub phase: &'static str,
    pub paused: bool,
    /// When the running phase ends (ms), when it runs.
    pub deadline: Option<u64>,
    /// What is left while paused (ms).
    pub paused_remaining: Option<u64>,
    /// The phase that just started, while its sentence is fresh.
    pub notice: Option<&'static str>,
    /// Until when that sentence stays (ms).
    pub notice_until: Option<u64>,
}

impl Display {
    /// A timer that has not started.
    pub fn idle() -> Self {
        Display {
            phase: "idle",
            paused: false,
            deadline: None,
            paused_remaining: None,
            notice: None,
            notice_until: None,
        }
    }

    /// Whether a session is running (or paused).
    pub fn is_active(&self) -> bool {
        self.phase != "idle"
    }
}

/// The sentence a phase change shows.
pub fn notice_text(event: &str) -> &'static str {
    if event == "restStarts" { "Focus · Rest" } else { "Focus · Work" }
}

/// How long a notice stays on the pill, from now.
pub fn notice_until(now: u64) -> u64 {
    now.saturating_add(NOTICE_S * 1_000)
}

/// The banner on the pill, while the last phase change is still fresh.
pub fn banner(display: &Display, now: u64) -> Option<String> {
    let notice = display.notice?;
    if display.notice_until.is_some_and(|until| now < until) { Some(notice_text(notice).to_owned()) } else { None }
}

/// What is left of the phase (nothing while idle).
pub fn remaining(display: &Display, now: u64) -> Option<u64> {
    if display.paused {
        return display.paused_remaining;
    }
    if !display.is_active() {
        return None;
    }
    display.deadline.map(|deadline| deadline.saturating_sub(now))
}

/// What the pill shows: the sentence while it is fresh, else the clock, else the name.
pub fn pill_text(display: &Display, now: u64) -> String {
    if let Some(banner) = banner(display, now) {
        return banner;
    }
    match remaining(display, now) {
        Some(left) => crate::bdots_focus_clock::clock(left),
        None => IDLE_LABEL.to_owned(),
    }
}

/// The paint a paused timer leaves: one idle step that says it is paused.
pub fn paused_steps() -> Vec<&'static str> {
    vec!["Paused"]
}

/// The paint a running timer leaves after a resume: the phase's own word.
pub fn resume_steps(display: &Display, now: u64) -> Vec<String> {
    match banner(display, now) {
        Some(banner) => vec![banner],
        None => vec![if display.phase == "work" { "Work" } else { "Rest" }.to_owned()],
    }
}

/// Whether a settings change has to tick the timer: only while it runs and isn't paused (the running
/// phase keeps its deadline; the new lengths apply to the next one).
pub fn settings_tick_needed(display: &Display) -> bool {
    display.is_active() && !display.paused
}

/// Whether the timer should be polling: a session runs and isn't paused.
pub fn should_poll(display: &Display) -> bool {
    display.is_active() && !display.paused
}

/// When the single timer must fire: just after the deadline.
pub fn timer_fire_at(display: &Display) -> Option<u64> {
    if !should_poll(display) {
        return None;
    }
    display.deadline.map(|deadline| deadline.saturating_add(50))
}

/// The state out of a timer that was stopped: idle, with no notice.
pub fn after_end() -> Display {
    Display::idle()
}

/// How the card reads it: the pill's text and how far the phase is.
pub fn state(display: &Display, now: u64) -> Value {
    let left = remaining(display, now);
    json!({
        "phase": display.phase,
        "paused": display.paused,
        "active": display.is_active(),
        "pill": pill_text(display, now),
        "banner": banner(display, now),
        "left": left,
        "polling": should_poll(display),
    })
}

/// The line a card shows: what the pill says and whether it is paused.
pub fn display_line(display: &Display, now: u64) -> String {
    if !display.is_active() {
        return format!("{IDLE_LABEL}: not started");
    }
    if display.paused {
        return format!("Paused · {}", pill_text(display, now));
    }
    format!("{} · {}", if display.phase == "work" { "Working" } else { "Resting" }, pill_text(display, now))
}

/// The paint of the state a session starts in: the phase it just began.
pub fn start_steps(event: &str) -> Vec<String> {
    vec![notice_text(event).to_owned()]
}

/// The share of the phase that has run, as a whole percent (0 while idle).
pub fn elapsed_percent(display: &Display, now: u64, length_ms: u64) -> u32 {
    if !display.is_active() || length_ms == 0 {
        return 0;
    }
    let left = remaining(display, now).unwrap_or(0).min(length_ms);
    let used = length_ms - left;
    ((used.saturating_mul(100) / length_ms) as u32).min(100)
}

/// Whether the timer should stop on its own: the pill is no longer shown, or the phase has nothing left.
pub fn should_shut_down(pill_visible: bool, display: &Display, now: u64) -> bool {
    !pill_visible && (display.is_active() || display.deadline.is_some())
        || remaining(display, now) == Some(0) && display.paused
}

/// How a paused timer is announced, in words.
pub fn paused_line(display: &Display) -> String {
    if !display.paused {
        return String::new();
    }
    match remaining(display, 0) {
        Some(left) => format!("Paused · {}", crate::bdots_focus_clock::clock(left)),
        None => "Paused".to_owned(),
    }
}

/// Summary rows for the card.
pub fn summary(active: bool, paused: bool, notice: bool) -> Vec<(&'static str, String)> {
    vec![
        ("active", if active { "yes" } else { "no" }.to_owned()),
        ("paused", if paused { "yes" } else { "no" }.to_owned()),
        ("notice", if notice { "on" } else { "off" }.to_owned()),
        ("for", format!("{NOTICE_S} s")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running(deadline: u64) -> Display {
        Display { phase: "work", deadline: Some(deadline), ..Display::idle() }
    }

    #[test]
    fn constants() {
        assert_eq!(NOTICE_S, 4);
        assert_eq!(IDLE_LABEL, "Focus");
        assert_eq!(NOTICES.len(), 2);
        assert!(!Display::idle().is_active());
        assert_eq!(notice_text("restStarts"), "Focus · Rest");
        assert_eq!(notice_text("workStarts"), "Focus · Work");
    }

    #[test]
    fn notices_go_stale() {
        let until = notice_until(1_000);
        assert_eq!(until, 5_000);
        let display = Display { notice: Some("workStarts"), notice_until: Some(until), ..running(100_000) };
        assert_eq!(banner(&display, 1_500).as_deref(), Some("Focus · Work"));
        // the clock comes back when it goes stale
        assert!(banner(&display, 5_000).is_none());
        assert!(banner(&display, 9_000).is_none());
        // a notice with no deadline never shows
        let bare = Display { notice: Some("restStarts"), notice_until: None, ..Display::idle() };
        assert!(banner(&bare, 0).is_none());
    }

    #[test]
    fn what_is_left() {
        let display = running(10_000);
        assert_eq!(remaining(&display, 0), Some(10_000));
        assert_eq!(remaining(&display, 4_000), Some(6_000));
        assert_eq!(remaining(&display, 20_000), Some(0));
        assert_eq!(remaining(&Display::idle(), 0), None);
        // a pause freezes what is left
        let paused = Display { paused: true, paused_remaining: Some(3_000), ..display };
        assert_eq!(remaining(&paused, 50_000), Some(3_000));
    }

    #[test]
    fn the_pill() {
        let display = running(25 * 60_000);
        assert_eq!(pill_text(&display, 0), "25:00");
        assert_eq!(pill_text(&display, 60_000), "24:00");
        // a fresh notice wins over the clock
        let fresh = Display { notice: Some("restStarts"), notice_until: Some(2_000), ..display };
        assert_eq!(pill_text(&fresh, 1_000), "Focus · Rest");
        assert_eq!(pill_text(&fresh, 3_000), "24:00");
        // idle says nothing but its name
        assert_eq!(pill_text(&Display::idle(), 0), "Focus");
        // a paused timer shows what is frozen
        let paused = Display { paused: true, paused_remaining: Some(90_000), ..display };
        assert_eq!(pill_text(&paused, 50_000), "01:30");
    }

    #[test]
    fn the_paints() {
        let display = running(10_000);
        assert_eq!(paused_steps(), ["Paused"]);
        assert_eq!(resume_steps(&display, 0), ["Work"]);
        let resting = Display { phase: "rest", ..display.clone() };
        assert_eq!(resume_steps(&resting, 0), ["Rest"]);
        // a fresh notice is the paint
        let fresh = Display { notice: Some("workStarts"), notice_until: Some(2_000), ..display.clone() };
        assert_eq!(resume_steps(&fresh, 1_000), ["Focus · Work"]);
    }

    #[test]
    fn when_to_tick_and_poll() {
        let display = running(10_000);
        assert!(settings_tick_needed(&display));
        assert!(should_poll(&display));
        assert_eq!(timer_fire_at(&display), Some(10_050));
        // paused: neither, and no timer
        let paused = Display { paused: true, paused_remaining: Some(1_000), ..display.clone() };
        assert!(!settings_tick_needed(&paused));
        assert!(!should_poll(&paused));
        assert_eq!(timer_fire_at(&paused), None);
        // idle: neither
        assert!(!settings_tick_needed(&Display::idle()));
        assert!(!should_poll(&Display::idle()));
        assert_eq!(timer_fire_at(&Display::idle()), None);
        assert_eq!(after_end(), Display::idle());
    }

    #[test]
    fn words_and_state() {
        let display = running(10_000);
        assert_eq!(display_line(&display, 0), "Working · 00:10");
        assert_eq!(display_line(&Display::idle(), 0), "Focus: not started");
        let paused = Display { paused: true, paused_remaining: Some(60_000), ..display };
        assert_eq!(display_line(&paused, 0), "Paused · 01:00");
        let state = state(&display, 0);
        assert_eq!(state["pill"], "00:10");
        assert_eq!(state["polling"], true);
        assert_eq!(state(&Display::idle(), 0)["active"], false);
        assert_eq!(summary(true, false, true).len(), 4);
        assert_eq!(summary(false, false, false)[1].1, "no");
    }

    #[test]
    fn starting_and_elapsing() {
        assert_eq!(start_steps("workStarts"), ["Focus · Work"]);
        assert_eq!(start_steps("restStarts"), ["Focus · Rest"]);
        let display = running(10_000);
        assert_eq!(elapsed_percent(&display, 0, 10_000), 0);
        assert_eq!(elapsed_percent(&display, 2_500, 10_000), 25);
        assert_eq!(elapsed_percent(&display, 10_000, 10_000), 100);
        assert_eq!(elapsed_percent(&display, 20_000, 10_000), 100);
        assert_eq!(elapsed_percent(&Display::idle(), 0, 10_000), 0);
        assert_eq!(elapsed_percent(&display, 0, 0), 0);
    }

    #[test]
    fn pausing_and_shutting_down() {
        let display = running(10_000);
        assert_eq!(paused_line(&display), "");
        let paused = Display { paused: true, paused_remaining: Some(90_000), ..display.clone() };
        assert_eq!(paused_line(&paused), "Paused · 01:30");
        // a paused timer with nothing left announces it plain
        let empty = Display { paused: true, paused_remaining: Some(0), ..display.clone() };
        assert_eq!(paused_line(&empty), "Paused · 00:00");
        // hidden pill: it shuts down
        assert!(should_shut_down(false, &display, 0));
        assert!(!should_shut_down(true, &display, 0));
        // a paused timer whose time ran out also shuts down
        assert!(should_shut_down(true, &empty, 0));
        assert!(!should_shut_down(false, &Display::idle(), 0));
    }
}
