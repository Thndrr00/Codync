//! Calm waits on a shared computer (agentes.chat ADR 0032). One host queue, one head asking again.
#![allow(clippy::cast_precision_loss)] // byte budgets are intentionally compared as floats

pub const TURN_BYTES: f64 = 0.6e9;
pub const AGENTS_FLOOR_BYTES: f64 = 1.5 * 1024.0 * 1024.0 * 1024.0;
pub const ASK_SPACING_MS: i64 = 3_000;
pub const BEHIND_RETRY_MS: i64 = 10_000;
pub const RANK_AGE_MS: i64 = 600_000;

/// A turn may start only when the memory left after recent asks still leaves an agent floor.
pub fn room_is_clear(free_bytes: u64, recent_asks: u64) -> bool {
    free_bytes as f64 - recent_asks as f64 * TURN_BYTES >= AGENTS_FLOOR_BYTES + TURN_BYTES
}

/// 0: a person waits on it. 1: recently asked for or waited ten minutes. 2: the rest.
pub fn rank(person_waiting: bool, recent_request: bool, waited_long: bool) -> u8 {
    if person_waiting {
        0
    } else if recent_request || waited_long {
        1
    } else {
        2
    }
}

pub fn retry_delay_ms(is_head: bool) -> i64 {
    if is_head { ASK_SPACING_MS } else { BEHIND_RETRY_MS }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_room_without_enough_free_memory_is_not_clear() {
        const FLOOR: u64 = 1_610_612_736;
        const TURN: u64 = 600_000_000;
        assert!(!room_is_clear(FLOOR, 0));
        assert!(room_is_clear(FLOOR + TURN + 1, 0));
        assert!(!room_is_clear(FLOOR + 2 * TURN, 2));
    }

    #[test]
    fn a_person_waits_ahead_of_everything_else() {
        assert_eq!(rank(true, false, false), 0);
        assert_eq!(rank(false, true, false), 1);
        assert_eq!(rank(false, false, true), 1);
        assert_eq!(rank(false, false, false), 2);
    }

    #[test]
    fn only_the_head_polls_quickly() {
        assert_eq!(retry_delay_ms(true), 3_000);
        assert_eq!(retry_delay_ms(false), 10_000);
    }
}
