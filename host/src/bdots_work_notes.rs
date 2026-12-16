#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/notes.ts`
//! (Apache 2.0): the line AppuBot holds on what a bot sends while it works — a note at most so long,
//! never the same one twice in a turn, and no more than a loop would send. Only `botInsights` uses this.
//!
//! The original normalizes with `NFKC` before comparing; Rust's std has no case/width folding beyond
//! `to_lowercase`, so this port compares lowercased letters and digits (the same result for every
//! note people actually write).

use serde_json::{Value, json};

/// A note's length at most, in characters as people count them (code points).
pub const NOTE_MAX_CHARS: usize = 500;

/// How many one turn may send.
pub const TURN_MAX: usize = 30;

/// What a bot reads when a note came from a routine's scheduled run.
pub const ROUTINE_REASON: &str = "Not sent: this message came from one of the user's routines, on schedule, so nobody is waiting to hear how it goes. Carry on, and put everything the user should know in your reply at the end.";

/// What a bot reads when its note is too long.
pub const TOO_LONG_REASON: &str = "Not sent: too long for a message sent while you work (500 at most). Send the short version; the rest belongs in your reply at the end.";

/// What a bot reads when it repeats itself.
pub const SAME_REASON: &str =
    "Not sent: you already told the user exactly that. Carry on, and send another when there is something new to say.";

/// What a bot reads when it has sent far too many.
pub const TOO_MANY_REASON: &str = "Not sent: that is far more messages than one reply needs. Send no more: carry on with the job, and put the rest in your reply at the end.";

/// A note's length in characters as people count them.
pub fn chars(text: &str) -> usize {
    text.chars().count()
}

/// Whether a note is short enough.
pub fn fits(text: &str) -> bool {
    chars(text) <= NOTE_MAX_CHARS
}

/// What two notes are compared by: their letters and digits, whatever the case, spacing or punctuation.
pub fn note_key(text: &str) -> String {
    let mut key = String::with_capacity(text.len());
    let mut last_space = true;
    for ch in text.to_lowercase().chars() {
        if ch.is_alphanumeric() {
            key.push(ch);
            last_space = false;
        } else if !last_space {
            key.push(' ');
            last_space = true;
        }
    }
    let key = key.trim().to_owned();
    if key.is_empty() { text.trim().to_owned() } else { key }
}

/// Whether two notes say the same thing.
pub fn same_note(left: &str, right: &str) -> bool {
    note_key(left) == note_key(right)
}

/// A turn's note state: how many went out and the last one's key.
pub fn new_state() -> Value {
    json!({"sent": 0})
}

/// The state after a note went out.
pub fn state_after(state: &Value, text: &str) -> Value {
    let sent = state["sent"].as_u64().unwrap_or(0);
    json!({"sent": sent.saturating_add(1), "last": note_key(text)})
}

/// Whether the user wrote mid-job and the answer is still owed.
pub fn is_owed(state: &Value) -> bool {
    state["owed"].as_bool() == Some(true)
}

/// The state with the answer owed (it goes out whatever the count says).
pub fn mark_owed(state: &Value) -> Value {
    let mut next = state.clone();
    next["owed"] = Value::Bool(true);
    next
}

/// The state with the answer no longer owed.
pub fn clear_owed(state: &Value) -> Value {
    let mut next = state.clone();
    next["owed"] = Value::Bool(false);
    next
}

/// The notes still allowed this turn.
pub fn remaining(state: &Value) -> u64 {
    (TURN_MAX as u64).saturating_sub(state["sent"].as_u64().unwrap_or(0))
}

/// Whether the turn has used its notes up.
pub fn used_up(state: &Value) -> bool {
    remaining(state) == 0
}

/// Why a note may not go out, if it may not (`takeNote`'s checks, in order).
pub fn refusal(state: &Value, text: &str) -> Option<&'static str> {
    if !fits(text) {
        return Some(TOO_LONG_REASON);
    }
    if state["last"].as_str().is_some_and(|last| last == note_key(text)) {
        return Some(SAME_REASON);
    }
    if !is_owed(state) && used_up(state) {
        return Some(TOO_MANY_REASON);
    }
    None
}

