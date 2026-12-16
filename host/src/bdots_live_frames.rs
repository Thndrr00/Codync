#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/liveFrames.ts` (Apache 2.0):
//! per-link frame quality tiers, backlog gating and smoothed round-trip time. Only `botInsights`
//! calls this.

use serde_json::{Value, json};

/// Frame tiers, best to data saver: (long edge in px, JPEG quality).
pub const FRAME_TIERS: [(u64, f64); 5] = [(2048, 0.85), (1600, 0.75), (1280, 0.62), (960, 0.5), (720, 0.42)];

/// Index of the last (smallest) tier.
pub const LAST_TIER: usize = FRAME_TIERS.len() - 1;

/// Backlog past which a frame is skipped (SKIP_BACKLOG).
pub const SKIP_BACKLOG: u64 = 1_500_000;

/// Backlog past which the tier steps down (SLOW_BACKLOG).
pub const SLOW_BACKLOG: u64 = 200_000;

/// Clean frames in a row before stepping up (CLEAN_RUN).
pub const CLEAN_RUN: u64 = 3;

/// Fixed quality modes and their tier.
pub const FIXED_MODES: [(&str, usize); 3] = [("best", 0), ("balanced", 2), ("saver", LAST_TIER)];

/// A fresh link: loopback starts at the best tier, others in the middle (newLink).
pub fn new_link(local: bool) -> Value {
    json!({"tier": if local { 0 } else { 2 }, "clean": 0, "rtt": Value::Null, "local": local})
}

/// A slow round trip caps how good the tier may be (rttFloor).
pub fn rtt_floor(rtt: Option<f64>) -> usize {
    match rtt {
        None => 0,
        Some(value) if value > 800.0 => 4,
        Some(value) if value > 400.0 => 3,
        Some(value) if value > 200.0 => 2,
        Some(_) => 0,
    }
}

/// Tier of a fixed mode, if the mode is not `auto`.
pub fn fixed_tier(mode: &str) -> Option<usize> {
    FIXED_MODES.iter().find(|(name, _)| *name == mode).map(|(_, tier)| *tier)
}

/// Whether a mode follows the link's conditions.
pub fn is_auto(mode: &str) -> bool {
    mode == "auto"
}

/// Tier index clamped to the available range.
pub fn clamp_tier(tier: usize) -> usize {
    tier.min(LAST_TIER)
}

/// One tier worse, never past the smallest.
pub fn step_down(tier: usize) -> usize {
    clamp_tier(tier + 1)
}

/// One tier better, never past the best.
pub fn step_up(tier: usize) -> usize {
    tier.saturating_sub(1)
}

/// Long edge in px of a tier.
pub fn tier_max_dim(tier: usize) -> u64 {
    FRAME_TIERS[clamp_tier(tier)].0
}

/// JPEG quality of a tier.
pub fn tier_quality(tier: usize) -> f64 {
    FRAME_TIERS[clamp_tier(tier)].1
}

/// Whether the socket is too far behind to send a frame.
pub fn is_skipped(backlog: u64) -> bool {
    backlog > SKIP_BACKLOG
}

/// Whether the socket is slow enough to step down.
pub fn is_slow(backlog: u64) -> bool {
    backlog > SLOW_BACKLOG
}

/// Whether a drained socket has earned a step up.
pub fn should_step_up(backlog: u64, clean: u64) -> bool {
    backlog == 0 && clean >= CLEAN_RUN
}

/// Smoothed round trip from a new sample (0.7 old, 0.3 new).
pub fn smoothed_rtt(previous: Option<f64>, sample: f64) -> i64 {
    match previous {
        None => sample.round() as i64,
        Some(value) => (value * 0.7 + sample * 0.3).round() as i64,
    }
}

/// Fold a new round-trip sample into the link (addRtt).
pub fn add_rtt(link: &mut Value, ms: f64) {
    let previous = link["rtt"].as_f64();
    link["rtt"] = Value::from(smoothed_rtt(previous, ms));
}

/// Tier for the next frame, or `None` when it should be skipped (nextTier).
pub fn next_tier(link: &mut Value, backlog: u64, mode: &str) -> Option<usize> {
    let tier = link["tier"].as_u64().unwrap_or(0) as usize;
    let clean = link["clean"].as_u64().unwrap_or(0);
    let local = link["local"].as_bool().unwrap_or(false);

    if is_skipped(backlog) {
        link["tier"] = Value::from(step_down(tier) as u64);
        link["clean"] = Value::from(0);
        return None;
    }
    if let Some(fixed) = fixed_tier(mode) {
        return Some(fixed);
    }
    if !is_auto(mode) {
        return Some(tier);
    }
    if local {
        return Some(0);
    }
    let mut next = tier;
    let mut clean_run = clean;
    if is_slow(backlog) {
        next = step_down(next);
        clean_run = 0;
    } else if should_step_up(backlog, clean) {
        next = step_up(next);
        clean_run = 0;
    } else if backlog == 0 {
        clean_run += 1;
    } else {
        clean_run = 0;
    }
    let rtt = link["rtt"].as_f64();
    next = next.max(rtt_floor(rtt));
    link["tier"] = Value::from(next as u64);
    link["clean"] = Value::from(clean_run);
    Some(next)
}

