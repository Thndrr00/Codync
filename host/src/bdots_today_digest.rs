#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/todayDigest.ts`
//! (Apache 2.0): the once-a-day morning digest — its hour, how often it looks, the day it last went
//! out, what it counts and what it says. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The hour of the morning the digest goes out from.
pub const DIGEST_HOUR: u64 = 9;

/// How often the digest is looked at.
pub const CHECK_MS: u64 = 10 * 60_000;

/// The first look after launch, so a computer asleep at nine catches up.
pub const FIRST_CHECK_MS: u64 = 60_000;

/// Longest digest body.
pub const BODY_MAX: usize = 280;

/// A day with neither chats that need the person nor bots that finished says nothing.
pub fn should_send(enabled: bool, hour: u64, last_day: Option<&str>, today: &str, needs: usize, done: usize) -> bool {
    enabled && hour >= DIGEST_HOUR && last_day != Some(today) && (needs > 0 || done > 0)
}

/// The key a day is remembered by (no zero padding, as AppuBot writes it).
pub fn day_key(year: i64, month: i64, day: i64) -> String {
    format!("{year}-{month}-{day}")
}

/// The part of the day a moment is in, from its hour.
pub fn hour_of(hour: u64) -> &'static str {
    match hour {
        0..=4 => "night",
        5..=11 => "morning",
        12..=17 => "afternoon",
        _ => "evening",
    }
}

/// Whether a moment is past the digest hour.
pub fn past_hour(hour: u64) -> bool {
    hour >= DIGEST_HOUR
}

/// Whether a thread still needs the person: waiting on a permission, asking a question or paused on a goal.
pub fn needs_person(waiting: bool, goal_paused: bool) -> bool {
    waiting || goal_paused
}

/// Whether a thread finished something in the window.
pub fn finished(last_message_at: Option<u64>, from: u64, now: u64, status: &str) -> bool {
    last_message_at.is_some_and(|at| at >= from && at <= now) && status == "complete"
}

/// What the digest counts, from its items.
pub fn counts(items: &[Value]) -> (usize, usize) {
    let needs = items.iter().filter(|item| item["needs"].as_bool() == Some(true)).count();
    let done = items.iter().filter(|item| item["done"].as_bool() == Some(true)).count();
    (needs, done)
}

/// The digest's line from its counts.
pub fn body(needs: usize, done: usize) -> String {
    let mut parts = Vec::new();
    if needs > 0 {
        parts.push(format!("{needs} {}", if needs == 1 { "chat needs you" } else { "chats need you" }));
    }
    if done > 0 {
        parts.push(format!("{done} {}", if done == 1 { "bot finished something" } else { "bots finished something" }));
    }
    crate::bdots_agent_input::clip(&parts.join(" · "), BODY_MAX)
}

/// The digest's title.
pub fn title() -> &'static str {
    "Today"
}

/// A digest as the apps receive it.
pub fn digest_payload(day: &str, needs: usize, done: usize, at: u64) -> Value {
    json!({
        "day": day,
        "title": title(),
        "body": body(needs, done),
        "needs": needs,
        "done": done,
        "at": at,
    })
}

/// The state file's shape after a send: the day it last went out.
pub fn last_day_state(day: &str) -> Value {
    json!({"lastDay": day})
}

/// Whether a stored state already has today.
pub fn already_sent(state: &Value, today: &str) -> bool {
    state["lastDay"].as_str() == Some(today)
}

/// The next moment the digest is looked at, from a launch.
pub fn first_check_at(launched_at: u64) -> u64 {
    launched_at.saturating_add(FIRST_CHECK_MS)
}

/// The window a finished bot counts in: the last day.
pub fn window_start(now: u64) -> u64 {
    now.saturating_sub(86_400_000)
}

/// A digest row for the card.
pub fn digest_row(needs: usize, done: usize) -> Value {
    json!({
        "needs": needs,
        "done": done,
        "total": needs + done,
        "tone": if needs > 0 { "attention" } else if done > 0 { "good" } else { "secondary" },
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(needs: usize, done: usize, day: &str) -> Vec<(&'static str, String)> {
    vec![
        ("needs", count_label(needs)),
        ("done", count_label(done)),
        ("hour", count_label(DIGEST_HOUR as usize)),
        ("day", day.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hours_and_days() {
        assert_eq!(DIGEST_HOUR, 9);
        assert_eq!(CHECK_MS, 600_000);
        assert_eq!(FIRST_CHECK_MS, 60_000);
        assert_eq!(BODY_MAX, 280);
        assert_eq!(day_key(2026, 12, 6), "2026-12-6");
        assert_eq!(hour_of(3), "night");
        assert_eq!(hour_of(9), "morning");
        assert_eq!(hour_of(15), "afternoon");
        assert_eq!(hour_of(21), "evening");
        assert!(past_hour(9));
        assert!(past_hour(23));
        assert!(!past_hour(8));
        assert_eq!(first_check_at(1_000), 61_000);
        assert_eq!(window_start(100_000_000), 13_600_000);
    }

    #[test]
    fn sending() {
        assert!(should_send(true, 9, None, "2026-12-6", 1, 0));
        assert!(should_send(true, 9, Some("2026-12-5"), "2026-12-6", 0, 2));
        assert!(!should_send(false, 9, None, "2026-12-6", 1, 1));
        assert!(!should_send(true, 8, None, "2026-12-6", 1, 1));
        assert!(!should_send(true, 9, Some("2026-12-6"), "2026-12-6", 1, 1));
        assert!(!should_send(true, 9, None, "2026-12-6", 0, 0));
        assert!(already_sent(&last_day_state("2026-12-6"), "2026-12-6"));
        assert!(!already_sent(&last_day_state("2026-12-5"), "2026-12-6"));
        assert!(!already_sent(&json!({}), "2026-12-6"));
        assert!(needs_person(true, false));
        assert!(needs_person(false, true));
        assert!(!needs_person(false, false));
        assert!(finished(Some(50), 10, 100, "complete"));
        assert!(!finished(Some(5), 10, 100, "complete"));
        assert!(!finished(Some(50), 10, 100, "cancelled"));
        assert!(!finished(None, 10, 100, "complete"));
    }

    #[test]
    fn counting_and_words() {
        let items = vec![
            json!({"needs": true, "done": false}),
            json!({"needs": false, "done": true}),
            json!({"needs": true, "done": true}),
        ];
        assert_eq!(counts(&items), (2, 2));
        assert_eq!(counts(&[]), (0, 0));
        assert_eq!(body(1, 0), "1 chat needs you");
        assert_eq!(body(2, 0), "2 chats need you");
        assert_eq!(body(0, 1), "1 bot finished something");
        assert_eq!(body(0, 3), "3 bots finished something");
        assert_eq!(body(1, 2), "1 chat needs you · 2 bots finished something");
        assert_eq!(body(0, 0), "");
        assert_eq!(title(), "Today");
        let payload = digest_payload("2026-12-6", 1, 2, 50);
        assert_eq!(payload["needs"], 1);
        assert_eq!(payload["done"], 2);
        assert!(payload["body"].as_str().unwrap().contains("needs you"));
        let row = digest_row(1, 0);
        assert_eq!(row["tone"], "attention");
        assert_eq!(digest_row(0, 2)["tone"], "good");
        assert_eq!(digest_row(0, 0)["tone"], "secondary");
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(1, 2, "2026-12-6").len(), 4);
    }
}
