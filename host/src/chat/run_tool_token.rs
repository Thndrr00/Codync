//! Verification order for a tool token handed to a runner (agentes.chat ADR 0032).
//! One pure function returns the exact reason so every client shows the same refusal.

pub const RUN_TTL_MS: i64 = 24 * 60 * 60 * 1000;
pub const TASK_TTL_MS: i64 = 7 * RUN_TTL_MS;

/// Checks run in this order: identity, revocation, machine, expiry, then run/task state.
#[allow(clippy::too_many_arguments)]
pub fn verify(
    prefix_ok: bool,
    known: bool,
    revoked: bool,
    machine_ok: bool,
    expired: bool,
    state: &str,
    waiting_machine: bool,
    is_task: bool,
    task_exists: bool,
    task_ended: bool,
) -> &'static str {
    if !prefix_ok || !known || revoked {
        "bridge.invalid_token"
    } else if !machine_ok {
        "bridge.wrong_machine"
    } else if expired {
        "bridge.expired"
    } else if is_task {
        if !task_exists || task_ended { "mission.task_ended" } else { "ok" }
    } else {
        match state {
            "waiting_input" if waiting_machine => "bridge.reconnecting",
            "waiting_input" | "waiting" => "bridge.run_waiting",
            "running" => "ok",
            _ => "bridge.run_ended",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok() -> &'static str {
        verify(true, true, false, true, false, "running", false, false, true, false)
    }

    #[test]
    fn a_good_run_token_is_accepted() {
        assert_eq!(ok(), "ok");
    }

    #[test]
    fn an_unknown_or_revoked_token_is_always_invalid() {
        assert_eq!(
            verify(true, false, false, true, false, "running", false, false, true, false),
            "bridge.invalid_token"
        );
        assert_eq!(verify(true, true, true, true, false, "running", false, false, true, false), "bridge.invalid_token");
    }

    #[test]
    fn machine_and_expiry_are_checked_before_run_state() {
        assert_eq!(
            verify(true, true, false, false, false, "running", false, false, true, false),
            "bridge.wrong_machine"
        );
        assert_eq!(verify(true, true, false, true, true, "running", false, false, true, false), "bridge.expired");
    }

    #[test]
    fn a_waiting_run_reconnects_only_for_its_own_machine() {
        assert_eq!(
            verify(true, true, false, true, false, "waiting_input", true, false, true, false),
            "bridge.reconnecting"
        );
        assert_eq!(
            verify(true, true, false, true, false, "waiting_input", false, false, true, false),
            "bridge.run_waiting"
        );
    }

    #[test]
    fn an_ended_task_cannot_use_its_token() {
        assert_eq!(verify(true, true, false, true, false, "running", false, true, true, true), "mission.task_ended");
    }
}
