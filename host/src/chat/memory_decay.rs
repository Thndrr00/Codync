//! Relevance decay and expiry for stored memory (agentes.chat ADR 0017 §2, 0120, 0167).
//! Pinned items never fade; a daily host sweep applies the same rule to every scope.

use serde_json::{Value, json};

pub const FACTOR: f64 = 0.95;
pub const UNUSED_DAYS: i64 = 7;
pub const ARCHIVE_BELOW: f64 = 0.1;
pub const ARCHIVE_AFTER_DAYS: i64 = 30;
pub const LEARNED_EXPIRE_DAYS: i64 = 14;

/// Multiply by 0.95 for each unused day past the seventh. No float cast: a small integer loop.
pub fn relevance(base: f64, unused_days: i64, pinned: bool) -> f64 {
    if pinned || unused_days <= UNUSED_DAYS {
        return base;
    }
    let mut value = base;
    for _ in UNUSED_DAYS..unused_days {
        value *= FACTOR;
    }
    value
}

pub fn should_archive(base: f64, unused_days: i64, age_days: i64, pinned: bool) -> bool {
    !pinned && age_days >= ARCHIVE_AFTER_DAYS && relevance(base, unused_days, false) < ARCHIVE_BELOW
}

/// A low-trust note the agent saved for itself expires if it was never carried into a run.
pub fn learned_expired(use_count: u64, recurrence: u64, pinned: bool, age_days: i64) -> bool {
    !pinned && age_days >= LEARNED_EXPIRE_DAYS && use_count == 0 && recurrence <= 1
}

pub fn decision(base: f64, unused_days: i64, age_days: i64, pinned: bool, use_count: u64, recurrence: u64) -> Value {
    json!({
        "relevance": relevance(base, unused_days, pinned),
        "archive": should_archive(base, unused_days, age_days, pinned),
        "expire": learned_expired(use_count, recurrence, pinned, age_days),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unused_item_fades_only_after_a_week() {
        assert_eq!(relevance(1.0, 7, false), 1.0);
        assert!(relevance(1.0, 30, false) < 0.4);
        assert_eq!(relevance(1.0, 30, true), 1.0);
    }

    #[test]
    fn archiving_needs_age_and_low_relevance() {
        assert!(!should_archive(1.0, 30, 30, false));
        assert!(should_archive(0.5, 60, 30, false));
        assert!(!should_archive(0.5, 60, 30, true));
    }

    #[test]
    fn a_never_used_self_saved_note_expires() {
        assert!(learned_expired(0, 1, false, 14));
        assert!(!learned_expired(1, 1, false, 14));
        assert!(!learned_expired(0, 1, true, 14));
    }
}
