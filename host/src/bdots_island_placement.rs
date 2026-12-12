#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/IslandPlacement.swift`: where the island
//! lives — at the notch or in one of the screen's four corners — and the geometry of a corner island
//! (its panel, its tile, the pills that come out of it, and the arc of Mochis around it).
//!
//! `bdots_island_layout` holds the sizes of the island's views; this holds the corners. Only
//! `botInsights` uses this. Rectangles are `(x, y, width, height)`; a point is `(x, y)`.

use serde_json::{Value, json};

/// The placements, the notch first.
pub const PLACEMENTS: [&str; 5] = ["notch", "topLeft", "topRight", "bottomLeft", "bottomRight"];

/// The room a corner island keeps from the screen's edges.
pub const MARGIN: f64 = 10.0;

/// The empty room the wider panel keeps on each side of the island.
pub const SIDE: f64 = 40.0;

/// A drop of Mochi this close to a corner moves the island there.
pub const SNAP: f64 = 180.0;

/// The resting tile in a corner, and its corner radius.
pub const TILE: f64 = 60.0;
pub const TILE_CORNER: f64 = 18.0;

/// A pill coming out of the tile, and the room between two.
pub const BUBBLE: f64 = 40.0;
pub const BUBBLE_GAP: f64 = 8.0;

/// The circle of Mochis is centred this far from the island's corner, and Mochi sits this much nearer.
pub const CORNER_INSET: f64 = 50.0;
pub const CORNER_PULL: f64 = 30.0;

/// Mochi is drawn a little below his canvas, so the room above and beside looks the same.
pub const LIFT: f64 = 4.0;

/// The radius the other pills' Mochis sit on.
pub const ARC_RADIUS: f64 = 150.0;

/// Whether a placement is in a corner.
pub fn is_corner(placement: &str) -> bool {
    placement != "notch" && PLACEMENTS.contains(&placement)
}

/// Whether it is one of the bottom corners.
pub fn is_bottom(placement: &str) -> bool {
    matches!(placement, "bottomLeft" | "bottomRight")
}

/// Whether it is one of the left ones.
pub fn is_left(placement: &str) -> bool {
    matches!(placement, "topLeft" | "bottomLeft")
}

/// Whether it is one of the right ones.
pub fn is_right(placement: &str) -> bool {
    matches!(placement, "topRight" | "bottomRight")
}

/// A point, as the card reads it.
fn point(x: f64, y: f64) -> Value {
    json!({ "x": (x * 100.0).round() / 100.0, "y": (y * 100.0).round() / 100.0 })
}

/// A rectangle, as the card reads it.
fn rect(x: f64, y: f64, w: f64, h: f64) -> Value {
    json!({ "x": x, "y": y, "width": w, "height": h })
}

/// The centre of the circle the other Mochis sit on, near the island's corner.
pub fn corner_arc_center(placement: &str, width: f64, height: f64) -> Value {
    let x = if is_right(placement) { width - CORNER_INSET } else { CORNER_INSET };
    let y = if is_bottom(placement) { height - CORNER_INSET } else { CORNER_INSET } - LIFT;
    point(x, y)
}

/// Mochi's centre in an open corner island: the circle's centre, pulled towards it.
pub fn corner_bot_center(placement: &str, width: f64, height: f64) -> Value {
    let center = corner_arc_center(placement, width, height);
    let (x, y) = (center["x"].as_f64().unwrap_or(0.0), center["y"].as_f64().unwrap_or(0.0));
    point(
        x + if is_right(placement) { -CORNER_PULL } else { CORNER_PULL },
        y + if is_bottom(placement) { -CORNER_PULL } else { CORNER_PULL },
    )
}

/// Where the other pills' small tiles go, one after the other inwards along the edge.
pub fn bubble_centers(placement: &str, count: usize, tile: f64) -> Vec<Value> {
    if !is_corner(placement) || count == 0 {
        return Vec::new();
    }
    let step = BUBBLE + BUBBLE_GAP;
    (0..count)
        .map(|index| {
            let distance = BUBBLE_GAP + BUBBLE / 2.0 + index as f64 * step;
            point(if is_right(placement) { -distance } else { tile + distance }, tile / 2.0)
        })
        .collect()
}

/// The tile and its small pills together: the pointer may cross from one to the other.
pub fn bubbles_rect(placement: &str, count: usize, tile: f64) -> Value {
    let width = count as f64 * (BUBBLE + BUBBLE_GAP);
    rect(if is_right(placement) { -width } else { 0.0 }, 0.0, tile + width, tile)
}

