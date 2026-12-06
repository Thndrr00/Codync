//! A run that repeats itself is stopped instead of burning turns (agentes.chat ADR 0015 / 0097 §2).

use serde_json::json;

pub const SAME_CALL: usize = 3;
pub const SAME_ERROR: usize = 3;
pub const FAILING: usize = 4;
pub const NOTHING_NEW: usize = 5;
pub const WINDOW: usize = 8;
pub const VERDICT: f64 = 0.6;

/// Structural signs, checked in order. `calls`, `errors`, `failing` and `stale` are consecutive counts.
pub fn sign(calls: usize, errors: usize, failing: usize, stale: usize) -> Option<&'static str> {
    if calls >= SAME_CALL {
        Some("same_call")
    } else if errors >= SAME_ERROR {
        Some("same_error")
    } else if failing >= FAILING {
        Some("failing")
    } else if stale >= NOTHING_NEW {
        Some("nothing_new")
    } else {
        None
    }
}

/// A judge's probability decides when present; otherwise the structural sign decides.
pub fn verdict(probability: Option<f64>, structural: bool) -> bool {
    probability.is_some_and(|p| p >= VERDICT) || (probability.is_none() && structural)
}

pub fn decision(
    calls: usize,
    errors: usize,
    failing: usize,
    stale: usize,
    probability: Option<f64>,
) -> serde_json::Value {
    let structural = sign(calls, errors, failing, stale);
    json!({"stuck": verdict(probability, structural.is_some()), "sign": structural})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_identical_calls_are_a_sign() {
        assert_eq!(sign(3, 0, 0, 0), Some("same_call"));
        assert_eq!(sign(2, 3, 0, 0), Some("same_error"));
        assert_eq!(sign(0, 0, 4, 0), Some("failing"));
        assert_eq!(sign(0, 0, 0, 5), Some("nothing_new"));
    }

    #[test]
    fn a_low_judge_score_overrides_the_structure() {
        assert!(!verdict(Some(0.2), true));
        assert!(verdict(Some(0.6), false));
    }

    #[test]
    fn without_a_judge_only_structure_counts() {
        assert_eq!(decision(3, 0, 0, 0, None)["stuck"], true);
        assert_eq!(decision(0, 0, 0, 0, None)["stuck"], false);
    }
}
