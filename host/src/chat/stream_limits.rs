//! Fixed capacities for local desktop and terminal streams (agentes.chat ADR 0058 §2/§7/§11).
//! The host refuses a stream past a cap instead of slowing down every viewer.

pub const OPEN_TIMEOUT_MS: i64 = 20_000;
pub const START_TIMEOUT_MS: i64 = 90_000;
pub const HELLO_TIMEOUT_MS: i64 = 10_000;
pub const PING_MS: i64 = 30_000;
pub const ACCESS_RECHECK_MS: i64 = 30_000;
pub const VIEWERS_PER_DESKTOP: usize = 4;
pub const PREVIEW_SLOTS: usize = 3;
pub const TERMINALS_PER_AGENT: usize = 3;
pub const TERMINALS_PER_MACHINE: usize = 10;
pub const OPENS_PER_MINUTE: usize = 30;
pub const VIEWER_BUFFER_MAX: u64 = 8 * 1024 * 1024;
pub const RUNNER_BUFFER_MAX: u64 = 4 * 1024 * 1024;

pub fn viewer_slot_free(viewers: usize, previews: usize, full_viewer_waiting: bool) -> bool {
    if viewers < VIEWERS_PER_DESKTOP {
        return true;
    }
    !full_viewer_waiting && previews < PREVIEW_SLOTS && viewers + previews < VIEWERS_PER_DESKTOP + PREVIEW_SLOTS
}

pub fn terminal_slot_free(for_agent: usize, on_machine: usize) -> bool {
    for_agent < TERMINALS_PER_AGENT && on_machine < TERMINALS_PER_MACHINE
}

pub fn backlog_closed(buffered: u64, is_viewer: bool) -> bool {
    buffered > if is_viewer { VIEWER_BUFFER_MAX } else { RUNNER_BUFFER_MAX }
}

/// Stable close codes so a client can say why a stream ended without guessing.
pub fn close_code(kind: &str) -> u16 {
    match kind {
        "normal" => 1000,
        "away" => 1001,
        "error" => 1011,
        "busy" => 1013,
        "bad_request" => 4400,
        "unauthorized" => 4401,
        "not_found" => 4404,
        "too_many" => 4429,
        "tooSlow" => 4429,
        "runner_gone" => 4502,
        _ => 4400,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_yield_to_a_full_viewer() {
        assert!(viewer_slot_free(3, 0, false));
        assert!(!viewer_slot_free(4, 0, true));
    }

    #[test]
    fn terminal_caps_are_per_agent_and_per_machine() {
        assert!(terminal_slot_free(2, 9));
        assert!(!terminal_slot_free(3, 0));
        assert!(!terminal_slot_free(0, 10));
    }

    #[test]
    fn a_backlog_past_the_cap_closes_the_stream() {
        assert!(backlog_closed(VIEWER_BUFFER_MAX + 1, true));
        assert!(!backlog_closed(RUNNER_BUFFER_MAX, false));
    }

    #[test]
    fn close_codes_are_stable() {
        assert_eq!(close_code("normal"), 1000);
        assert_eq!(close_code("tooSlow"), 4429);
    }
}
