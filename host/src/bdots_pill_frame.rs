#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FlowPill.swift`: the small pill at the edge of
//! the screen, the dots that follow the voice, and the messages that grow above it.
//!
//! The dots are eased towards the microphone, fast on the way up and slower on the way down, with a touch of
//! life so a steady sound does not freeze them; while the Mac turns the voice into words they ripple with a
//! small wave of their own. The pill is a flat capsule along an edge and stands upright on the sides, and a
//! message is as wide as its words, between two limits. Only `botInsights` uses this.
//!
//! `bdots_dictation_keys` owns the nine bands and the levels; this owns how they are drawn.

use serde_json::{Value, json};

/// The resting pill: its length, and its thickness.
pub const RESTING: (f64, f64) = (44.0, 8.0);

/// The pill open: its length, and its thickness.
pub const OPEN: (f64, f64) = (118.0, 34.0);

/// A message above the pill: its height on a side edge, and what its words add to their own width.
pub const MESSAGE: (f64, f64) = (76.0, 59.0);

/// A quote card: its narrowest, its widest, and what its words add.
pub const QUOTE: (f64, f64, f64) = (260.0, 400.0, 32.0);

/// A dot: its width, the gap between two, its height at rest, and how much a full level adds.
pub const BAR: (f64, f64, f64, f64) = (3.4, 3.2, 3.4, 16.0);

/// The panel that holds the pill: along the bottom, and on a side.
pub const PANELS: ((f64, f64), (f64, f64)) = ((520.0, 230.0), (480.0, 320.0));

/// The wave while the Mac thinks: its floor, its height, how fast it runs, and its step from dot to dot.
pub const THINK: (f64, f64, f64, f64) = (0.10, 0.22, 7.5, 0.75);

/// The touch of life on a steady sound: its floor, its share, how fast it runs, and its step.
pub const LIVE: (f64, f64, f64, f64) = (0.86, 0.14, 11.0, 1.7);

/// How fast the dots rise and fall (per second).
pub const RATES: (f64, f64) = (28.0, 10.0);

/// The longest frame eased, and the frame assumed when there is no previous one.
pub const DT: (f64, f64) = (0.1, 1.0 / 60.0);

/// What the pill shows, in the order a person sees them.
pub const PHASES: [&str; 7] = ["idle", "listening", "locked", "thinking", "copied", "failed", "pastedAgain"];

/// The edges the pill may sit on.
pub const EDGES: [&str; 3] = ["bottom", "left", "right"];

/// A message above the pill: something went wrong, or something is ready.
#[derive(Clone, Debug, PartialEq)]
pub struct Announcement {
    /// An SF Symbol.
    pub symbol: String,
    /// Its colour.
    pub tint: String,
    pub text: String,
    /// The button's title, when there is something to do.
    pub action: Option<String>,
    /// The words of a dictation that found nowhere to go.
    pub quote: Option<String>,
}

impl Announcement {
    /// A plain message, in the pill's usual orange.
    pub fn new(symbol: &str, text: &str) -> Self {
        Self { symbol: symbol.to_owned(), tint: "#FB923C".to_owned(), text: text.to_owned(), action: None, quote: None }
    }
}

/// Whether the pill stands upright on a side edge.
pub fn is_vertical(edge: &str) -> bool {
    edge == "left" || edge == "right"
}

/// The box the capsule takes: its width and height, swapped on a side edge.
pub fn pill_box(open: bool, edge: &str) -> (f64, f64) {
    let length = if open { OPEN.0 } else { RESTING.0 };
    let thickness = if open { OPEN.1 } else { RESTING.1 };
    if is_vertical(edge) { (thickness, length) } else { (length, thickness) }
}

/// How wide a message is: its words, plus the symbol, the button and the paddings.
pub fn message_width(text_width: f64) -> f64 {
    text_width.ceil() + MESSAGE.1
}

/// How wide a quote card is: as wide as its words, within its limits.
pub fn quote_width(text_width: f64) -> f64 {
    (text_width.ceil() + QUOTE.2).clamp(QUOTE.0, QUOTE.1)
}

/// How long the row of dots is.
pub fn bars_length() -> f64 {
    let count = crate::bdots_dictation_keys::BANDS.0 as f64;
    count * BAR.0 + (count - 1.0) * BAR.1
}

/// The height of a dot at a level, from nothing to full.
pub fn bar_height(level: f64) -> f64 {
    BAR.2 + BAR.3 * level.clamp(0.0, 1.0)
}

