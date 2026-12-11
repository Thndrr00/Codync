#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/live-files/canvas/logic.ts` (Apache 2.0): what a
//! finger lands on, what a picture being made says, the note and pen choices, a finger's stroke thinned to what draws
//! it, and a picture cropped to a part of itself.
//!
//! A shape smaller than a finger answers to a box `MIN_TARGET` points big around its middle; a line answers within a
//! finger's reach. A stroke keeps the last place the finger lifted, and while it holds more numbers than the canvas
//! allows its spacing doubles. A crop stays inside the picture and is never empty. Only `botInsights` uses this.
//!
//! `bdots_canvas_camera` moves over the endless plane; `bdots_sheet_camera` keeps a sheet's edges.

use serde_json::{Value, json};

/// How tall a frame's name is over its top edge, in points on screen.
pub const FRAME_NAME_H: f64 = 24.0;

/// The least a finger needs on screen.
pub const MIN_TARGET: f64 = 32.0;

/// A note's words' size on the canvas (world units).
pub const NOTE_TEXT: f64 = 16.0;

/// A note's inner padding (world units).
pub const NOTE_PAD: f64 = 14.0;

/// The most numbers (x, y, x, y…) one pen stroke keeps.
pub const STROKE_MAX: usize = 4000;

/// The least a crop's frame keeps on screen, in points.
pub const MIN_CROP: f64 = 32.0;

/// The note colors in the web's order.
pub const NOTE_ORDER: &[&str] = &["yellow", "pink", "blue", "green", "purple", "gray"];

/// The colors people draw with, in the pen bar's order: `(key, hex)`.
pub const PEN_INKS: &[(&str, &str)] =
    &[("red", "#e5484d"), ("ink", "#151514"), ("blue", "#0063d1"), ("green", "#2f9e44"), ("orange", "#f2a33a")];

/// A part of a picture, as fractions (0 to 1) of what it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CropRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// The pen as the person set it: pen or highlighter, a color, a size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PenStyle {
    pub tool: &'static str,
    pub color: &'static str,
    pub size: &'static str,
}

/// A stroke as a pen shape: its box and its points from the box's top-left corner.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub points: Vec<f64>,
}

/// A picture cropped to a part: its crop and its box on the canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cropped {
    pub crop: CropRect,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Distance from a point to a segment.
pub fn segment_distance(p: (f64, f64), line: (f64, f64, f64, f64)) -> f64 {
    let (x1, y1, x2, y2) = line;
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = dx * dx + dy * dy;
    let t = if len > 0.0 { (((p.0 - x1) * dx + (p.1 - y1) * dy) / len).clamp(0.0, 1.0) } else { 0.0 };
    let cx = p.0 - (x1 + t * dx);
    let cy = p.1 - (y1 + t * dy);
    (cx * cx + cy * cy).sqrt()
}

/// Whether the corner handle can stretch a shape: not an arrow (its ends move it), not locked.
pub fn stretchable(kind: &str, locked: bool) -> bool {
    !locked && kind != "arrow"
}

/// Pictures (and pictures being made) keep their proportions when stretched.
pub fn keeps_ratio(kind: &str) -> bool {
    kind == "image" || kind == "pending"
}

/// The size a new thing starts at: a note 200 square, a text line 320 by 60.
pub fn new_size(kind: &str) -> (f64, f64) {
    if kind == "note" { (200.0, 200.0) } else { (320.0, 60.0) }
}

/// A picture's size on the canvas from its pixels: as it is, its longest side at most 640.
pub fn picture_size(width: Option<f64>, height: Option<f64>) -> (f64, f64) {
    let w = width.filter(|w| *w > 0.0).unwrap_or(640.0);
    let h = height.filter(|h| *h > 0.0).unwrap_or(640.0);
    let k = (640.0 / w.max(h)).min(1.0);
    (w * k, h * k)
}

/// Each size's width in world units: the pen's lines, the highlighter's wide bands.
pub fn pen_width(tool: &str, size: &str) -> f64 {
    match (tool, size) {
        ("marker", "s") => 8.0,
        ("marker", "l") => 24.0,
        ("marker", _) => 16.0,
        (_, "s") => 2.0,
        (_, "l") => 8.0,
        _ => 4.0,
    }
}

/// What a stroke stores for a pen: its color, its width, and whether it is the highlighter.
pub fn stroke_of(pen: &PenStyle) -> (String, f64, bool) {
    (pen.color.to_owned(), pen_width(pen.tool, pen.size), pen.tool == "marker")
}

