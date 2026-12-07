//! One routine run at a time, and a slot never hangs (agentes.chat ADR 0053 §6).

pub const STALL_MS: i64 = 20 * 60_000;
pub const CATCH_UP_MS: i64 = 12 * 60 * 60_000;
pub const AGENT_QUEUE_MS: i64 = 30 * 60_000;
pub const AGENT_QUEUE_POLL_MS: i64 = 60_000;

pub fn stalled(last_activity_ms: i64, now_ms: i64) -> bool {
    now_ms.saturating_sub(last_activity_ms) >= STALL_MS
}

/// What happens to a new run when one of the same routine is already present.
/// `silent_ms` is how long the existing run has produced no output.
pub fn make_way(state: &str, silent_ms: i64) -> &'static str {
    if silent_ms >= STALL_MS && state == "working" {
        return "canceled";
    }
    match state {
        "queued" | "starting" | "working" => "previous_running",
        "waiting_computer" | "waiting_plan" | "waiting_budget" => "superseded",
        _ => "run",
    }
}

pub fn stale_slot(since_ms: i64, now_ms: i64) -> bool {
    now_ms.saturating_sub(since_ms) >= CATCH_UP_MS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_working_run_silent_for_twenty_minutes_is_canceled() {
        assert_eq!(make_way("working", STALL_MS), "canceled");
        assert_eq!(make_way("working", STALL_MS - 1), "previous_running");
    }

    #[test]
    fn a_waiting_run_is_superseded_not_duplicated() {
        assert_eq!(make_way("waiting_computer", 0), "superseded");
        assert_eq!(make_way("waiting_computer", STALL_MS), "superseded");
        assert_eq!(make_way("queued", 0), "previous_running");
        assert_eq!(make_way("unknown", 0), "run");
    }

    #[test]
    fn a_slot_older_than_twelve_hours_is_stale() {
        assert!(stale_slot(0, CATCH_UP_MS));
        assert!(!stale_slot(0, CATCH_UP_MS - 1));
    }
}