/// One line describing a link (liveFramesLine).
pub fn link_line(link: &Value) -> String {
    let tier = link["tier"].as_u64().unwrap_or(0);
    let local = link["local"].as_bool().unwrap_or(false);
    format!(
        "{} · {}px · {:.2} · {}",
        tier,
        tier_max_dim(tier as usize),
        tier_quality(tier as usize),
        if local { "local" } else { "remote" }
    )
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(link: &Value) -> Vec<(&'static str, String)> {
    let tier = link["tier"].as_u64().unwrap_or(0) as usize;
    vec![
        ("tiers", count_label(FRAME_TIERS.len())),
        ("tier", format!("{tier}")),
        ("pixels", format!("{}", tier_max_dim(tier))),
        ("quality", format!("{:.2}", tier_quality(tier))),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_and_modes() {
        assert_eq!(FRAME_TIERS.len(), 5);
        assert_eq!(LAST_TIER, 4);
        assert_eq!(SKIP_BACKLOG, 1_500_000);
        assert_eq!(SLOW_BACKLOG, 200_000);
        assert_eq!(CLEAN_RUN, 3);
        assert_eq!(FIXED_MODES.len(), 3);
        assert_eq!(clamp_tier(9), 4);
        assert_eq!(step_down(0), 1);
        assert_eq!(step_down(4), 4);
        assert_eq!(step_up(0), 0);
        assert_eq!(step_up(2), 1);
        assert_eq!(tier_max_dim(0), 2048);
        assert_eq!(tier_quality(4), 0.42);
        assert_eq!(fixed_tier("best"), Some(0));
        assert_eq!(fixed_tier("balanced"), Some(2));
        assert_eq!(fixed_tier("saver"), Some(4));
        assert_eq!(fixed_tier("auto"), None);
        assert!(is_auto("auto"));
        assert!(!is_auto("best"));
    }

    #[test]
    fn links_and_backlog() {
        assert_eq!(new_link(true)["tier"], 0);
        assert_eq!(new_link(false)["tier"], 2);
        assert!(is_skipped(1_500_001));
        assert!(!is_skipped(SKIP_BACKLOG));
        assert!(is_slow(200_001));
        assert!(!is_slow(SLOW_BACKLOG));
        assert!(should_step_up(0, 3));
        assert!(!should_step_up(0, 2));
        assert_eq!(rtt_floor(None), 0);
        assert_eq!(rtt_floor(Some(900.0)), 4);
        assert_eq!(rtt_floor(Some(500.0)), 3);
        assert_eq!(rtt_floor(Some(300.0)), 2);
        assert_eq!(rtt_floor(Some(100.0)), 0);
        assert_eq!(smoothed_rtt(None, 100.0), 100);
        assert_eq!(smoothed_rtt(Some(100.0), 200.0), 130);
    }

    #[test]
    fn tiers_update() {
        let mut link = new_link(false);
        assert_eq!(next_tier(&mut link, 0, "auto"), Some(2));
        assert_eq!(link["clean"], 1);
        assert_eq!(next_tier(&mut link, 0, "auto"), Some(2));
        assert_eq!(next_tier(&mut link, 0, "auto"), Some(1));
        assert_eq!(link["clean"], 0);
        assert_eq!(next_tier(&mut link, 300_000, "auto"), Some(2));
        link["tier"] = Value::from(0);
        assert_eq!(next_tier(&mut link, 2_000_000, "auto"), None);
        assert_eq!(link["tier"], 1);
        let mut local = new_link(true);
        assert_eq!(next_tier(&mut local, 300_000, "auto"), Some(0));
        assert_eq!(next_tier(&mut local, 0, "best"), Some(0));
        let mut slow = new_link(false);
        add_rtt(&mut slow, 500.0);
        assert_eq!(next_tier(&mut slow, 0, "auto"), Some(3));
    }

    #[test]
    fn presentation() {
        let link = new_link(false);
        assert!(link_line(&link).contains("remote"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&link).len(), 4);
    }
}
