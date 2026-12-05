#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/views/ticker.ts`: the three-row overview ticker,
//! its step queue and the single-clock transitions. Easing comes from `bdots_anim`. Only
//! `botInsights` calls this.

use serde_json::{Value, json};

/// Height of a ticker row (ROW_H).
pub const ROW_H: f64 = 22.0;

/// Duration of one step transition, in milliseconds (DURATION).
pub const DURATION: f64 = 380.0;

/// Most queued steps kept (MAX_QUEUE).
pub const MAX_QUEUE: usize = 4;

/// Font scale of a completed row (COMPLETED_SCALE).
pub const COMPLETED_SCALE: f64 = 11.5 / 13.0;

/// Colour of the current row once Claude has finished (STILL_CURRENT).
pub const STILL_CURRENT: &str = "#c9cdd4";

/// Colour of dimmed rows (DIM).
pub const DIM: &str = "#6b7079";

/// Eased progress of a transition (EASE = cubicBezier(0.4, 0, 0.2, 1)).
pub fn ease_progress(p: f64) -> f64 {
    crate::bdots_anim::cubic_bezier(0.4, 0.0, 0.2, 1.0, p)
}

/// Resting Y of a row: completed, current, incoming.
pub fn row_y(row: usize) -> f64 {
    match row {
        0 => 0.0,
        1 => ROW_H,
        _ => ROW_H * 2.0,
    }
}

/// Positions of the three rows between transitions (rest).
pub fn rest_positions() -> Value {
    json!([
        {"y": row_y(0), "phase": 1.0, "opacity": 1.0},
        {"y": row_y(1), "phase": 0.0, "opacity": 1.0},
        {"y": row_y(2), "phase": 0.0, "opacity": 0.0},
    ])
}

/// Index of the newest step of a session (newest in sync).
pub fn newest_step(steps_len: usize, step_seq: Option<i64>) -> i64 {
    if steps_len == 0 { -1 } else { step_seq.unwrap_or(steps_len as i64 - 1) }
}

/// How many steps arrived since the last displayed one (fresh in sync).
pub fn fresh_steps(newest: i64, display_index: i64, steps_len: usize) -> usize {
    (newest - display_index).max(0).min(steps_len as i64) as usize
}

/// Queue after newly arrived steps are appended and capped.
pub fn enqueue(queue: &[String], steps: &[String], newest: i64, display_index: i64) -> Vec<String> {
    let mut out = queue.to_vec();
    let fresh = fresh_steps(newest, display_index, steps.len());
    if fresh > 0 {
        let start = steps.len().saturating_sub(fresh);
        out.extend_from_slice(&steps[start..]);
    }
    trim_queue(&out)
}

/// Queue capped at MAX_QUEUE, keeping the newest steps.
pub fn trim_queue(queue: &[String]) -> Vec<String> {
    if queue.len() <= MAX_QUEUE { queue.to_vec() } else { queue[queue.len() - MAX_QUEUE..].to_vec() }
}

/// Whether the ticker has a transition or queued steps (animating).
pub fn is_animating(start_ms: Option<f64>, queue_len: usize) -> bool {
    start_ms.is_some() || queue_len > 0
}

/// Raw progress of a transition, clamped to 0..1.
pub fn transition_progress(now_ms: f64, start_ms: f64) -> f64 {
    crate::bdots_anim::clamp((now_ms - start_ms) / DURATION, 0.0, 1.0)
}

/// Y of the completed row during a transition.
pub fn completed_y(eased: f64) -> f64 {
    crate::bdots_anim::lerp(row_y(0), -ROW_H, eased)
}

/// Y of the current row during a transition.
pub fn current_y(eased: f64) -> f64 {
    crate::bdots_anim::lerp(row_y(1), row_y(0), eased)
}

/// Y of the incoming row during a transition.
pub fn incoming_y(eased: f64) -> f64 {
    crate::bdots_anim::lerp(row_y(2), row_y(1), eased)
}

