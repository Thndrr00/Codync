//! One wake score from the signals a person gives (agentes.chat ADR 0161 addendum).
//! The host accumulates it; a client only reports app opens, focus and messages.

pub const THRESHOLD: i64 = 4;
pub const WINDOW_MS: i64 = 180_000;
pub const LAUNCH_MS: i64 = 20_000;

pub fn weight(signal: &str) -> i64 {
    match signal {
        "app" => 1,
        "channel" => 2,
        "thread" => 3,
        "dm" => 4,
        "focus" | "typing" => 3,
        "mention" | "voice" => 4,
        _ => 0,
    }
}

/// An open right after the app launched counts as a full threshold; later opens add their kind's weight.
pub fn add(score: i64, signal: &str, opened_shortly_after_launch: bool, app_recent: bool) -> i64 {
    if signal == "open" && opened_shortly_after_launch {
        return score + THRESHOLD;
    }
    let extra = if signal == "open" { 0 } else { weight(signal) };
    let app = if signal != "open" && app_recent { weight("app") } else { 0 };
    score + extra + app
}

pub fn should_wake(score: i64) -> bool {
    score >= THRESHOLD
}

pub fn verdict(score: i64, signals: &[&str], launched: bool, app_recent: bool) -> serde_json::Value {
    let mut total = score;
    for signal in signals {
        total = add(total, signal, *signal == "open" && launched, app_recent);
    }
    serde_json::json!({"score": total, "wake": should_wake(total)})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_four_point_mention_wakes_immediately() {
        assert_eq!(weight("mention"), 4);
        assert!(should_wake(add(0, "mention", false, false)));
    }

    #[test]
    fn an_open_during_launch_counts_as_a_full_threshold() {
        assert_eq!(add(0, "open", true, false), 4);
        assert!(should_wake(add(0, "open", true, false)));
    }

    #[test]
    fn an_app_open_only_adds_a_small_weight_to_later_signals() {
        assert_eq!(add(0, "channel", false, true), 3);
        assert!(!should_wake(add(0, "channel", false, true)));
    }

    #[test]
    fn repeated_weak_signals_eventually_wake() {
        let out = verdict(0, &["channel", "focus"], false, false);
        assert_eq!(out["wake"], true);
    }
}
