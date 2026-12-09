#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/Phone/AppleStyle.swift`: the soft glow an agent's
//! colour leaves behind a session, drawn as a mesh that drifts slowly like the background of a music app.
//!
//! One rule matters: an agent whose colour is white or grey — VS Code, Cursor — would leave a dull grey
//! haze, so it glows in a deep blue instead. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The colour a colourless agent glows in.
pub const DULL_GLOW: &str = "#3B5BDB";

/// A colour is colourful enough to glow in when its saturation reaches this.
pub const SATURATION_FLOOR: f64 = 0.25;

/// The mesh is three by three points.
pub const GRID: usize = 3;

/// How far the middle points drift from the centre, at most.
pub const DRIFT: f64 = 0.12;

/// The glow's opacities, from the top of the card down.
pub const ALPHAS: [f64; 9] = [0.42, 0.26, 0.36, 0.16, 0.06, 0.14, 0.0, 0.0, 0.0];

/// How many frames a second the drift runs at.
pub const FRAMES: u32 = 30;

/// The colour an agent glows in: itself when it is colourful enough, a deep blue when it is not.
pub fn glow_hex(hex: &str) -> String {
    let digits = hex.trim_start_matches('#');
    let Ok(value) = i64::from_str_radix(digits, 16) else {
        return DULL_GLOW.to_owned();
    };
    if digits.len() != 6 {
        return DULL_GLOW.to_owned();
    }
    let (r, g, b) =
        (((value >> 16) & 0xFF) as f64 / 255.0, ((value >> 8) & 0xFF) as f64 / 255.0, (value & 0xFF) as f64 / 255.0);
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    let saturation = if high == 0.0 { 0.0 } else { (high - low) / high };
    if saturation < SATURATION_FLOOR { DULL_GLOW.to_owned() } else { hex.to_owned() }
}

/// The nine points of the mesh at a moment: the middle ones drift, the edges stay put.
pub fn points(t: f64) -> Vec<(f64, f64)> {
    let top_x = 0.5 + 0.1 * (t * 0.31).sin();
    let left_y = 0.5 + 0.08 * (t * 0.27).cos();
    let mid_x = 0.5 + DRIFT * (t * 0.23).cos();
    let mid_y = 0.45 + 0.1 * (t * 0.37).sin();
    let right_y = 0.5 + 0.08 * (t * 0.29).sin();
    let bottom_x = 0.5 + 0.1 * (t * 0.33).cos();
    vec![
        (0.0, 0.0),
        (top_x, 0.0),
        (1.0, 0.0),
        (0.0, left_y),
        (mid_x, mid_y),
        (1.0, right_y),
        (0.0, 1.0),
        (bottom_x, 1.0),
        (1.0, 1.0),
    ]
}

/// How many points drift.
pub fn drifting(points: &[(f64, f64)]) -> usize {
    points.iter().filter(|(x, y)| *x != 0.0 && *x != 1.0 || *y != 0.0 && *y != 1.0).count()
}

/// The glow's colours, from the top down, with the last three clear.
pub fn alphas(hex: &str) -> Vec<(String, f64)> {
    let base = glow_hex(hex);
    ALPHAS.iter().map(|alpha| (base.clone(), *alpha)).collect()
}

/// The moment the drift is measured from, wrapped so a long-running app does not lose precision.
pub fn wrapped(seconds: f64) -> f64 {
    seconds.rem_euclid(3_600.0)
}

/// The interval between frames, in milliseconds.
pub fn frame_ms() -> u64 {
    (1_000 / FRAMES) as u64
}

/// Whether a colour is dull enough to be replaced by the glow (white, black, grey).
pub fn is_dull(hex: &str) -> bool {
    glow_hex(hex) == DULL_GLOW
}

/// The middle point of the mesh, which is the one that moves the most.
pub fn center(t: f64) -> (f64, f64) {
    points(t)[4]
}

/// How far the middle point is from the card's centre, at a moment.
pub fn drift(t: f64) -> f64 {
    let (x, y) = center(t);
    ((x - 0.5).powi(2) + (y - 0.5).powi(2)).sqrt()
}

/// The colour a card shows for an agent: the glow, never a colour that is not one.
pub fn backdrop_hex(hex: &str) -> String {
    if is_dull(hex) { DULL_GLOW.to_owned() } else { hex.to_owned() }
}

/// Whether the mesh still animates at a moment: the edges are fixed, so only the middle does.
pub fn animates(t: f64) -> bool {
    drift(t) > 0.0 || center(t) != (0.5, 0.5)
}

/// The line a card shows: which colour the glow takes.
pub fn glow_line(hex: &str) -> String {
    if glow_hex(hex) == DULL_GLOW && !hex.eq_ignore_ascii_case(DULL_GLOW) {
        format!("{hex} is dull · glowing {DULL_GLOW}")
    } else {
        format!("Glowing {hex}")
    }
}

/// Summary rows for the card.
pub fn summary(hex: &str) -> Vec<(&'static str, String)> {
    vec![
        ("glow", glow_hex(hex)),
        ("points", GRID.to_string()),
        ("frames", FRAMES.to_string()),
        ("dull", DULL_GLOW.to_owned()),
    ]
}

