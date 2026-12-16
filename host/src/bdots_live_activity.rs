#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/MochiLiveActivity.swift`: the Live Activity on the
//! Lock Screen and in the Dynamic Island while the Mac is locked and an agent is working.
//!
//! The compact island only has room for a couple of characters next to the camera, so each tone has its own:
//! a check when done, "?" for a question, "!" for a failure, and the step count while it works. Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// The tones a live activity reads with.
pub const TONES: [&str; 5] = ["waiting", "question", "error", "done", "working"];

/// The face the compact island shows for each tone.
pub const COMPACT: [(&str, &str); 5] =
    [("waiting", "OK?"), ("question", "?"), ("error", "!"), ("done", "✓"), ("working", "…")];

/// The colour each tone takes.
pub const COLOURS: [(&str, &str); 5] =
    [("waiting", "orange"), ("question", "cyan"), ("error", "red"), ("done", "green"), ("working", "white")];

/// How many steps the bar draws, at most.
pub const MAX_STEPS: usize = 12;

/// The text the compact island shows when nothing else fits.
pub const QUIET_TEXT: &str = "…";

/// The colour of an unknown tone.
pub const FALLBACK_COLOUR: &str = "white";

/// Something the Live Activity shows.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    /// "waiting", "question", "error", "done" or "working".
    pub tone: String,
    pub agent: String,
    pub status: String,
    /// How many steps have run, and how many there are.
    pub step_index: usize,
    pub step_count: usize,
    /// How many other sessions wait behind this one.
    pub others: usize,
    /// When the work started (milliseconds), for the timer.
    pub since: Option<u64>,
    /// The approval to answer, when the tone waits on one.
    pub approval: Option<String>,
}

impl State {
    /// A live activity for an agent that is working.
    pub fn working(agent: &str, steps: usize) -> Self {
        State {
            tone: "working".to_owned(),
            agent: agent.to_owned(),
            status: String::new(),
            step_index: 0,
            step_count: steps,
            others: 0,
            since: None,
            approval: None,
        }
    }

    /// Whether the work is running (not waiting, not done).
    pub fn is_active(&self) -> bool {
        matches!(self.tone.as_str(), "working")
    }
}

/// The colour a tone takes.
pub fn tone_colour(tone: &str) -> &'static str {
    COLOURS.iter().find(|(known, _)| *known == tone).map_or(FALLBACK_COLOUR, |(_, colour)| *colour)
}

/// The couple of characters the compact island shows next to the camera: a word for a tone that waits, else
/// the step count, else a dot.
pub fn compact_text(tone: &str, step_index: usize, step_count: usize) -> String {
    if let Some((_, text)) = COMPACT.iter().find(|(known, _)| *known == tone) {
        if tone != "working" {
            return (*text).to_owned();
        }
    }
    if step_count > 0 {
        return format!("{}/{}", (step_index + 1).min(step_count), step_count);
    }
    QUIET_TEXT.to_owned()
}

/// How many steps the bar draws.
pub fn bar_steps(step_count: usize) -> usize {
    step_count.min(MAX_STEPS)
}

/// Whether a step of the bar is filled: the ones up to the current step.
pub fn step_filled(step: usize, step_index: usize) -> bool {
    step <= step_index
}

/// The steps the bar draws, filled or not, at most twelve.
pub fn bar(step_index: usize, step_count: usize) -> Vec<bool> {
    (0..bar_steps(step_count)).map(|step| step_filled(step, step_index)).collect()
}

/// Whether the approval buttons show in the expanded island: only when it waits on one.
pub fn shows_approval(tone: &str, approval: Option<&str>) -> bool {
    tone == "waiting" && approval.is_some_and(|fingerprint| !fingerprint.is_empty())
}

/// Whether the timer shows: only while the work runs, and only with a start.
pub fn shows_timer(tone: &str, since: Option<u64>) -> bool {
    tone == "working" && since.is_some()
}

/// The line the Lock Screen shows: the agent, then its status.
pub fn lock_line(state: &State) -> String {
    if state.status.is_empty() {
        return state.agent.clone();
    }
    format!("{} · {}", state.agent, state.status)
}

/// How the expanded island reads: the agent and its status, with the others behind it.
pub fn expanded_line(state: &State) -> String {
    let base = lock_line(state);
    if state.others == 0 {
        return base;
    }
    format!("{base} (+{})", state.others)
}

/// The line a card shows: the agent and what the island shows next to the camera.
pub fn activity_line(state: &State) -> String {
    format!("{} · {}", state.agent, compact_text(&state.tone, state.step_index, state.step_count))
}

/// Summary rows for the card.
pub fn summary(state: &State) -> Vec<(&'static str, String)> {
    vec![
        ("tone", state.tone.clone()),
        ("steps", format!("{}/{}", state.step_index, state.step_count)),
        ("others", state.others.to_string()),
        ("approval", if state.approval.is_some() { "yes" } else { "no" }.to_owned()),
    ]
}

