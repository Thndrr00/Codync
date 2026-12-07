//! Bounded self-returns: an agent may promise to come back, but only a few times and within a day
//! (agentes.chat ADR 0037 round 3, 0089, 0172).

pub const MAX_MINUTES: i64 = 1_440;
pub const PER_RUN: usize = 2;
pub const PER_CONVERSATION: usize = 3;
pub const ASK_HOLD_MS: i64 = 600_000;
pub const MIN_LEAD_MS: i64 = 30_000;

pub fn valid_due(due_ms: i64, now_ms: i64) -> bool {
    due_ms >= now_ms + MIN_LEAD_MS && due_ms <= now_ms + MAX_MINUTES * 60_000
}

pub fn may_schedule(run_count: usize, conversation_count: usize) -> bool {
    run_count < PER_RUN && conversation_count < PER_CONVERSATION
}

pub fn verdict(probability: Option<f64>, choice: Option<&str>) -> &'static str {
    if probability.is_some_and(|p| p >= 0.6) || choice == Some("unkept") {
        "unkept"
    } else if choice == Some("waiting") {
        "waiting"
    } else {
        "done"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_return_must_be_ahead_and_within_a_day() {
        assert!(!valid_due(0, 0));
        assert!(!valid_due(20_000, 0));
        assert!(valid_due(60_000, 0));
        assert!(!valid_due(MAX_MINUTES * 60_000 + 1, 0));
    }

    #[test]
    fn at_most_two_per_run_and_three_per_conversation() {
        assert!(may_schedule(1, 2));
        assert!(!may_schedule(2, 2));
        assert!(!may_schedule(1, 3));
    }

    #[test]
    fn a_likely_unkept_promise_is_reported() {
        assert_eq!(verdict(Some(0.6), None), "unkept");
        assert_eq!(verdict(Some(0.2), Some("waiting")), "waiting");
        assert_eq!(verdict(None, None), "done");
    }
}