/// Whether a note may go out now, and the state when it may (`takeNote`).
pub fn take_note(state: &Value, text: &str) -> Value {
    if let Some(reason) = refusal(state, text) {
        return json!({"ok": false, "reason": reason});
    }
    let state = if is_owed(state) { clear_owed(state) } else { state.clone() };
    json!({"ok": true, "state": state_after(&state, text)})
}

/// Whether a note on a routine's scheduled run is refused.
pub fn routine_refused(scheduled: bool) -> bool {
    scheduled
}

/// What a bot reads when it may not send on a routine run.
pub fn routine_reason() -> &'static str {
    ROUTINE_REASON
}

/// A note row for the card.
pub fn note_row(text: &str, sent: u64) -> Value {
    json!({
        "key": note_key(text),
        "chars": chars(text),
        "sent": sent,
        "fits": fits(text),
        "remaining": (TURN_MAX as u64).saturating_sub(sent),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(sent: u64, owed: bool) -> Vec<(&'static str, String)> {
    vec![
        ("sent", count_label(usize::try_from(sent).unwrap_or(usize::MAX))),
        ("left", count_label(usize::try_from(remaining(&json!({"sent": sent}))).unwrap_or(usize::MAX))),
        ("max", count_label(NOTE_MAX_CHARS)),
        ("owed", if owed { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys() {
        assert_eq!(NOTE_MAX_CHARS, 500);
        assert_eq!(TURN_MAX, 30);
        assert_eq!(note_key("Hello,   World!"), "hello world");
        assert_eq!(note_key("  spikes  "), "spikes");
        assert_eq!(note_key("a"), "a");
        assert_eq!(note_key("!!!"), "!!!");
        assert_eq!(note_key("Café 1"), "café 1");
        assert!(same_note("Done: it's ready.", "done its READY"));
        assert!(!same_note("Done", "Done and dusted"));
        assert_eq!(chars("héllo"), 5);
        assert_eq!(chars("🙂🙂"), 2);
        assert!(fits(&"x".repeat(NOTE_MAX_CHARS)));
        assert!(!fits(&"x".repeat(NOTE_MAX_CHARS + 1)));
    }

    #[test]
    fn taking() {
        let fresh = new_state();
        assert_eq!(fresh["sent"], 0);
        let taken = take_note(&fresh, "First note");
        assert_eq!(taken["ok"], true);
        assert_eq!(taken["state"]["sent"], 1);
        assert_eq!(taken["state"]["last"], "first note");
        let state = taken["state"].clone();
        let again = take_note(&state, "First   note!");
        assert_eq!(again["ok"], false);
        assert_eq!(again["reason"], SAME_REASON);
        let long = take_note(&fresh, &"x".repeat(NOTE_MAX_CHARS + 1));
        assert_eq!(long["ok"], false);
        assert_eq!(long["reason"], TOO_LONG_REASON);
        let spent = json!({"sent": TURN_MAX, "last": "x"});
        let more = take_note(&spent, "new words");
        assert_eq!(more["ok"], false);
        assert_eq!(more["reason"], TOO_MANY_REASON);
        let owed = mark_owed(&spent);
        let owed_taken = take_note(&owed, "the answer");
        assert_eq!(owed_taken["ok"], true);
        assert_eq!(owed_taken["state"]["sent"], TURN_MAX + 1);
        assert_eq!(owed_taken["state"]["owed"], false);
        assert!(used_up(&spent));
        assert!(!used_up(&fresh));
        assert_eq!(remaining(&fresh), TURN_MAX as u64);
        assert_eq!(remaining(&json!({"sent": 5})), 25);
        assert!(is_owed(&owed));
        assert!(!is_owed(&clear_owed(&owed)));
    }

    #[test]
    fn routines() {
        assert!(routine_refused(true));
        assert!(!routine_refused(false));
        assert!(routine_reason().starts_with("Not sent:"));
        assert!(ROUTINE_REASON.contains("routines"));
        let row = note_row("Hello there", 2);
        assert_eq!(row["key"], "hello there");
        assert_eq!(row["chars"], 11);
        assert_eq!(row["remaining"], 28);
        assert_eq!(row["fits"], true);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, false).len(), 4);
        assert_eq!(summary(0, true)[3].1, "yes");
    }
}
