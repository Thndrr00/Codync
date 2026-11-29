#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/hub/frames.ts`: when the hub canvases are drawn
//! and whether a canvas is on screen. Only `botInsights` calls this.

use serde_json::{Map, Value, json};

/// Fields of a canvas box (Box).
pub const BOX_FIELDS: [&str; 6] = ["top", "left", "bottom", "right", "width", "height"];

/// Page-visibility value that allows frames (pageVisibility === "visible").
pub const VISIBLE_PAGE: &str = "visible";

/// Page-visibility states that never allow frames.
pub const HIDDEN_PAGES: [&str; 3] = ["hidden", "prerender", "unloaded"];

/// Default viewport used by the card: the island's panel size.
pub const VIEWPORT: (u64, u64) = (720, 320);

/// A box from JSON, or `None` if any field is missing or not finite.
pub fn read_box(value: &Value) -> Option<Value> {
    let mut box_value = Map::new();
    for field in BOX_FIELDS {
        let number = value.get(field)?.as_f64()?;
        if !number.is_finite() {
            return None;
        }
        box_value.insert((*field).to_owned(), Value::from(number));
    }
    Some(Value::Object(box_value))
}

/// Whether a box has positive size and coherent edges.
pub fn is_valid_box(box_value: &Value) -> bool {
    is_laid_out(box_value)
        && box_value["right"].as_f64().unwrap_or(f64::MIN) >= box_value["left"].as_f64().unwrap_or(f64::MAX)
        && box_value["bottom"].as_f64().unwrap_or(f64::MIN) >= box_value["top"].as_f64().unwrap_or(f64::MAX)
}

/// Whether a canvas has a layout at all.
pub fn is_laid_out(box_value: &Value) -> bool {
    box_value["width"].as_f64().unwrap_or(0.0) > 0.0 && box_value["height"].as_f64().unwrap_or(0.0) > 0.0
}

/// Area of a box in square points.
pub fn box_area(box_value: &Value) -> f64 {
    box_value["width"].as_f64().unwrap_or(0.0) * box_value["height"].as_f64().unwrap_or(0.0)
}

/// Whether the loop should ask for another frame (shouldAnimate).
pub fn should_animate(live: usize, page_visibility: &str, window_shown: bool) -> bool {
    live > 0 && window_shown && page_visibility == VISIBLE_PAGE
}

/// Whether a canvas at `box_value` shows at least one pixel of the viewport (onScreen).
pub fn on_screen(box_value: &Value, width: f64, height: f64) -> bool {
    box_value["width"].as_f64().unwrap_or(0.0) > 0.0
        && box_value["height"].as_f64().unwrap_or(0.0) > 0.0
        && box_value["bottom"].as_f64().unwrap_or(0.0) > 0.0
        && box_value["right"].as_f64().unwrap_or(0.0) > 0.0
        && box_value["top"].as_f64().unwrap_or(f64::MAX) < height
        && box_value["left"].as_f64().unwrap_or(f64::MAX) < width
}

/// Visible pixels of a box clipped to the viewport.
pub fn visible_pixels(box_value: &Value, width: f64, height: f64) -> f64 {
    let left = box_value["left"].as_f64().unwrap_or(0.0).max(0.0);
    let right = box_value["right"].as_f64().unwrap_or(0.0).min(width);
    let top = box_value["top"].as_f64().unwrap_or(0.0).max(0.0);
    let bottom = box_value["bottom"].as_f64().unwrap_or(0.0).min(height);
    (right - left).max(0.0) * (bottom - top).max(0.0)
}

/// Whether part of a box falls outside the viewport.
pub fn is_clipped(box_value: &Value, width: f64, height: f64) -> bool {
    box_value["left"].as_f64().unwrap_or(0.0) < 0.0
        || box_value["top"].as_f64().unwrap_or(0.0) < 0.0
        || box_value["right"].as_f64().unwrap_or(0.0) > width
        || box_value["bottom"].as_f64().unwrap_or(0.0) > height
}

/// Whether a box has been scrolled fully out of the viewport vertically.
pub fn is_scrolled_out(box_value: &Value, height: f64) -> bool {
    box_value["bottom"].as_f64().unwrap_or(0.0) <= 0.0 || box_value["top"].as_f64().unwrap_or(0.0) >= height
}

/// Whether a page-visibility state allows frames.
pub fn is_visible_page(page_visibility: &str) -> bool {
    page_visibility == VISIBLE_PAGE && !HIDDEN_PAGES.contains(&page_visibility)
}

/// Number of frames the loop may ask for at this gate.
pub fn frame_budget(live: usize, page_visibility: &str, window_shown: bool) -> u8 {
    u8::from(should_animate(live, page_visibility, window_shown))
}

/// Why the frame loop is idle or drawing.
pub fn gate_reason(live: usize, page_visibility: &str, window_shown: bool) -> &'static str {
    if live == 0 {
        "idle"
    } else if !window_shown {
        "window-hidden"
    } else if !is_visible_page(page_visibility) {
        "page-hidden"
    } else {
        "draw"
    }
}