/// The panel that holds the pill: wide along the bottom, tall on a side.
pub fn panel_size(edge: &str) -> (f64, f64) {
    if is_vertical(edge) { PANELS.1 } else { PANELS.0 }
}

/// The frame to ease: the time since the last one, kept short.
pub fn smooth_dt(now: f64, last: Option<f64>) -> f64 {
    match last {
        Some(last) => (now - last).clamp(0.0, DT.0),
        None => DT.1,
    }
}

/// The level a dot heads for while the Mac turns the voice into words: a small wave through the row.
pub fn think_goal(t: f64, index: usize) -> f64 {
    THINK.0 + THINK.1 * (t * THINK.2 - index as f64 * THINK.3).sin().max(0.0)
}

/// The level a dot heads for while listening: its band, with a touch of life.
pub fn live_goal(level: f64, t: f64, index: usize) -> f64 {
    level * (LIVE.0 + LIVE.1 * (t * LIVE.2 + index as f64 * LIVE.3).sin())
}

/// One dot after a frame: fast up, slower down, never past its goal.
fn eased(current: f64, goal: f64, dt: f64) -> f64 {
    let rate = if goal > current { RATES.0 } else { RATES.1 };
    current + (goal - current) * (rate * dt).min(1.0)
}

/// The whole row after a frame.
pub fn smooth_frame(values: &[f64], targets: Option<&[f64]>, thinking: bool, t: f64, dt: f64) -> Vec<f64> {
    values
        .iter()
        .enumerate()
        .map(|(index, current)| {
            let goal = if thinking {
                think_goal(t, index)
            } else {
                live_goal(targets.and_then(|list| list.get(index)).copied().unwrap_or(0.0), t, index)
            };
            eased(*current, goal, dt)
        })
        .collect()
}

/// Whether the dots are moving: only while listening, locked or thinking.
pub fn is_active(phase: &str) -> bool {
    matches!(phase, "listening" | "locked" | "thinking")
}

/// How an announcement reads: its words, then its button when it has one.
pub fn announcement_line(announcement: &Announcement) -> String {
    match &announcement.action {
        Some(action) => format!("{} · {action}", announcement.text),
        None => announcement.text.clone(),
    }
}

/// Summary rows for the card.
pub fn summary(phase: &str, edge: &str, bars: usize) -> Vec<(&'static str, String)> {
    vec![
        ("phase", phase.to_owned()),
        ("edge", edge.to_owned()),
        ("bars", bars.to_string()),
        ("length", format!("{:.0}px", bars_length())),
    ]
}