/// The state the card reads.
pub fn state_view(state: &State) -> Value {
    json!({
        "tone": state.tone,
        "colour": tone_colour(&state.tone),
        "compact": compact_text(&state.tone, state.step_index, state.step_count),
        "active": state.is_active(),
        "bar": bar(state.step_index, state.step_count),
        "approval": shows_approval(&state.tone, state.approval.as_deref()),
        "timer": shows_timer(&state.tone, state.since),
        "others": state.others,
        "line": activity_line(state),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(TONES.len(), 5);
        assert_eq!(COMPACT.len(), 5);
        assert_eq!(COLOURS.len(), 5);
        assert_eq!(MAX_STEPS, 12);
        assert_eq!(QUIET_TEXT, "…");
        assert_eq!(FALLBACK_COLOUR, "white");
    }

    #[test]
    fn the_colours_by_tone() {
        assert_eq!(tone_colour("waiting"), "orange");
        assert_eq!(tone_colour("question"), "cyan");
        assert_eq!(tone_colour("error"), "red");
        assert_eq!(tone_colour("done"), "green");
        assert_eq!(tone_colour("working"), "white");
        assert_eq!(tone_colour("nope"), FALLBACK_COLOUR);
    }

    #[test]
    fn a_few_characters_next_to_the_camera() {
        assert_eq!(compact_text("waiting", 0, 5), "OK?");
        assert_eq!(compact_text("question", 0, 5), "?");
        assert_eq!(compact_text("error", 0, 5), "!");
        assert_eq!(compact_text("done", 0, 5), "✓");
        // working shows the step it is on
        assert_eq!(compact_text("working", 0, 5), "1/5");
        assert_eq!(compact_text("working", 3, 5), "4/5");
        // a step index past the end never claims a step it does not have
        assert_eq!(compact_text("working", 9, 5), "5/5");
        // nothing to count yet
        assert_eq!(compact_text("working", 0, 0), QUIET_TEXT);
        // a tone nobody named is treated as working
        assert_eq!(compact_text("nope", 0, 3), "1/3");
    }

    #[test]
    fn the_steps_bar() {
        assert_eq!(bar_steps(3), 3);
        assert_eq!(bar_steps(12), 12);
        // never more than twelve, however many steps there are
        assert_eq!(bar_steps(40), MAX_STEPS);
        assert!(step_filled(0, 0));
        assert!(step_filled(2, 3));
        assert!(!step_filled(3, 2));
        // two steps of four done
        assert_eq!(bar(1, 4), [true, true, false, false]);
        assert_eq!(bar(0, 0), Vec::<bool>::new());
        assert_eq!(bar(0, 40).len(), MAX_STEPS);
    }

    #[test]
    fn when_the_approval_buttons_show() {
        assert!(shows_approval("waiting", Some("abc")));
        // waiting with nothing to answer: no buttons
        assert!(!shows_approval("waiting", None));
        assert!(!shows_approval("waiting", Some("")));
        // another tone never shows them
        assert!(!shows_approval("working", Some("abc")));
        assert!(!shows_approval("done", Some("abc")));
    }

    #[test]
    fn when_the_timer_shows() {
        assert!(shows_timer("working", Some(1_000)));
        assert!(!shows_timer("working", None));
        // a finished or waiting activity stops the clock
        assert!(!shows_timer("done", Some(1_000)));
        assert!(!shows_timer("waiting", Some(1_000)));
    }

    #[test]
    fn the_lines() {
        let mut state = State::working("Claude Code", 3);
        assert!(state.is_active());
        assert_eq!(lock_line(&state), "Claude Code");
        state.status = "Running the tests".to_owned();
        assert_eq!(lock_line(&state), "Claude Code · Running the tests");
        assert_eq!(expanded_line(&state), "Claude Code · Running the tests");
        state.others = 2;
        assert_eq!(expanded_line(&state), "Claude Code · Running the tests (+2)");
        assert_eq!(activity_line(&state), "Claude Code · 1/3");
    }

    #[test]
    fn a_state_that_is_not_working() {
        let mut state = State::working("Claude Code", 0);
        state.tone = "done".to_owned();
        assert!(!state.is_active());
        let view = state_view(&state);
        assert_eq!(view["active"], false);
        assert_eq!(view["compact"], "✓");
        assert_eq!(view["colour"], "green");
    }

    #[test]
    fn words_and_state() {
        let mut state = State::working("Claude Code", 4);
        state.step_index = 1;
        state.since = Some(1_000);
        let view = state_view(&state);
        assert_eq!(view["tone"], "working");
        assert_eq!(view["compact"], "2/4");
        assert_eq!(view["active"], true);
        assert_eq!(view["timer"], true);
        assert_eq!(view["approval"], false);
        assert_eq!(view["bar"], json!([true, true, false, false]));
        assert_eq!(view["line"], "Claude Code · 2/4");
        assert_eq!(summary(&state).len(), 4);
        assert_eq!(summary(&state)[2].1, "0");
        // a waiting one with an approval shows the buttons
        let mut waiting = State::working("Claude Code", 0);
        waiting.tone = "waiting".to_owned();
        waiting.approval = Some("fp".to_owned());
        let view = state_view(&waiting);
        assert_eq!(view["approval"], true);
        assert_eq!(view["timer"], false);
        assert_eq!(summary(&waiting)[3].1, "yes");
    }
}