/// A box clipped to the viewport, with recomputed size.
pub fn clamp_box_to_viewport(box_value: &Value, width: f64, height: f64) -> Value {
    let left = box_value["left"].as_f64().unwrap_or(0.0).clamp(0.0, width);
    let right = box_value["right"].as_f64().unwrap_or(0.0).clamp(0.0, width);
    let top = box_value["top"].as_f64().unwrap_or(0.0).clamp(0.0, height);
    let bottom = box_value["bottom"].as_f64().unwrap_or(0.0).clamp(0.0, height);
    json!({
        "left": left, "right": right, "top": top, "bottom": bottom,
        "width": (right - left).max(0.0), "height": (bottom - top).max(0.0),
    })
}

/// Bounding box containing two boxes.
pub fn merge_boxes(left: &Value, right: &Value) -> Value {
    let x1 = left["left"].as_f64().unwrap_or(0.0).min(right["left"].as_f64().unwrap_or(0.0));
    let x2 = left["right"].as_f64().unwrap_or(0.0).max(right["right"].as_f64().unwrap_or(0.0));
    let y1 = left["top"].as_f64().unwrap_or(0.0).min(right["top"].as_f64().unwrap_or(0.0));
    let y2 = left["bottom"].as_f64().unwrap_or(0.0).max(right["bottom"].as_f64().unwrap_or(0.0));
    json!({"left":x1,"right":x2,"top":y1,"bottom":y2,"width":(x2-x1).max(0.0),"height":(y2-y1).max(0.0)})
}

/// Number of boxes showing at least one pixel of the viewport.
pub fn on_screen_count(boxes: &[Value], width: f64, height: f64) -> usize {
    boxes.iter().filter(|box_value| on_screen(box_value, width, height)).count()
}

/// First box showing at least one pixel of the viewport.
pub fn first_on_screen(boxes: &[Value], width: f64, height: f64) -> Option<Value> {
    boxes.iter().find(|box_value| on_screen(box_value, width, height)).cloned()
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(live: usize, boxes: usize, page_visibility: &str, window_shown: bool) -> Vec<(&'static str, String)> {
    vec![
        ("live", count_label(live)),
        ("boxes", count_label(boxes)),
        ("gate", gate_reason(live, page_visibility, window_shown).to_owned()),
        ("page", page_visibility.to_owned()),
        ("shown", if window_shown { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_value() -> Value {
        read_box(&json!({"top":10,"left":20,"bottom":110,"right":220,"width":200,"height":100})).unwrap()
    }

    #[test]
    fn parsing() {
        assert_eq!(BOX_FIELDS.len(), 6);
        assert_eq!(VISIBLE_PAGE, "visible");
        assert_eq!(HIDDEN_PAGES.len(), 3);
        assert_eq!(VIEWPORT, (720, 320));
        assert!(is_valid_box(&box_value()));
        assert_eq!(box_area(&box_value()), 20_000.0);
        assert!(read_box(&json!({"top":0})).is_none());
        assert!(read_box(&json!({"top":null,"left":0,"bottom":1,"right":1,"width":1,"height":1})).is_none());
    }

    #[test]
    fn visibility() {
        let box_value = box_value();
        assert!(on_screen(&box_value, 640.0, 150.0));
        assert!(!on_screen(&box_value, 10.0, 150.0));
        assert!(should_animate(1, "visible", true));
        assert!(!should_animate(0, "visible", true));
        assert!(!should_animate(1, "hidden", true));
        assert!(!should_animate(1, "visible", false));
        assert!(is_visible_page("visible"));
        assert!(!is_visible_page("hidden"));
        assert_eq!(frame_budget(1, "visible", true), 1);
        assert_eq!(frame_budget(1, "hidden", true), 0);
        assert_eq!(gate_reason(0, "visible", true), "idle");
        assert_eq!(gate_reason(1, "visible", false), "window-hidden");
        assert_eq!(gate_reason(1, "hidden", true), "page-hidden");
        assert_eq!(gate_reason(1, "visible", true), "draw");
    }

    #[test]
    fn clipping() {
        let box_value = box_value();
        assert_eq!(visible_pixels(&box_value, 640.0, 150.0), 20_000.0);
        assert!(!is_clipped(&box_value, 640.0, 150.0));
        assert!(is_clipped(&box_value, 100.0, 150.0));
        assert!(!is_scrolled_out(&box_value, 150.0));
        let scrolled = json!({"top":-200,"left":0,"bottom":-100,"right":10,"width":10,"height":100});
        assert!(is_scrolled_out(&scrolled, 150.0));
        let clipped = clamp_box_to_viewport(&box_value, 100.0, 50.0);
        assert_eq!(clipped["right"], 100.0);
        assert_eq!(clipped["bottom"], 50.0);
        assert_eq!(clipped["width"], 80.0);
        let merged = merge_boxes(&box_value, &scrolled);
        assert_eq!(merged["left"], 0.0);
        assert_eq!(merged["right"], 220.0);
    }

    #[test]
    fn presentation() {
        let boxes = [box_value(), json!({"top":-200,"left":0,"bottom":-100,"right":10,"width":10,"height":100})];
        assert_eq!(on_screen_count(&boxes, 640.0, 150.0), 1);
        assert!(first_on_screen(&boxes, 640.0, 150.0).is_some());
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(1, 2, "visible", true).len(), 5);
    }
}