/// The other pills' Mochis around him: points on the quarter circle facing the screen's inside.
pub fn arc_points(placement: &str, count: usize, width: f64, height: f64) -> Vec<Value> {
    if count == 0 || !is_corner(placement) {
        return Vec::new();
    }
    let center = corner_arc_center(placement, width, height);
    let (cx, cy) = (center["x"].as_f64().unwrap_or(0.0), center["y"].as_f64().unwrap_or(0.0));
    // the quarter facing away from the corner, in degrees (y down)
    let (from, to) = match placement {
        "topRight" => (180.0, 90.0),
        "topLeft" => (0.0, 90.0),
        "bottomRight" => (180.0, 270.0),
        _ => (0.0, -90.0),
    };
    let pad = 4.0;
    let step = if to > from { pad } else { -pad };
    let (first, last) = (from + step, to - step);
    (0..count)
        .map(|index| {
            let share = if count == 1 { 0.5 } else { index as f64 / (count - 1) as f64 };
            let angle = (first + (last - first) * share).to_radians();
            point(cx + ARC_RADIUS * angle.cos(), cy + ARC_RADIUS * angle.sin())
        })
        .collect()
}

/// The panel's origin on the screen (`screen` and `visible` are `(x, y, width, height)`).
pub fn panel_origin(
    placement: &str,
    screen: (f64, f64, f64, f64),
    visible: (f64, f64, f64, f64),
    panel: (f64, f64),
) -> Value {
    let (sx, sy, sw, sh) = screen;
    let (vx, vy, vw, vh) = visible;
    let (pw, ph) = panel;
    let (x, y) = match placement {
        "topLeft" => (vx + MARGIN - SIDE, vy + vh - MARGIN - ph),
        "topRight" => (vx + vw - MARGIN + SIDE - pw, vy + vh - MARGIN - ph),
        "bottomLeft" => (vx + MARGIN - SIDE, vy + MARGIN),
        "bottomRight" => (vx + vw - MARGIN + SIDE - pw, vy + MARGIN),
        _ => (sx + sw / 2.0 - pw / 2.0, sy + sh - ph),
    };
    point(x, y)
}

/// The island's rectangle inside the panel: centred at the top for the notch, held by its corner else.
pub fn island_rect(placement: &str, panel: (f64, f64), size: (f64, f64)) -> Value {
    let (panel_w, panel_h) = panel;
    let (width, height) = size;
    let x = if is_left(placement) {
        SIDE
    } else if is_right(placement) {
        panel_w - SIDE - width
    } else {
        (panel_w - width) / 2.0
    };
    let y = if is_bottom(placement) { 0.0 } else { panel_h - height };
    rect(x, y, width, height)
}

/// The rectangle a drop at this placement shows: the resting tile, or a notch-sized bar at top centre.
pub fn drop_target(
    placement: &str,
    screen: (f64, f64, f64, f64),
    visible: (f64, f64, f64, f64),
    panel: (f64, f64),
) -> Value {
    if !is_corner(placement) {
        let (sx, sy, sw, sh) = screen;
        let _ = sy;
        return rect(sx + sw / 2.0 - 100.0, sh - 34.0, 200.0, 34.0);
    }
    let origin = panel_origin(placement, screen, visible, panel);
    let inner = island_rect(placement, panel, (TILE, TILE));
    rect(
        origin["x"].as_f64().unwrap_or(0.0) + inner["x"].as_f64().unwrap_or(0.0),
        origin["y"].as_f64().unwrap_or(0.0) + inner["y"].as_f64().unwrap_or(0.0),
        TILE,
        TILE,
    )
}

/// Where Mochi dropped at a point sends the island: a corner when near one, the notch when near the
/// top centre, else nothing (the drop does what it did before).
pub fn snap(x: f64, y: f64, screen: (f64, f64, f64, f64)) -> Option<String> {
    let (sx, sy, sw, sh) = screen;
    let (max_x, max_y) = (sx + sw, sy + sh);
    let near_left = x - sx < SNAP;
    let near_right = max_x - x < SNAP;
    let near_top = max_y - y < SNAP;
    let near_bottom = y - sy < SNAP;
    match (near_top, near_bottom, near_left, near_right) {
        (true, _, true, _) => return Some("topLeft".to_owned()),
        (true, _, _, true) => return Some("topRight".to_owned()),
        (_, true, true, _) => return Some("bottomLeft".to_owned()),
        (_, true, _, true) => return Some("bottomRight".to_owned()),
        _ => {}
    }
    if max_y - y < 90.0 && (x - (sx + sw / 2.0)).abs() < 220.0 {
        return Some("notch".to_owned());
    }
    None
}

/// How a placement reads.
pub fn placement_label(placement: &str) -> &'static str {
    match placement {
        "topLeft" => "Top left",
        "topRight" => "Top right",
        "bottomLeft" => "Bottom left",
        "bottomRight" => "Bottom right",
        _ => "At the notch",
    }
}

