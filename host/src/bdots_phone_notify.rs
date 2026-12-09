#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/Phone/AgentNotifier.swift`: the phone's
//! notifications for what happens on the Mac while the app is in the background — an agent finished or
//! failed, or asks a question.
//!
//! Three rules matter. Each event is notified **once**: the session's last state is kept, so an app woken by
//! a push still sees only what changed. Nothing older than ten minutes is announced. And inside the quiet
//! hours only what waits on the person (an approval, a question) may make a sound. Only `botInsights` uses
//! this.

use serde_json::{Value, json};

/// How old an event may be and still be announced (milliseconds).
pub const FRESH_MS: u64 = 10 * 60_000;

/// The quiet hours, as minutes after midnight when nobody chose.
pub const QUIET_FROM: u32 = 22 * 60;
pub const QUIET_TO: u32 = 8 * 60;

/// How many questions keep a category of their own, so the phone can offer their choices.
pub const QUESTION_CATEGORIES: usize = 3;

/// The most choices a notification offers (a longer list is answered in the app).
pub const MAX_PICKS: usize = 4;

/// The fixed categories and their actions.
pub const APPROVAL_CATEGORY: &str = "COUCOU_APPROVAL";
pub const ALLOW: &str = "COUCOU_ALLOW";
pub const REVIEW: &str = "COUCOU_REVIEW";
pub const DENY: &str = "COUCOU_DENY";
pub const DONE_REPLY_CATEGORY: &str = "COUCOU_DONE_REPLY";
pub const DONE_CATEGORY: &str = "COUCOU_DONE";
pub const REPLY: &str = "COUCOU_REPLY";
pub const QUESTION_CATEGORY: &str = "COUCOU_QUESTION";
pub const PICK_PREFIX: &str = "COUCOU_PICK_";

/// Whether the app announces an agent finishing (on unless turned off).
pub fn notify_done(given: Option<bool>) -> bool {
    given.unwrap_or(true)
}

/// Whether the phone plays Mochi's own sounds (on unless turned off).
pub fn mochi_sounds(given: Option<bool>) -> bool {
    given.unwrap_or(true)
}

/// Whether a moment falls inside the quiet hours. A window that ends where it starts is no window at all.
pub fn is_quiet(enabled: bool, from: u32, to: u32, minute_of_day: u32) -> bool {
    if !enabled || from == to {
        return false;
    }
    let now = minute_of_day % (24 * 60);
    if from < to { now >= from && now < to } else { now >= from || now < to }
}

/// Whether an event may make a sound: outside the quiet hours, or when it waits on the person.
pub fn may_sound(quiet: bool, waits_on_person: bool) -> bool {
    !quiet || waits_on_person
}

/// Whether an event is fresh enough to announce.
pub fn is_fresh(updated_at: u64, now: u64) -> bool {
    now.saturating_sub(updated_at) < FRESH_MS
}

/// The state a session was in, as the notifier keys it.
pub fn state_key(state: &str, question_fingerprint: &str) -> String {
    match state {
        "finished" => "finished".to_owned(),
        "error" => "error".to_owned(),
        _ if question_fingerprint.is_empty() => state.to_owned(),
        _ => format!("q-{question_fingerprint}"),
    }
}

/// What a session brought, if anything: a finished turn, a failure, or a question.
pub fn event_of(
    before: Option<&str>,
    state: &str,
    question_fingerprint: &str,
    updated_at: u64,
    now: u64,
) -> Option<&'static str> {
    let key = state_key(state, question_fingerprint);
    if before == Some(key.as_str()) || !is_fresh(updated_at, now) {
        return None;
    }
    if key.starts_with("q-") {
        return Some("question");
    }
    match key.as_str() {
        "finished" => Some("finished"),
        "error" => Some("failed"),
        _ => None,
    }
}

/// The category a question's notification carries, or nothing when it must be answered in the app: several
/// questions, several choices at once, or more than four options.
pub fn question_category(fingerprint: &str, questions: usize, multi_select: bool, options: usize) -> Option<String> {
    if questions != 1 || multi_select || options > MAX_PICKS {
        return None;
    }
    Some(format!("COUCOU_Q_{}", fingerprint.chars().take(16).collect::<String>()))
}