/// What a placeholder says, as a key: waiting, being made, or why it failed.
pub fn pending_words(status: &str, error: Option<&str>) -> String {
    match status {
        "queued" => "live.images.queued".to_owned(),
        "running" => "live.images.making".to_owned(),
        _ => format!("live.images.failed.{}", failure_key(error)),
    }
}

/// A failure's code ("no_key") as its words' key ("noKey"); "other" for a code this build doesn't know.
pub fn failure_key(code: Option<&str>) -> &'static str {
    match code {
        Some("no_key") => "noKey",
        Some("too_many") => "tooMany",
        Some("budget") => "budget",
        Some("limit") => "limit",
        Some("blocked") => "blocked",
        Some("provider") => "provider",
        _ => "other",
    }
}

/// Whether "Try again" can bring a failed placeholder back: its request is known and it is the person's turn.
pub fn retryable(kind: &str, status: &str, has_request: bool) -> bool {
    kind == "pending" && status == "failed" && has_request
}

/// Image shapes among the chosen ones, as `(id, kind, has_asset)` rows.
pub fn chosen_pictures(ids: &[String], shapes: &[(String, String, bool)]) -> Vec<String> {
    ids.iter()
        .filter(|id| shapes.iter().any(|(shape, kind, asset)| shape == *id && kind == "image" && *asset))
        .cloned()
        .collect()
}

/// A finger's stroke as few points as draw it; the last always stays, and spacing doubles while over `max`.
pub fn thin_points(points: &[f64], min: f64, max: usize) -> Vec<f64> {
    let n = points.len() / 2 * 2;
    if n == 0 {
        return Vec::new();
    }
    let mut step = if min > 0.0 { min } else { 0.0 };
    for _ in 0..24 {
        let mut kept: Vec<f64> = vec![points[0], points[1]];
        let mut i = 2;
        while i < n {
            let (x, y) = (points[i], points[i + 1]);
            let lx = kept[kept.len() - 2];
            let ly = kept[kept.len() - 1];
            let last = i == n - 2;
            if ((x - lx) * (x - lx) + (y - ly) * (y - ly)).sqrt() >= step {
                kept.push(x);
                kept.push(y);
            } else if last && (x != lx || y != ly) {
                // The finger's last place replaces the last one kept (too close to keep both).
                if kept.len() > 2 {
                    let at = kept.len() - 2;
                    kept[at] = x;
                    kept[at + 1] = y;
                } else {
                    kept.push(x);
                    kept.push(y);
                }
            }
            i += 2;
        }
        if kept.len() <= max {
            return kept;
        }
        step = (step * 2.0).max(1.0);
    }
    points[..max.min(n)].to_vec()
}

/// A number in hundredths.
fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// A stroke as a pen shape: its box (world units) and its points from the box's top-left corner; null for none.
pub fn stroke_shape(points: &[f64]) -> Option<Stroke> {
    let n = points.len() / 2 * 2;
    if n == 0 {
        return None;
    }
    let (mut min_x, mut min_y) = (points[0], points[1]);
    let (mut max_x, mut max_y) = (min_x, min_y);
    for i in (2..n).step_by(2) {
        let (x, y) = (points[i], points[i + 1]);
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let mut rel = Vec::with_capacity(n);
    for i in (0..n).step_by(2) {
        rel.push(round2(points[i] - min_x));
        rel.push(round2(points[i + 1] - min_y));
    }
    Some(Stroke { x: min_x, y: min_y, w: (max_x - min_x).max(1.0), h: (max_y - min_y).max(1.0), points: rel })
}

/// Whether a color is near black (the ink people draw with), which the dark theme draws light.
pub fn is_ink(color: &str) -> bool {
    let hex = color.strip_prefix('#').unwrap_or(color);
    let full: String =
        if hex.len() == 3 { hex.chars().flat_map(|ch| [ch, ch]).collect() } else { hex.chars().take(6).collect() };
    if full.len() != 6 || !full.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return false;
    }
    let n = u32::from_str_radix(&full, 16).unwrap_or(0);
    let r = f64::from((n >> 16) & 255);
    let g = f64::from((n >> 8) & 255);
    let b = f64::from(n & 255);
    0.2126 * r + 0.7152 * g + 0.0722 * b < 48.0
}

/// A fraction kept between zero and one.
fn unit(value: f64) -> f64 {
    if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 }
}

/// A fraction in ten-thousandths.
fn round4(value: f64) -> f64 {
    (value * 10_000.0).round() / 10_000.0
}

/// A part kept inside the picture, never empty.
pub fn clamp_crop(part: &CropRect) -> CropRect {
    let x = unit(part.x);
    let y = unit(part.y);
    CropRect { x, y, w: unit(part.w).min(1.0 - x).max(0.01), h: unit(part.h).min(1.0 - y).max(0.01) }
}

