#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/mochi/greeting.ts`: greeting timing, reference
//! geometry and Mochi's bounding box. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Greeting timeline markers (T).
pub const TIMELINE: [(&str, f64); 14] = [
    ("pop0", 1.3),
    ("pop1", 1.45),
    ("content0", 2.4),
    ("tuck0", 2.45),
    ("tuck1", 2.7),
    ("badge", 2.72),
    ("down0", 2.85),
    ("down1", 3.45),
    ("blink2", 3.7),
    ("tint0", 3.85),
    ("tint1", 4.15),
    ("end", 4.6),
    ("autoLeave", 4.9),
    ("COLLAPSE", 0.34),
];

/// Width of the reference greeting space (GREETING_W).
pub const GREETING_W: f64 = 640.0;

/// Height of the reference greeting space (GREETING_H).
pub const GREETING_H: f64 = 150.0;

/// Width/height ratio of Mochi's body (ASP).
pub const ASP: f64 = 1.34;

/// Width of the compact island the greeting lands in.
pub const COMPACT_W: f64 = 288.0;

/// Height of the notch the greeting lands in.
pub const NOTCH_H: f64 = 32.0;

/// Marker value by name.
pub fn time_of(name: &str) -> f64 {
    TIMELINE.iter().find(|(candidate, _)| *candidate == name).map_or(0.0, |(_, value)| *value)
}

/// End of the greeting (GREETING_END).
pub fn greeting_end() -> f64 {
    time_of("end")
}

/// Auto-leave time of the greeting.
pub fn auto_leave() -> f64 {
    time_of("autoLeave")
}

/// Diameter of Mochi in the compact island.
pub fn compact_diameter() -> f64 {
    (20.0).min((NOTCH_H - 6.0).max(0.0))
}

/// Half-height of a body of the given height (hb / 2).
pub fn half_height(hb: f64) -> f64 {
    hb / 2.0
}

/// Half-width of a body with the Mochi aspect ratio (hh * ASP).
pub fn half_width(hb: f64) -> f64 {
    half_height(hb) * ASP
}

/// Whether a pose is too small to have visible bounds.
pub fn is_tiny(hb: f64) -> bool {
    half_height(hb) <= 0.4
}

/// Bounds of a pose in the reference space (mochiBounds, without hands).
pub fn mochi_bounds(p: &Value) -> Value {
    let x = p["x"].as_f64().unwrap_or(0.0);
    let y = p["y"].as_f64().unwrap_or(0.0);
    let sx = p["sx"].as_f64().unwrap_or(1.0);
    let sy = p["sy"].as_f64().unwrap_or(1.0);
    let hb = p["hb"].as_f64().unwrap_or(0.0);
    let hh = half_height(hb);
    let hw = half_width(hb);
    json!({
        "left": x - hw * sx,
        "right": x + hw * sx,
        "top": y - hh * sy,
        "bottom": y + hh * sy,
    })
}

/// Whether a pose's bounds stay inside the greeting space (boundsInside).
pub fn bounds_inside(bounds: &Value) -> bool {
    bounds["left"].as_f64().unwrap_or(f64::MIN) >= 0.0
        && bounds["right"].as_f64().unwrap_or(f64::MAX) <= GREETING_W
        && bounds["top"].as_f64().unwrap_or(f64::MIN) >= 0.0
        && bounds["bottom"].as_f64().unwrap_or(f64::MAX) <= GREETING_H
}

/// Blend between two pose values with an eased factor (lerp).
pub fn blend(from: f64, to: f64, k: f64) -> f64 {
    crate::bdots_anim::lerp(from, to, k)
}

/// Collapse progress at `t` after a collapse began at `tc`.
pub fn collapse_progress(t: f64, tc: f64) -> f64 {
    crate::bdots_anim::seg(t, tc, tc + time_of("COLLAPSE"))
}

/// Eased collapse factor, matching the island's 340 ms close curve.
pub fn collapse_ease(t: f64, tc: f64) -> f64 {
    let k = collapse_progress(t, tc);
    if k >= 1.0 { 1.0 } else { crate::bdots_anim::close_curve(k) }
}

/// Whether a time is inside the greeting.
pub fn in_greeting(t: f64) -> bool {
    (0.0..=greeting_end()).contains(&t)
}

/// One line describing a pose (poseLine).
pub fn pose_line(p: &Value) -> String {
    format!(
        "{:.0},{:.0} · {:.0}",
        p["x"].as_f64().unwrap_or(0.0),
        p["y"].as_f64().unwrap_or(0.0),
        p["hb"].as_f64().unwrap_or(0.0)
    )
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(markers: usize, width: u64, height: u64, auto: bool) -> Vec<(&'static str, String)> {
    vec![
        ("markers", count_label(markers)),
        ("width", format!("{width}")),
        ("height", format!("{height}")),
        ("auto", if auto { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeline_and_geometry() {
        assert_eq!(TIMELINE.len(), 14);
        assert_eq!(GREETING_W, 640.0);
        assert_eq!(GREETING_H, 150.0);
        assert_eq!(ASP, 1.34);
        assert_eq!(COMPACT_W, 288.0);
        assert_eq!(NOTCH_H, 32.0);
        assert_eq!(time_of("end"), 4.6);
        assert_eq!(greeting_end(), 4.6);
        assert_eq!(auto_leave(), 4.9);
        assert_eq!(compact_diameter(), 20.0);
        assert_eq!(half_height(58.0), 29.0);
        assert_eq!(half_width(58.0), 29.0 * ASP);
        assert!(is_tiny(0.2));
        assert!(!is_tiny(58.0));
    }

    #[test]
    fn bounds() {
        let pose = json!({"x":320.0,"y":90.0,"sx":1.0,"sy":1.0,"hb":58.0});
        let bounds = mochi_bounds(&pose);
        assert_eq!(bounds["left"], 320.0 - 29.0 * ASP);
        assert_eq!(bounds["right"], 320.0 + 29.0 * ASP);
        assert!(!bounds_inside(&bounds));
        let centered = json!({"x":320.0,"y":75.0,"sx":1.0,"sy":1.0,"hb":20.0});
        assert!(bounds_inside(&mochi_bounds(&centered)));
        assert_eq!(mochi_bounds(&json!({"hb":0.2}))["left"], -half_width(0.2));
    }

    #[test]
    fn collapse_and_presentation() {
        assert_eq!(blend(0.0, 10.0, 0.5), 5.0);
        assert_eq!(collapse_progress(2.6, 2.5), 0.5);
        assert_eq!(collapse_ease(3.0, 2.5), 1.0);
        assert!(in_greeting(1.0));
        assert!(!in_greeting(5.0));
        assert!(pose_line(&json!({"x":320.0,"y":90.0,"hb":58.0})).contains("320"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(14, 640, 150, true).len(), 4);
    }
}
