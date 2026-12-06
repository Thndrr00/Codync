//! Routine pause and catch-up rules shared by every client (agentes.chat ADR 0053 §6).

use serde_json::{Value, json};

pub const FATIGUE_LIMIT: usize = 5;
pub const CATCH_UP_MS: i64 = 12 * 60 * 60 * 1000;

/// Pausing clears the next fire time and records why; it is idempotent on the same reason.
pub fn may_pause(active: bool, reason: &str, current: Option<&str>) -> bool {
    active || current != Some(reason)
}

pub fn paused(reason: &str) -> Value {
    json!({"active": false, "nextRunAt": Value::Null, "pausedReason": reason})
}

/// A waiting run older than twelve hours is missed, not replayed, when its computer returns.
pub fn catch_up(waiting_since: i64, now: i64) -> &'static str {
    if now.saturating_sub(waiting_since) >= CATCH_UP_MS { "missed" } else { "run" }
}

pub fn exhausted(consecutive_failures: usize) -> bool {
    consecutive_failures >= FATIGUE_LIMIT
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_pause_for_the_same_reason_changes_nothing() {
        assert!(may_pause(true, "failing", None));
        assert!(!may_pause(false, "failing", Some("failing")));
        assert!(may_pause(false, "audience", Some("failing")));
    }

    #[test]
    fn a_wait_older_than_twelve_hours_is_missed() {
        assert_eq!(catch_up(0, CATCH_UP_MS - 1), "run");
        assert_eq!(catch_up(0, CATCH_UP_MS), "missed");
    }

    #[test]
    fn five_failures_in_a_row_pause_the_routine() {
        assert!(!exhausted(4));
        assert!(exhausted(5));
    }
}