/// The categories kept: the newest few, so the phone does not grow them for ever.
pub fn kept_categories(existing: &[String], added: &str) -> Vec<String> {
    let mut out: Vec<String> = existing.iter().filter(|id| id.as_str() != added).cloned().collect();
    out.push(added.to_owned());
    let start = out.len().saturating_sub(QUESTION_CATEGORIES);
    out[start..].to_vec()
}

/// The choice an action identifier names, when it names one.
pub fn pick_of(identifier: &str) -> Option<usize> {
    identifier.strip_prefix(PICK_PREFIX)?.parse().ok()
}

/// The identifier of a choice.
pub fn pick_id(index: usize) -> String {
    format!("{PICK_PREFIX}{index}")
}

/// The line a card shows: how many events were announced and how many stayed silent.
pub fn notify_line(announced: usize, silenced: usize) -> String {
    if announced == 0 && silenced == 0 {
        return "Nothing to announce".to_owned();
    }
    if silenced == 0 {
        return format!("{announced} announced");
    }
    format!("{announced} announced · {silenced} silent")
}

/// Summary rows for the card.
pub fn summary(announced: usize, silenced: usize, quiet: bool) -> Vec<(&'static str, String)> {
    vec![
        ("announced", announced.to_string()),
        ("silent", silenced.to_string()),
        ("quiet", if quiet { "on" } else { "off" }.to_owned()),
        ("fresh", format!("{} min", FRESH_MS / 60_000)),
    ]
}