/// The state the card reads.
pub fn state(phase: &str, edge: &str, announcement: Option<&Announcement>) -> Value {
    let (width, height) = pill_box(is_active(phase), edge);
    let (panel_width, panel_height) = panel_size(edge);
    json!({
        "phase": phase,
        "active": is_active(phase),
        "edge": edge,
        "vertical": is_vertical(edge),
        "width": width,
        "height": height,
        "panelWidth": panel_width,
        "panelHeight": panel_height,
        "bars": crate::bdots_dictation_keys::BANDS.0,
        "announcement": announcement.map(announcement_line),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(RESTING, (44.0, 8.0));
        assert_eq!(OPEN, (118.0, 34.0));
        assert_eq!(MESSAGE, (76.0, 59.0));
        assert_eq!(QUOTE, (260.0, 400.0, 32.0));
        assert_eq!(BAR, (3.4, 3.2, 3.4, 16.0));
        assert_eq!(PANELS, ((520.0, 230.0), (480.0, 320.0)));
        assert_eq!(PHASES.len(), 7);
        assert_eq!(EDGES, ["bottom", "left", "right"]);
        assert_eq!(DT.0, 0.1);
    }

    #[test]
    fn the_pill_lies_along_the_bottom_and_stands_on_the_sides() {
        assert!(!is_vertical("bottom"));
        assert!(is_vertical("left"));
        assert!(is_vertical("right"));
        assert!(!is_vertical("top"));
        // resting: a flat capsule
        assert_eq!(pill_box(false, "bottom"), (44.0, 8.0));
        // open: longer and thicker
        assert_eq!(pill_box(true, "bottom"), (118.0, 34.0));
        // on a side, the two swap
        assert_eq!(pill_box(false, "left"), (8.0, 44.0));
        assert_eq!(pill_box(true, "right"), (34.0, 118.0));
        // the panel follows
        assert_eq!(panel_size("bottom"), (520.0, 230.0));
        assert_eq!(panel_size("left"), (480.0, 320.0));
    }

    #[test]
    fn the_width_of_a_message_and_of_a_quote() {
        // the words, rounded up, plus what the pill adds
        assert_eq!(message_width(100.0), 159.0);
        assert_eq!(message_width(100.2), 160.0);
        // a quote keeps between its limits
        assert_eq!(quote_width(10.0), 260.0);
        assert_eq!(quote_width(100.0), 260.0);
        assert_eq!(quote_width(300.0), 332.0);
        assert_eq!(quote_width(1_000.0), 400.0);
    }

    #[test]
    fn the_dots() {
        // nine dots, three and four tenths wide, with gaps of three and two tenths
        assert!((bars_length() - (9.0 * 3.4 + 8.0 * 3.2)).abs() < 1e-9);
        // a dot has a head even silent, and grows with the level
        assert!((bar_height(0.0) - 3.4).abs() < 1e-9);
        assert!((bar_height(1.0) - 19.4).abs() < 1e-9);
        // a level outside the range is kept inside
        assert_eq!(bar_height(-1.0), bar_height(0.0));
        assert_eq!(bar_height(9.0), bar_height(1.0));
    }

    #[test]
    fn the_frame_and_the_wave() {
        assert_eq!(smooth_dt(10.0, None), DT.1);
        assert!((smooth_dt(10.02, Some(10.0)) - 0.02).abs() < 1e-9);
        // a long pause is kept short
        assert_eq!(smooth_dt(20.0, Some(10.0)), DT.0);
        // a clock that goes back does not make it negative
        assert_eq!(smooth_dt(9.0, Some(10.0)), 0.0);
        // the thinking wave stays between the floor and the floor plus its height
        for index in 0..9 {
            for step in 0..40 {
                let level = think_goal(step as f64 * 0.1, index);
                assert!((THINK.0..=THINK.0 + THINK.1).contains(&level));
            }
        }
        // the live touch of life keeps a steady sound alive but near its level
        let level = live_goal(1.0, 2.0, 3);
        assert!((0.72..=1.0).contains(&level));
    }

    #[test]
    fn the_dots_rise_fast_and_fall_slowly() {
        // from nothing towards a full dot, a short frame moves most of the way
        let up = smooth_frame(&[0.0], Some(&[1.0]), false, 0.0, 1.0 / 60.0);
        assert!(up[0] > 0.4);
        // from full towards nothing, the same frame moves less
        let down = smooth_frame(&[1.0], Some(&[0.0]), false, 0.0, 1.0 / 60.0);
        assert!(1.0 - down[0] < up[0]);
        // no target means silence
        assert_eq!(smooth_frame(&[0.5], None, false, 0.0, DT.0), [0.0]);
        // the row keeps its length, and thinking ignores the targets
        let row = smooth_frame(&[0.0; 9], Some(&[1.0; 9]), true, 0.0, 0.01);
        assert_eq!(row.len(), 9);
        assert!(row.iter().all(|level| *level > 0.0));
    }

    #[test]
    fn what_is_moving_and_what_a_message_reads() {
        assert!(is_active("listening"));
        assert!(is_active("locked"));
        assert!(is_active("thinking"));
        assert!(!is_active("idle"));
        assert!(!is_active("failed"));
        let mut announcement = Announcement::new("checkmark.circle.fill", "Notes ready");
        assert_eq!(announcement_line(&announcement), "Notes ready");
        assert_eq!(announcement.tint, "#FB923C");
        announcement.action = Some("Open".to_owned());
        assert_eq!(announcement_line(&announcement), "Notes ready · Open");
    }

    #[test]
    fn the_state() {
        let state = state("idle", "bottom", None);
        assert_eq!(state["active"], false);
        assert_eq!(state["vertical"], false);
        // resting, not open
        assert_eq!(state["width"], 44.0);
        assert_eq!(state["height"], 8.0);
        assert_eq!(state["panelWidth"], 520.0);
        assert_eq!(state["bars"], 9);
        assert!(state["announcement"].is_null());
        // listening opens it, and a side edge stands it up
        let open = state("listening", "left", Some(&Announcement::new("x", "Hi")));
        assert_eq!(open["width"], 34.0);
        assert_eq!(open["height"], 118.0);
        assert_eq!(open["vertical"], true);
        assert_eq!(open["announcement"], "Hi");
        assert_eq!(summary("idle", "bottom", 9).len(), 4);
        assert_eq!(summary("idle", "bottom", 9)[2].1, "9");
    }
}
