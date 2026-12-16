#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/chat/pull.ts` (Apache 2.0): the sideways
//! pull of a conversation that shows every message's time. The columns are otherwise hidden; pulling the whole
//! conversation to the left brings them in at the screen's edge, one to one with the finger up to a point, and
//! with Apple's rubber band past it.
//!
//! Someone else's bubble only gives way once the room at its right has been used up, so both kinds of row end
//! at the screen's edge together at the full pull. A pull is leftward only: a reply's swipe to the right and
//! the scroll up and down keep theirs. Only `botInsights` uses this.
//!
//! `bdots_chat_rows` lays the rows out; this is the pull that reveals their times.

use serde_json::{Value, json};

/// How far the conversation follows at once: the times' column.
pub const TIME_REVEAL: f64 = 64.0;

/// The rubber band's give.
pub const RUBBER_CONSTANT: f64 = 0.55;

/// A pull this far to the left starts moving the conversation.
pub const ACTIVE_DX: f64 = -20.0;

/// A pull this far to the right, or this far up or down, leaves the pan to the reply and the scroll.
pub const FAIL_DX: f64 = 8.0;
pub const FAIL_DY: f64 = 8.0;

/// The spring that brings it back, and the short ease when motion is reduced.
pub const SPRING_MS: f64 = 400.0;
pub const REDUCED_MS: f64 = 150.0;

/// The spring's damping ratio.
pub const DAMPING: f64 = 0.9;

/// How much of a time shows at a pull.
#[derive(Clone, Debug, PartialEq)]
pub struct Reveal {
    /// 0 at rest, 1 when the column is in.
    pub opacity: f64,
    /// How far the time still sits from its place, in points.
    pub shift: f64,
}

/// The further past the edge, the less a row follows.
pub fn rubberband(over: f64, dimension: f64) -> f64 {
    rubberband_with(over, dimension, RUBBER_CONSTANT)
}

/// The rubber band with its own give.
pub fn rubberband_with(over: f64, dimension: f64, constant: f64) -> f64 {
    if dimension <= 0.0 {
        return 0.0;
    }
    (over * dimension * constant) / (dimension + constant * over.abs())
}

/// The pull for a finger this far to the left: one to one up to the column, resisting past it.
pub fn pull_of(tx: f64) -> f64 {
    let x = tx.max(0.0);
    if x <= TIME_REVEAL { x } else { TIME_REVEAL + rubberband(x - TIME_REVEAL, TIME_REVEAL) }
}

/// How much of a time shows at a pull.
pub fn time_shown(pull: f64) -> Reveal {
    let at = pull.clamp(0.0, TIME_REVEAL);
    Reveal { opacity: at / TIME_REVEAL, shift: TIME_REVEAL - at }
}

/// How far the column is in, from 0 to 1.
pub fn reveal_progress(pull: f64) -> f64 {
    (pull / TIME_REVEAL).clamp(0.0, 1.0)
}

/// Whether the pull has brought the whole column in.
pub fn reveal_reached(pull: f64) -> bool {
    pull >= TIME_REVEAL
}

/// How far someone else's row gives way: not at all while the room at its right holds the pull, then point
/// for point.
pub fn give_way(pull: f64, area: f64, bubble: f64, spare: f64) -> f64 {
    (pull - (area - bubble).max(0.0) - spare).max(0.0)
}

/// How far a row slides: mine by the whole pull, another's only as far as it gives way.
pub fn row_shift(mine: bool, pull: f64, area: f64, bubble: f64, spare: f64) -> f64 {
    if mine { pull.max(0.0) } else { give_way(pull, area, bubble, spare) }
}

/// Whether a drag belongs to this pull: leftward, and past the reply's and the scroll's first points.
pub fn should_pan(dx: f64, dy: f64) -> bool {
    dx <= ACTIVE_DX && dx < FAIL_DX && dy.abs() <= FAIL_DY
}

/// How the pull is let go: a spring, or a short ease when motion is reduced.
pub fn settle_kind(reduced: bool) -> &'static str {
    if reduced { "timing" } else { "spring" }
}

/// How long letting go takes.
pub fn settle_duration(reduced: bool) -> f64 {
    if reduced { REDUCED_MS } else { SPRING_MS }
}

/// A pull never goes right of rest.
pub fn clamp_pull(pull: f64) -> f64 {
    pull.max(0.0)
}

/// Summary rows for the card.
pub fn summary(pull: f64, reduced: bool) -> Vec<(&'static str, String)> {
    vec![
        ("pull", format!("{pull:.0}px")),
        ("reveal", format!("{:.0}%", reveal_progress(pull) * 100.0)),
        ("settle", settle_kind(reduced).to_owned()),
        ("ms", format!("{:.0}", settle_duration(reduced))),
    ]
}