/// Opacity of the completed row, which fades faster than it moves.
pub fn completed_opacity(p: f64) -> f64 {
    crate::bdots_anim::clamp(1.0 - p * 1.35, 0.0, 1.0)
}

/// Positions of the three rows at a time during a transition.
pub fn tick_positions(now_ms: f64, start_ms: f64) -> Value {
    let p = transition_progress(now_ms, start_ms);
    let e = ease_progress(p);
    json!([
        {"y": completed_y(e), "phase": 1.0, "opacity": completed_opacity(p)},
        {"y": current_y(e), "phase": e, "opacity": 1.0},
        {"y": incoming_y(e), "phase": 0.0, "opacity": e},
    ])
}

/// Rows after a transition commits: the current text becomes completed.
pub fn commit_rows(rows: &[String]) -> (Option<String>, Option<String>) {
    (rows.get(1).cloned(), rows.get(2).cloned())
}

/// Whether Claude has finished and the final message holds still.
pub fn is_still(final_line: Option<&str>) -> bool {
    final_line.is_some_and(|line| !line.is_empty())
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(queue: usize, still: bool, animating: bool) -> Vec<(&'static str, String)> {
    vec![
        ("rows", count_label(3)),
        ("queue", count_label(queue)),
        ("max", count_label(MAX_QUEUE)),
        (
            "state",
            if still {
                "still"
            } else if animating {
                "sliding"
            } else {
                "rest"
            }
            .to_owned(),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_rows() {
        assert_eq!(ROW_H, 22.0);
        assert_eq!(DURATION, 380.0);
        assert_eq!(MAX_QUEUE, 4);
        assert!(COMPLETED_SCALE < 1.0);
        assert_eq!(STILL_CURRENT, "#c9cdd4");
        assert_eq!(DIM, "#6b7079");
        assert_eq!(ease_progress(0.0), 0.0);
        assert_eq!(ease_progress(1.0), 1.0);
        assert_eq!(row_y(0), 0.0);
        assert_eq!(row_y(1), 22.0);
        assert_eq!(row_y(2), 44.0);
        assert_eq!(row_y(9), 44.0);
        assert_eq!(rest_positions().as_array().map_or(0, Vec::len), 3);
    }

    #[test]
    fn queue() {
        assert_eq!(newest_step(0, None), -1);
        assert_eq!(newest_step(3, None), 2);
        assert_eq!(newest_step(3, Some(7)), 7);
        assert_eq!(fresh_steps(7, 5, 3), 2);
        assert_eq!(fresh_steps(7, 5, 20), 2);
        assert_eq!(fresh_steps(5, 7, 3), 0);
        let steps: Vec<String> = ["a", "b", "c"].iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(enqueue(&[], &steps, 7, 5), ["b", "c"]);
        let many: Vec<String> = (0..6).map(|n| n.to_string()).collect();
        assert_eq!(trim_queue(&many), ["2", "3", "4", "5"]);
        assert_eq!(trim_queue(&steps), steps);
        assert!(!is_animating(None, 0));
        assert!(is_animating(Some(0.0), 0));
        assert!(is_animating(None, 1));
    }

    #[test]
    fn transitions() {
        assert_eq!(transition_progress(190.0, 0.0), 0.5);
        assert_eq!(transition_progress(-10.0, 0.0), 0.0);
        assert_eq!(transition_progress(1000.0, 0.0), 1.0);
        assert_eq!(completed_y(0.0), 0.0);
        assert_eq!(completed_y(1.0), -ROW_H);
        assert_eq!(current_y(1.0), 0.0);
        assert_eq!(incoming_y(1.0), ROW_H);
        assert_eq!(completed_opacity(1.0), 0.0);
        let positions = tick_positions(190.0, 0.0);
        let current = &positions[1];
        assert!(current["y"].as_f64().unwrap_or(-1.0) > 0.0);
        let rows: Vec<String> = ["a", "b", "c"].iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(commit_rows(&rows), (Some("b".to_owned()), Some("c".to_owned())));
        assert!(is_still(Some("done")));
        assert!(!is_still(Some("")));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(2, false, true).len(), 4);
    }
}