/// The line a card shows: where the island rests and how many pills come out of its tile.
pub fn placement_line(placement: &str, pills: usize) -> String {
    if !is_corner(placement) {
        return "At the notch, opening downwards".to_owned();
    }
    let edge = if is_bottom(placement) { "upwards" } else { "downwards" };
    format!("{}, {pills} pills along the edge, opening {edge}", placement_label(placement))
}

/// Summary rows for the card.
pub fn summary(placement: &str, pills: usize, size: f64) -> Vec<(&'static str, String)> {
    vec![
        ("placement", placement_label(placement).to_owned()),
        ("corner", if is_corner(placement) { "yes" } else { "no" }.to_owned()),
        ("pills", crate::bdots_desk::compact_count(pills as u64)),
        ("tile", format!("{size:.0}")),
    ]
}

/// The state the card reads, from a placement.
pub fn state(placement: &str, pills: usize, width: f64, height: f64) -> Value {
    json!({
        "placement": placement,
        "label": placement_label(placement),
        "corner": is_corner(placement),
        "arc": corner_arc_center(placement, width, height),
        "bubbles": bubble_centers(placement, pills, TILE).len(),
        "line": placement_line(placement, pills),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(PLACEMENTS.len(), 5);
        assert_eq!(MARGIN, 10.0);
        assert_eq!(SNAP, 180.0);
        assert_eq!((TILE, TILE_CORNER), (60.0, 18.0));
        assert_eq!((BUBBLE, BUBBLE_GAP), (40.0, 8.0));
        assert_eq!(ARC_RADIUS, 150.0);
    }

    #[test]
    fn the_five_places() {
        assert!(!is_corner("notch"));
        for corner in ["topLeft", "topRight", "bottomLeft", "bottomRight"] {
            assert!(is_corner(corner));
        }
        assert!(!is_corner("somewhere"));
        assert!(is_bottom("bottomLeft") && is_bottom("bottomRight"));
        assert!(!is_bottom("topLeft"));
        assert!(is_left("topLeft") && is_left("bottomLeft"));
        assert!(is_right("topRight") && is_right("bottomRight"));
        assert_eq!(placement_label("topRight"), "Top right");
        assert_eq!(placement_label("notch"), "At the notch");
    }

    #[test]
    fn the_circle_and_mochi() {
        // top left: the circle sits 50 in from the corner, 4 up
        let center = corner_arc_center("topLeft", 640.0, 260.0);
        assert_eq!(center["x"], 50.0);
        assert_eq!(center["y"], 46.0);
        // bottom right mirrors it
        let mirror = corner_arc_center("bottomRight", 640.0, 260.0);
        assert_eq!(mirror["x"], 590.0);
        assert_eq!(mirror["y"], 206.0);
        // Mochi is pulled 30 inwards from the circle's centre
        let bot = corner_bot_center("topLeft", 640.0, 260.0);
        assert_eq!(bot["x"], 80.0);
        assert_eq!(bot["y"], 76.0);
        let bot_right = corner_bot_center("bottomRight", 640.0, 260.0);
        assert_eq!(bot_right["x"], 560.0);
        assert_eq!(bot_right["y"], 176.0);
    }

    #[test]
    fn the_pills_out_of_a_tile() {
        // the notch has none
        assert!(bubble_centers("notch", 3, TILE).is_empty());
        assert!(bubble_centers("topLeft", 0, TILE).is_empty());
        // the first is a gap and half a bubble in, then each one a step further
        let centers = bubble_centers("topLeft", 3, TILE);
        assert_eq!(centers.len(), 3);
        assert_eq!(centers[0]["x"], 60.0 + 28.0);
        assert_eq!(centers[1]["x"], 60.0 + 28.0 + 48.0);
        assert_eq!(centers[0]["y"], 30.0);
        // on the right they grow leftwards
        let right = bubble_centers("topRight", 1, TILE);
        assert_eq!(right[0]["x"], -28.0);
        // the rectangle takes the tile and the room for them
        let area = bubbles_rect("topRight", 2, TILE);
        assert_eq!(area["x"], -96.0);
        assert_eq!(area["width"], 60.0 + 96.0);
        assert_eq!(bubbles_rect("topLeft", 0, TILE)["width"], 60.0);
    }

    #[test]
    fn the_arc_around_mochi() {
        assert!(arc_points("notch", 3, 640.0, 260.0).is_empty());
        assert!(arc_points("topLeft", 0, 640.0, 260.0).is_empty());
        let points = arc_points("topLeft", 3, 640.0, 260.0);
        assert_eq!(points.len(), 3);
        // the middle of a quarter from 0° to 90° is 45°: down and to the right of the centre
        let middle = &points[1];
        let expected = 150.0 * std::f64::consts::FRAC_PI_4.cos();
        assert!((middle["x"].as_f64().unwrap() - (50.0 + expected)).abs() < 0.02);
        assert!((middle["y"].as_f64().unwrap() - (46.0 + expected)).abs() < 0.02);
        // one point sits in the middle of its quarter
        let single = arc_points("topLeft", 1, 640.0, 260.0);
        assert_eq!(single.len(), 1);
        // every point is about the arc's radius from the centre
        for point in &points {
            let dx = point["x"].as_f64().unwrap() - 50.0;
            let dy = point["y"].as_f64().unwrap() - 46.0;
            assert!((dx * dx + dy * dy).sqrt() - ARC_RADIUS < 0.02);
        }
    }

    #[test]
    fn the_panel_on_the_screen() {
        let screen = (0.0, 0.0, 1512.0, 982.0);
        let visible = (0.0, 0.0, 1512.0, 950.0);
        let panel = (720.0, 320.0);
        // the notch: centred at the top of the whole screen
        let notch = panel_origin("notch", screen, visible, panel);
        assert_eq!(notch["x"], 396.0);
        assert_eq!(notch["y"], 662.0);
        // top left: the margin in, the side's empty room out
        let left = panel_origin("topLeft", screen, visible, panel);
        assert_eq!(left["x"], -30.0);
        assert_eq!(left["y"], 620.0);
        // bottom right: its own corner, margin inwards
        let right = panel_origin("bottomRight", screen, visible, panel);
        assert_eq!(right["x"], 842.0);
        assert_eq!(right["y"], 10.0);
    }

    #[test]
    fn the_island_inside_the_panel() {
        assert_eq!(island_rect("topLeft", (720.0, 320.0), (288.0, 64.0))["x"], 40.0);
        assert_eq!(island_rect("topRight", (720.0, 320.0), (288.0, 64.0))["x"], 392.0);
        assert_eq!(island_rect("notch", (720.0, 320.0), (288.0, 64.0))["x"], 216.0);
        // the bottom holds it from below
        assert_eq!(island_rect("bottomLeft", (720.0, 320.0), (288.0, 64.0))["y"], 0.0);
        assert_eq!(island_rect("topLeft", (720.0, 320.0), (288.0, 64.0))["y"], 256.0);
    }

    #[test]
    fn the_drop_target() {
        let screen = (0.0, 0.0, 1512.0, 982.0);
        let visible = (0.0, 0.0, 1512.0, 950.0);
        let panel = (720.0, 320.0);
        // the notch: a bar at the top centre
        let bar = drop_target("notch", screen, visible, panel);
        assert_eq!(bar["width"], 200.0);
        assert_eq!(bar["height"], 34.0);
        assert_eq!(bar["x"], 656.0);
        // a corner: the resting tile, at the panel's own origin
        let tile = drop_target("topLeft", screen, visible, panel);
        assert_eq!(tile["width"], TILE);
        assert_eq!(tile["height"], TILE);
        assert_eq!(tile["x"], -30.0 + 40.0);
        assert_eq!(tile["y"], 620.0 + 256.0);
    }

    #[test]
    fn snapping_a_drop() {
        let screen = (0.0, 0.0, 1512.0, 982.0);
        assert_eq!(snap(20.0, 960.0, screen).as_deref(), Some("topLeft"));
        assert_eq!(snap(1490.0, 960.0, screen).as_deref(), Some("topRight"));
        assert_eq!(snap(20.0, 20.0, screen).as_deref(), Some("bottomLeft"));
        assert_eq!(snap(1490.0, 20.0, screen).as_deref(), Some("bottomRight"));
        // the top centre takes it to the notch
        assert_eq!(snap(756.0, 970.0, screen).as_deref(), Some("notch"));
        // the middle of the screen belongs to nobody
        assert!(snap(756.0, 500.0, screen).is_none());
        // a drop near the top but far to the side is not the notch
        assert!(snap(300.0, 970.0, screen).is_none());
    }

    #[test]
    fn words_and_state() {
        assert_eq!(placement_line("notch", 0), "At the notch, opening downwards");
        assert_eq!(placement_line("topLeft", 2), "Top left, 2 pills along the edge, opening downwards");
        assert_eq!(placement_line("bottomRight", 1), "Bottom right, 1 pills along the edge, opening upwards");
        let state = state("topLeft", 2, 640.0, 260.0);
        assert_eq!(state["corner"], true);
        assert_eq!(state["bubbles"], 2);
        assert_eq!(state["arc"]["x"], 50.0);
        assert_eq!(summary("notch", 0, TILE).len(), 4);
        assert_eq!(summary("notch", 0, TILE)[1].1, "no");
    }
}