/// A picture cropped to `part` of what it shows: its crop inside the crop it had, and its box (the kept part stays).
pub fn cropped_picture(x: f64, y: f64, w: f64, h: f64, crop: Option<&CropRect>, part: &CropRect) -> Cropped {
    let p = clamp_crop(part);
    let c = crop.copied().unwrap_or(CropRect { x: 0.0, y: 0.0, w: 1.0, h: 1.0 });
    Cropped {
        crop: CropRect {
            x: round4(c.x + p.x * c.w),
            y: round4(c.y + p.y * c.h),
            w: round4(p.w * c.w),
            h: round4(p.h * c.h),
        },
        x: x + p.x * w,
        y: y + p.y * h,
        w: p.w * w,
        h: p.h * h,
    }
}

/// The filled head at an arrow's end: its three corners, `size` long along the line.
pub fn arrow_head(line: (f64, f64, f64, f64), size: f64) -> [f64; 6] {
    let (x1, y1, x2, y2) = line;
    let dx = x2 - x1;
    let dy = y2 - y1;
    let len = {
        let len = (dx * dx + dy * dy).sqrt();
        if len > 0.0 { len } else { 1.0 }
    };
    let ux = dx / len;
    let uy = dy / len;
    let bx = x2 - ux * size;
    let by = y2 - uy * size;
    let half = size * 0.55;
    [x2, y2, bx - uy * half, by + ux * half, bx + uy * half, by - ux * half]
}