/// The state the card reads.
pub fn state(events: &[(&str, bool)], quiet: bool, enabled: bool) -> Value {
    let announced = events.iter().filter(|(_, sound)| may_sound(quiet, *sound)).count();
    let silenced = events.len() - announced;
    let waiting = events.iter().filter(|(_, sound)| *sound).count();
    json!({
        "quiet": quiet,
        "enabled": enabled,
        "announced": announced,
        "silenced": silenced,
        "waiting": waiting,
        "line": notify_line(announced, silenced),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: u64 = 60_000;

    #[test]
    fn constants() {
        assert_eq!(FRESH_MS, 600_000);
        assert_eq!((QUIET_FROM, QUIET_TO), (1_320, 480));
        assert_eq!(QUESTION_CATEGORIES, 3);
        assert_eq!(MAX_PICKS, 4);
        assert_eq!(APPROVAL_CATEGORY, "COUCOU_APPROVAL");
        assert_eq!(PICK_PREFIX, "COUCOU_PICK_");
    }

    #[test]
    fn the_defaults_are_on() {
        assert!(notify_done(None));
        assert!(notify_done(Some(true)));
        assert!(!notify_done(Some(false)));
        assert!(mochi_sounds(None));
        assert!(!mochi_sounds(Some(false)));
    }

    #[test]
    fn the_quiet_hours() {
        // 22:00 to 08:00 crosses midnight
        let from = QUIET_FROM;
        let to = QUIET_TO;
        assert!(is_quiet(true, from, to, 22 * 60));
        assert!(is_quiet(true, from, to, 23 * 60));
        assert!(is_quiet(true, from, to, 0));
        assert!(is_quiet(true, from, to, 7 * 60 + 59));
        // 08:00 is already out
        assert!(!is_quiet(true, from, to, 8 * 60));
        assert!(!is_quiet(true, from, to, 12 * 60));
        // off means never
        assert!(!is_quiet(false, from, to, 23 * 60));
        // a window that starts where it ends is no window
        assert!(!is_quiet(true, 600, 600, 600));
        // a daytime window works too
        assert!(is_quiet(true, 9 * 60, 17 * 60, 12 * 60));
        assert!(!is_quiet(true, 9 * 60, 17 * 60, 20 * 60));
        // a minute past midnight never escapes the day
        assert!(!is_quiet(true, from, to, 24 * 60 + 12 * 60));
    }

    #[test]
    fn what_may_make_a_sound() {
        // no quiet hours: everything
        assert!(may_sound(false, false));
        assert!(may_sound(false, true));
        // quiet: only what waits on the person
        assert!(!may_sound(true, false));
        assert!(may_sound(true, true));
    }

    #[test]
    fn only_fresh_events_are_announced() {
        assert!(is_fresh(0, FRESH_MS - 1));
        assert!(!is_fresh(0, FRESH_MS));
        assert!(!is_fresh(0, FRESH_MS * 3));
    }

    #[test]
    fn the_state_keys() {
        assert_eq!(state_key("finished", ""), "finished");
        assert_eq!(state_key("error", ""), "error");
        assert_eq!(state_key("working", ""), "working");
        // a question is keyed by its fingerprint, so a new question is a new key
        assert_eq!(state_key("question", "abc"), "q-abc");
        assert_eq!(state_key("question", "def"), "q-def");
    }

    #[test]
    fn what_a_session_brings() {
        // the same state again says nothing
        assert_eq!(event_of(Some("finished"), "finished", "", 0, 1_000), None);
        // a change does
        assert_eq!(event_of(Some("working"), "finished", "", 0, 1_000), Some("finished"));
        assert_eq!(event_of(Some("working"), "error", "", 0, 1_000), Some("failed"));
        // a new question
        assert_eq!(event_of(Some("working"), "question", "abc", 0, 1_000), Some("question"));
        // and the same question is not announced twice
        assert_eq!(event_of(Some("q-abc"), "question", "abc", 0, 1_000), None);
        // an old event is not announced at all
        assert_eq!(event_of(None, "finished", "", 0, FRESH_MS), None);
        // a working session brings nothing
        assert_eq!(event_of(None, "working", "", 0, 1_000), None);
    }

    #[test]
    fn when_a_question_gets_its_own_buttons() {
        // a single question with four choices: its own category
        let id = question_category("abcdef1234567890extra", 1, false, 4).unwrap();
        assert_eq!(id, "COUCOU_Q_abcdef1234567890");
        // several questions are answered in the app
        assert!(question_category("abc", 2, false, 2).is_none());
        // so is a several-choice question
        assert!(question_category("abc", 1, true, 2).is_none());
        // and one with too many options
        assert!(question_category("abc", 1, false, MAX_PICKS + 1).is_none());
    }

    #[test]
    fn only_the_newest_categories_stay() {
        let existing = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
        let kept = kept_categories(&existing, "d");
        assert_eq!(kept, ["b", "c", "d"]);
        // adding one already there moves it to the end without repeating
        let kept = kept_categories(&kept, "b");
        assert_eq!(kept, ["c", "d", "b"]);
        assert_eq!(kept.len(), QUESTION_CATEGORIES);
        // from nothing
        assert_eq!(kept_categories(&[], "a"), ["a"]);
    }

    #[test]
    fn reading_a_chosen_option() {
        assert_eq!(pick_of("COUCOU_PICK_2"), Some(2));
        assert_eq!(pick_of("COUCOU_PICK_0"), Some(0));
        assert_eq!(pick_of("COUCOU_ALLOW"), None);
        assert_eq!(pick_of("COUCOU_PICK_x"), None);
        assert_eq!(pick_id(3), "COUCOU_PICK_3");
    }

    #[test]
    fn words_and_state() {
        assert_eq!(notify_line(0, 0), "Nothing to announce");
        assert_eq!(notify_line(3, 0), "3 announced");
        assert_eq!(notify_line(2, 1), "2 announced · 1 silent");
        // quiet: only the ones waiting on the person are announced
        let events = [("finished", false), ("question", true), ("failed", false)];
        let state = state(&events, true, true);
        assert_eq!(state["announced"], 1);
        assert_eq!(state["silenced"], 2);
        assert_eq!(state["waiting"], 1);
        assert_eq!(state["line"], "1 announced · 2 silent");
        // not quiet: all three
        assert_eq!(state(&events, false, true)["announced"], 3);
        assert_eq!(summary(2, 1, true).len(), 4);
        assert_eq!(summary(2, 1, true)[2].1, "on");
    }
}
