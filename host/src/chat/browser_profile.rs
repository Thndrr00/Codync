//! One turn at a time on a logged-in browser profile (agentes.chat ADR 0110).
//! The lease prevents an approved action from landing in another agent's chat.

use serde_json::{Value, json};

pub const TURN_MS: i64 = 120_000;
pub const WAIT_MS: i64 = 60_000;
pub const CONTROL_MS: i64 = 120_000;
pub const NAME_MAX: usize = 60;

pub fn key(id: &str) -> String {
    format!("profile:{id}")
}

pub fn holder(held_until: Option<i64>, by_agent: Option<&str>, by_user: Option<&str>, now: i64) -> Option<Value> {
    let until = held_until?;
    if until < now {
        return None;
    }
    if let Some(user) = by_user {
        return Some(json!({"type": "person", "id": user}));
    }
    by_agent.map(|agent| json!({"type": "agent", "id": agent}))
}

/// A run may take the profile when free, lapsed, or already held by that same run.
pub fn take_turn(
    held_until: Option<i64>,
    held_by_run: Option<&str>,
    this_run: &str,
    granted: bool,
    deleted: bool,
    now: i64,
) -> &'static str {
    if deleted {
        "deleted"
    } else if !granted {
        "revoked"
    } else if held_until.is_some_and(|until| until >= now) && held_by_run != Some(this_run) {
        "busy"
    } else {
        "ok"
    }
}

pub fn name_ok(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= NAME_MAX
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_expired_hold_has_no_holder() {
        assert!(holder(Some(1_000), Some("bot"), None, 1_000).is_some());
        assert!(holder(Some(1_000), Some("bot"), None, 1_001).is_none());
    }

    #[test]
    fn a_person_hold_is_reported_as_person() {
        let h = holder(Some(2_000), Some("bot"), Some("owner"), 0).expect("held");
        assert_eq!(h["type"], "person");
    }

    #[test]
    fn a_busy_profile_refuses_another_run() {
        assert_eq!(take_turn(Some(2_000), Some("other"), "mine", true, false, 0), "busy");
        assert_eq!(take_turn(Some(2_000), Some("mine"), "mine", true, false, 0), "ok");
        assert_eq!(take_turn(Some(0), Some("other"), "mine", true, false, 0), "ok");
    }

    #[test]
    fn a_revoked_or_deleted_profile_never_opens() {
        assert_eq!(take_turn(None, None, "mine", false, false, 0), "revoked");
        assert_eq!(take_turn(None, None, "mine", true, true, 0), "deleted");
    }
}