/// The state the card reads.
pub fn view() -> Value {
    let line = (0.0, 0.0, 10.0, 0.0);
    let raw = [0.0, 0.0, 5.0, 0.0, 10.0, 0.0, 10.2, 0.0];
    let kept = thin_points(&raw, 1.0, STROKE_MAX);
    let stroke = stroke_shape(&kept);
    let pen = PenStyle { tool: "pen", color: "#151514", size: "m" };
    let (color, width, marker) = stroke_of(&pen);
    let part = CropRect { x: 0.5, y: 0.5, w: 0.5, h: 0.5 };
    let cropped = cropped_picture(100.0, 50.0, 200.0, 100.0, None, &part);
    let picture = picture_size(Some(1280.0), Some(640.0));
    json!({
        "headline": format!("{} points · {:.0} pen", kept.len() / 2, width),
        "tone": if marker { "accent" } else { "secondary" },
        "icon": "scribble",
        "distance": segment_distance((5.0, 5.0), line),
        "target": MIN_TARGET,
        "frameName": FRAME_NAME_H,
        "note": { "text": NOTE_TEXT, "pad": NOTE_PAD, "colors": NOTE_ORDER },
        "newNote": { "w": new_size("note").0, "h": new_size("note").1 },
        "newText": { "w": new_size("text").0, "h": new_size("text").1 },
        "picture": { "w": picture.0, "h": picture.1 },
        "pen": { "color": color, "width": width, "marker": marker },
        "inks": PEN_INKS.iter().map(|(key, ink)| json!({ "key": key, "color": ink })).collect::<Vec<_>>(),
        "pending": pending_words("failed", Some("no_key")),
        "failure": failure_key(Some("too_many")),
        "retryable": retryable("pending", "failed", true),
        "ink": { "black": is_ink("#151514"), "white": is_ink("#ffffff") },
        "stroke": stroke,
        "cropped": { "crop": cropped.crop, "x": cropped.x, "y": cropped.y, "w": cropped.w, "h": cropped.h },
        "head": arrow_head(line, 4.0),
        "minCrop": MIN_CROP,
        "line": format!("{} points · {:.0}×{:.0}", kept.len() / 2, picture.0, picture.1),
        "summary": [
            { "key": "points", "value": (kept.len() / 2).to_string() },
            { "key": "pen", "value": format!("{width:.0}") },
            { "key": "note", "value": NOTE_ORDER.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn constants() {
        assert_eq!(FRAME_NAME_H, 24.0);
        assert_eq!(MIN_TARGET, 32.0);
        assert_eq!((NOTE_TEXT, NOTE_PAD), (16.0, 14.0));
        assert_eq!(STROKE_MAX, 4000);
        assert_eq!(MIN_CROP, 32.0);
        assert_eq!(NOTE_ORDER.len(), 6);
        assert_eq!(PEN_INKS.len(), 5);
        assert_eq!(PEN_INKS[1], ("ink", "#151514"));
    }

    #[test]
    fn a_points_distance_to_a_line() {
        let line = (0.0, 0.0, 10.0, 0.0);
        assert_eq!(segment_distance((0.0, 0.0), line), 0.0);
        assert_eq!(segment_distance((5.0, 5.0), line), 5.0);
        // past the end, the end's distance
        assert_eq!(segment_distance((20.0, 0.0), line), 10.0);
        assert_eq!(segment_distance((-4.0, 3.0), line), 5.0);
        // a line with no length is its point
        assert_eq!(segment_distance((3.0, 4.0), (0.0, 0.0, 0.0, 0.0)), 5.0);
    }

    #[test]
    fn what_a_shape_allows() {
        assert!(stretchable("note", false));
        assert!(!stretchable("note", true));
        // an arrow's ends are what move it
        assert!(!stretchable("arrow", false));
        assert!(keeps_ratio("image"));
        assert!(keeps_ratio("pending"));
        assert!(!keeps_ratio("note"));
        assert_eq!(new_size("note"), (200.0, 200.0));
        assert_eq!(new_size("text"), (320.0, 60.0));
    }

    #[test]
    fn a_pictures_size() {
        assert_eq!(picture_size(None, None), (640.0, 640.0));
        // its longest side is the canvas's
        assert_eq!(picture_size(Some(1280.0), Some(640.0)), (640.0, 320.0));
        // a small one is as it is
        assert_eq!(picture_size(Some(200.0), Some(100.0)), (200.0, 100.0));
        // a size of nothing reads as the default
        assert_eq!(picture_size(Some(0.0), Some(-5.0)), (640.0, 640.0));
    }

    #[test]
    fn the_pen() {
        assert_eq!(pen_width("pen", "s"), 2.0);
        assert_eq!(pen_width("pen", "m"), 4.0);
        assert_eq!(pen_width("pen", "l"), 8.0);
        assert_eq!(pen_width("marker", "s"), 8.0);
        assert_eq!(pen_width("marker", "m"), 16.0);
        assert_eq!(pen_width("marker", "l"), 24.0);
        let pen = PenStyle { tool: "marker", color: "#e5484d", size: "l" };
        assert_eq!(stroke_of(&pen), ("#e5484d".to_owned(), 24.0, true));
        let pen = PenStyle { tool: "pen", color: "#151514", size: "m" };
        assert_eq!(stroke_of(&pen), ("#151514".to_owned(), 4.0, false));
    }

    #[test]
    fn what_a_placeholder_says() {
        assert_eq!(pending_words("queued", None), "live.images.queued");
        assert_eq!(pending_words("running", None), "live.images.making");
        assert_eq!(pending_words("failed", Some("no_key")), "live.images.failed.noKey");
        assert_eq!(failure_key(Some("no_key")), "noKey");
        assert_eq!(failure_key(Some("too_many")), "tooMany");
        assert_eq!(failure_key(Some("budget")), "budget");
        assert_eq!(failure_key(Some("limit")), "limit");
        assert_eq!(failure_key(None), "other");
        assert_eq!(failure_key(Some("weird")), "other");
        assert!(retryable("pending", "failed", true));
        assert!(!retryable("pending", "failed", false));
        assert!(!retryable("pending", "running", true));
        assert!(!retryable("image", "failed", true));
    }

    #[test]
    fn the_chosen_pictures() {
        let shapes = vec![
            ("a".to_owned(), "image".to_owned(), true),
            ("b".to_owned(), "image".to_owned(), false),
            ("c".to_owned(), "note".to_owned(), true),
        ];
        let ids = vec!["a".to_owned(), "b".to_owned(), "c".to_owned(), "gone".to_owned()];
        assert_eq!(chosen_pictures(&ids, &shapes), ["a"]);
    }

    #[test]
    fn a_thinned_stroke() {
        // points closer than the least go; the finger's last place replaces the kept one
        let thinned = thin_points(&[0.0, 0.0, 0.1, 0.0, 10.0, 0.0, 10.2, 0.0], 1.0, STROKE_MAX);
        assert_eq!(thinned, [0.0, 0.0, 10.2, 0.0]);
        // an odd last number is dropped
        let thinned = thin_points(&[0.0, 0.0, 5.0, 0.0, 99.0], 1.0, STROKE_MAX);
        assert_eq!(thinned, [0.0, 0.0, 5.0, 0.0]);
        // one point is one point
        assert_eq!(thin_points(&[4.0, 6.0], 1.0, STROKE_MAX), [4.0, 6.0]);
        assert_eq!(thin_points(&[], 1.0, STROKE_MAX), Vec::<f64>::new());
        // over the canvas's room, the spacing doubles until it fits
        let many: Vec<f64> = (0..100).flat_map(|i| [f64::from(i), 0.0]).collect();
        let thinned = thin_points(&many, 0.5, 20);
        assert!(thinned.len() <= 20);
        assert_eq!(&thinned[..2], [0.0, 0.0]);
    }

    #[test]
    fn a_stroke_shape() {
        let stroke = stroke_shape(&[10.0, 20.0, 30.0, 40.0]).unwrap();
        assert_eq!((stroke.x, stroke.y), (10.0, 20.0));
        assert_eq!((stroke.w, stroke.h), (20.0, 20.0));
        assert_eq!(stroke.points, [0.0, 0.0, 20.0, 20.0]);
        // a box never collapses to nothing
        let dot = stroke_shape(&[7.0, 8.0]).unwrap();
        assert_eq!((dot.w, dot.h), (1.0, 1.0));
        assert_eq!(stroke_shape(&[]), None);
    }

    #[test]
    fn the_ink() {
        assert!(is_ink("#151514"));
        assert!(is_ink("#111"));
        assert!(!is_ink("#ffffff"));
        assert!(!is_ink("#e5484d"));
        assert!(!is_ink("not a color"));
        assert!(!is_ink(""));
    }

    #[test]
    fn a_crop_stays_inside() {
        let kept = clamp_crop(&CropRect { x: 2.0, y: -1.0, w: 0.5, h: 0.5 });
        assert_eq!((kept.x, kept.y, kept.w, kept.h), (1.0, 0.0, 0.01, 0.5));
        // a width past the edge is cut to it
        let kept = clamp_crop(&CropRect { x: 0.6, y: 0.0, w: 0.9, h: 1.0 });
        assert!(close(kept.w, 0.4));
        // nothing is never empty
        let kept = clamp_crop(&CropRect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 });
        assert_eq!((kept.w, kept.h), (0.01, 0.01));
        // a value that isn't a number is nothing
        let kept = clamp_crop(&CropRect { x: f64::NAN, y: f64::INFINITY, w: 0.5, h: 0.5 });
        assert_eq!((kept.x, kept.y), (0.0, 0.0));
    }

    #[test]
    fn a_cropped_picture() {
        let part = CropRect { x: 0.5, y: 0.5, w: 0.5, h: 0.5 };
        let cropped = cropped_picture(100.0, 50.0, 200.0, 100.0, None, &part);
        // half of it, kept where it was
        assert_eq!((cropped.x, cropped.y, cropped.w, cropped.h), (200.0, 100.0, 100.0, 50.0));
        assert_eq!((cropped.crop.x, cropped.crop.y, cropped.crop.w, cropped.crop.h), (0.5, 0.5, 0.5, 0.5));
        // inside the crop it had
        let had = CropRect { x: 0.2, y: 0.2, w: 0.4, h: 0.4 };
        let cropped = cropped_picture(0.0, 0.0, 100.0, 100.0, Some(&had), &part);
        assert!(close(cropped.crop.x, 0.4));
        assert!(close(cropped.crop.w, 0.2));
        // a part of nothing is the whole picture's edge, not outside it
        let none = CropRect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 };
        let cropped = cropped_picture(0.0, 0.0, 100.0, 100.0, None, &none);
        assert_eq!((cropped.w, cropped.h), (1.0, 1.0));
    }

    #[test]
    fn an_arrows_head() {
        let head = arrow_head((0.0, 0.0, 10.0, 0.0), 4.0);
        assert_eq!(head[0], 10.0);
        assert_eq!(head[1], 0.0);
        assert!(close(head[2], 6.0));
        assert!(close(head[3], 2.2));
        assert!(close(head[4], 6.0));
        assert!(close(head[5], -2.2));
        // a line with no length doesn't divide by it
        let head = arrow_head((5.0, 5.0, 5.0, 5.0), 4.0);
        assert_eq!(head[2].is_finite(), true);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["distance"], 5.0);
        assert_eq!(state["newNote"]["w"], 200.0);
        assert_eq!(state["picture"]["w"], 640.0);
        assert_eq!(state["picture"]["h"], 320.0);
        assert_eq!(state["pen"]["width"], 4.0);
        assert_eq!(state["pending"], "live.images.failed.noKey");
        assert_eq!(state["failure"], "tooMany");
        assert_eq!(state["retryable"], true);
        assert_eq!(state["ink"]["black"], true);
        assert_eq!(state["ink"]["white"], false);
        assert_eq!(state["inks"].as_array().unwrap().len(), 5);
        assert_eq!(state["stroke"]["w"], 10.2);
        assert_eq!(state["cropped"]["w"], 100.0);
        assert_eq!(state["summary"][0]["key"], "points");
        assert!(state["line"].as_str().unwrap().contains("640×320"));
    }
}