/// The state the card reads.
pub fn view(pull: f64, reduced: bool) -> Value {
    let shown = time_shown(pull);
    json!({
        "pull": pull,
        "reveal": reveal_progress(pull),
        "reached": reveal_reached(pull),
        "opacity": shown.opacity,
        "shift": shown.shift,
        "settle": settle_kind(reduced),
        "ms": settle_duration(reduced),
        "line": format!("{:.0}px · {:.0}%", pull, reveal_progress(pull) * 100.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn constants() {
        assert_eq!(TIME_REVEAL, 64.0);
        assert_eq!(RUBBER_CONSTANT, 0.55);
        assert_eq!((ACTIVE_DX, FAIL_DX, FAIL_DY), (-20.0, 8.0, 8.0));
        assert_eq!((SPRING_MS, REDUCED_MS), (400.0, 150.0));
        assert_eq!(DAMPING, 0.9);
    }

    #[test]
    fn the_rubber_band() {
        // it moves less than the finger, and less and less
        let over = rubberband(10.0, 64.0);
        assert!(over > 0.0 && over < 10.0);
        assert!(rubberband(20.0, 64.0) > over);
        // dimension 0 has nothing to give
        assert_eq!(rubberband(10.0, 0.0), 0.0);
        // the constant is honoured
        assert!(rubberband_with(10.0, 64.0, 1.0) > rubberband(10.0, 64.0));
    }

    #[test]
    fn the_pull() {
        // a finger to the right does nothing
        assert_eq!(pull_of(-30.0), 0.0);
        assert_eq!(pull_of(0.0), 0.0);
        // up to the column it is one to one
        assert_eq!(pull_of(20.0), 20.0);
        assert_eq!(pull_of(TIME_REVEAL), TIME_REVEAL);
        // past it, it resists
        let past = pull_of(100.0);
        assert!(past > TIME_REVEAL);
        assert!(past < 100.0);
        assert!(close(past, TIME_REVEAL + rubberband(36.0, TIME_REVEAL)));
    }

    #[test]
    fn the_time_coming_in() {
        let rest = time_shown(0.0);
        assert_eq!(rest.opacity, 0.0);
        assert_eq!(rest.shift, TIME_REVEAL);
        let half = time_shown(TIME_REVEAL / 2.0);
        assert!(close(half.opacity, 0.5));
        assert!(close(half.shift, TIME_REVEAL / 2.0));
        let full = time_shown(TIME_REVEAL * 2.0);
        assert_eq!(full.opacity, 1.0);
        assert_eq!(full.shift, 0.0);
        // never negative
        assert_eq!(time_shown(-5.0).opacity, 0.0);
        assert_eq!(reveal_progress(TIME_REVEAL / 2.0), 0.5);
        assert!(!reveal_reached(TIME_REVEAL - 1.0));
        assert!(reveal_reached(TIME_REVEAL));
    }

    #[test]
    fn who_gives_way() {
        // my rows slide with the finger
        assert_eq!(row_shift(true, 40.0, 300.0, 200.0, 0.0), 40.0);
        // another's does not move while the room at its right holds the pull
        assert_eq!(give_way(30.0, 300.0, 260.0, 0.0), 0.0);
        assert_eq!(give_way(50.0, 300.0, 260.0, 0.0), 10.0);
        assert_eq!(give_way(60.0, 300.0, 260.0, 0.0), 20.0);
        // spare moves the moment it starts
        assert_eq!(give_way(60.0, 300.0, 260.0, 10.0), 10.0);
        // a bubble wider than the area gives way at once
        assert_eq!(give_way(10.0, 100.0, 200.0, 0.0), 10.0);
        assert_eq!(row_shift(false, 60.0, 300.0, 260.0, 0.0), 20.0);
    }

    #[test]
    fn what_belongs_to_the_pull() {
        assert!(should_pan(-25.0, 0.0));
        assert!(should_pan(-25.0, 8.0));
        // the first points do not decide anything yet
        assert!(!should_pan(-10.0, 0.0));
        // a pull up, down or right keeps its own gesture
        assert!(!should_pan(-25.0, 9.0));
        assert!(!should_pan(10.0, 0.0));
        assert!(!should_pan(0.0, 0.0));
    }

    #[test]
    fn letting_go() {
        assert_eq!(settle_kind(false), "spring");
        assert_eq!(settle_kind(true), "timing");
        assert_eq!(settle_duration(false), SPRING_MS);
        assert_eq!(settle_duration(true), REDUCED_MS);
        assert_eq!(clamp_pull(-10.0), 0.0);
        assert_eq!(clamp_pull(12.0), 12.0);
    }

    #[test]
    fn the_state() {
        let state = view(TIME_REVEAL, false);
        assert_eq!(state["reveal"], 1.0);
        assert_eq!(state["reached"], true);
        assert_eq!(state["opacity"], 1.0);
        assert_eq!(state["shift"], 0.0);
        assert_eq!(state["settle"], "spring");
        assert_eq!(state["ms"], SPRING_MS);
        assert_eq!(state["line"], "64px · 100%");
        let rest = view(0.0, true);
        assert_eq!(rest["reveal"], 0.0);
        assert_eq!(rest["settle"], "timing");
        assert_eq!(summary(32.0, false).len(), 4);
        assert_eq!(summary(32.0, false)[1].1, "50%");
    }
}