/// The state the card reads.
pub fn state(hex: &str, seconds: f64) -> Value {
    let points = points(wrapped(seconds));
    json!({
        "glow": glow_hex(hex),
        "dull": glow_hex(hex) == DULL_GLOW && !hex.eq_ignore_ascii_case(DULL_GLOW),
        "points": points.iter().map(|(x, y)| json!({ "x": (x * 1_000.0).round() / 1_000.0, "y": (y * 1_000.0).round() / 1_000.0 })).collect::<Vec<Value>>(),
        "drifting": drifting(&points),
        "frameMs": frame_ms(),
        "line": glow_line(hex),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(DULL_GLOW, "#3B5BDB");
        assert_eq!(SATURATION_FLOOR, 0.25);
        assert_eq!(GRID, 3);
        assert_eq!(ALPHAS.len(), 9);
        assert_eq!((ALPHAS[6], ALPHAS[7], ALPHAS[8]), (0.0, 0.0, 0.0));
        assert_eq!(FRAMES, 30);
        assert_eq!(frame_ms(), 33);
    }

    #[test]
    fn a_colourful_agent_keeps_its_colour() {
        // a saturated red
        assert_eq!(glow_hex("#FF0000"), "#FF0000");
        // a saturated purple
        assert_eq!(glow_hex("#8B5CF6"), "#8B5CF6");
        // the leading hash is optional to read but returned as given
        assert_eq!(glow_hex("1DB954"), "1DB954");
    }

    #[test]
    fn a_grey_agent_glows_blue() {
        // white, black and a flat grey have no saturation
        assert_eq!(glow_hex("#FFFFFF"), DULL_GLOW);
        assert_eq!(glow_hex("#000000"), DULL_GLOW);
        assert_eq!(glow_hex("#808080"), DULL_GLOW);
        // a barely tinted grey also reads dull
        assert_eq!(glow_hex("#7F8082"), DULL_GLOW);
        // something clearly coloured is kept
        assert_eq!(glow_hex("#E11D48"), "#E11D48");
    }

    #[test]
    fn a_colour_that_is_not_one() {
        assert_eq!(glow_hex("nothex"), DULL_GLOW);
        assert_eq!(glow_hex("#12345"), DULL_GLOW);
        assert_eq!(glow_hex("#GGGGGG"), DULL_GLOW);
        assert_eq!(glow_hex(""), DULL_GLOW);
    }

    #[test]
    fn the_edges_stay_put() {
        let points = points(0.0);
        assert_eq!(points.len(), GRID * GRID);
        // the four corners and the four edge middles hold their place
        assert_eq!(points[0], (0.0, 0.0));
        assert_eq!(points[2], (1.0, 0.0));
        assert_eq!(points[6], (0.0, 1.0));
        assert_eq!(points[8], (1.0, 1.0));
        // the centre drifts
        assert_eq!(drifting(&points), 5);
    }

    #[test]
    fn the_middle_drifts_within_its_band() {
        for step in 0..200 {
            let t = step as f64 * 0.37;
            let points = points(t);
            let (mid_x, mid_y) = points[4];
            // the centre stays inside the card, a little off centre
            assert!(mid_x > 0.3 && mid_x < 0.7, "mid x {mid_x} at {t}");
            assert!(mid_y > 0.2 && mid_y < 0.8, "mid y {mid_y} at {t}");
            // and its drift never exceeds the chosen band
            assert!((mid_x - 0.5).abs() <= DRIFT + 1e-9);
        }
    }

    #[test]
    fn the_drift_moves_with_the_clock() {
        let first = points(0.0);
        let later = points(10.0);
        // at least one point has moved
        assert!(first.iter().zip(later.iter()).any(|(left, right)| left != right));
        // but the edges are still the edges
        assert_eq!(first[0], later[0]);
        assert_eq!(first[8], later[8]);
    }

    #[test]
    fn the_glow_colours() {
        let colours = alphas("#8B5CF6");
        assert_eq!(colours.len(), 9);
        // every visible layer holds the glow's own colour
        assert!(colours[..6].iter().all(|(hex, _)| hex == "#8B5CF6"));
        // the last three are clear
        assert!(colours[6..].iter().all(|(_, alpha)| *alpha == 0.0));
        // a dull agent glows blue
        assert!(alphas("#FFFFFF").iter().all(|(hex, _)| hex == DULL_GLOW));
    }

    #[test]
    fn the_clock_wraps() {
        assert_eq!(wrapped(0.0), 0.0);
        assert_eq!(wrapped(3_600.0), 0.0);
        assert_eq!(wrapped(3_601.0), 1.0);
        assert_eq!(wrapped(-1.0), 3_599.0);
        // a long-running app never reaches bed again with a huge number
        assert!(wrapped(1_000_000.0) < 3_600.0);
    }

    #[test]
    fn words_and_state() {
        assert_eq!(glow_line("#FF0000"), "Glowing #FF0000");
        assert_eq!(glow_line("#FFFFFF"), "#FFFFFF is dull · glowing #3B5BDB");
        // the dull glow itself is not called dull
        assert_eq!(glow_line(DULL_GLOW), "Glowing #3B5BDB");
        let state = state("#8B5CF6", 0.0);
        assert_eq!(state["glow"], "#8B5CF6");
        assert_eq!(state["dull"], false);
        assert_eq!(state["points"].as_array().unwrap().len(), 9);
        assert_eq!(state["drifting"], 5);
        assert_eq!(state["frameMs"], 33);
        assert_eq!(summary("#FFFFFF").len(), 4);
        assert_eq!(summary("#FFFFFF")[0].1, DULL_GLOW);
    }

    #[test]
    fn the_extra_readers() {
        assert!(is_dull("#FFFFFF"));
        assert!(!is_dull("#FF0000"));
        // the middle drifts off centre, and keeps moving
        assert!(drift(0.0) > 0.0);
        assert!(animates(0.0));
        // a dull agent shows the blue, a colourful one itself
        assert_eq!(backdrop_hex("#FFFFFF"), DULL_GLOW);
        assert_eq!(backdrop_hex("#8B5CF6"), "#8B5CF6");
        // and the blue stands in for white, not for a colour that is not one
        assert!(!is_dull("#12345"));
    }
}
