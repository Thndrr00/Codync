#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/computer/screen-view.ts` (Apache 2.0): the camera
//! over the agent's screen and the cursor on it — in the desktop's own pixels, with `s` the scale from those to points
//! on the phone.
//!
//! A whole desktop fits the box; in control the view starts closer so its targets have room. The camera's corner is
//! kept on the desktop, centered on any side the box is larger than it. Slow trackpad moves aim and fast ones travel,
//! and closer in the same swipe covers less. A hold presses the left button, and so does a touch soon after a tap once
//! it moves; the button is let go when the finger lifts. Only `botInsights` uses this.
//!
//! `bdots_screen_control` owns the remote-control policy; `bdots_canvas_camera` moves over an endless plane.

use serde_json::{Value, json};

/// The desktop's size until the page says.
pub const DEFAULT_DESKTOP: Size = Size { width: 1280.0, height: 900.0 };

/// The closest the view comes.
pub const MAX_SCALE: f64 = 2.4;

/// In control, the view never starts smaller than this much over the whole screen.
pub const CONTROL_ZOOM: f64 = 1.25;

/// Upright the box is narrow: control starts this close.
pub const CONTROL_ZOOM_UPRIGHT: f64 = 2.2;

/// How near an edge the cursor goes before the view follows it, as a share of the view's short side.
pub const FOLLOW_MARGIN: f64 = 0.2;

/// Trackpad points a two-finger swipe takes per notch of the wheel.
pub const WHEEL_STEP: f64 = 18.0;

/// Desktop points per trackpad point while aiming.
pub const AIM_GAIN: f64 = 0.8;

/// Desktop points per trackpad point at full speed.
pub const TRAVEL_GAIN: f64 = 2.8;

/// Finger speed up to which a move still aims.
pub const AIM_SPEED: f64 = 0.1;

/// Finger speed from which a move travels flat out.
pub const TRAVEL_SPEED: f64 = 1.2;

/// How soon after a tap a touch that moves presses and drags.
pub const TAP_DRAG_MS: i64 = 300;

/// A size, in points or desktop pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

/// A point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// The finger's drag state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drag {
    /// When the last tap that clicked was; none is none, or one that only let go of a press.
    pub tap_at: Option<i64>,
    /// This touch: `plain`, `armed` (it came soon after a tap) or `down` (the button is held).
    pub touch: &'static str,
    /// This touch pressed the button: its tap is no click.
    pub pressed: bool,
}

impl Default for Drag {
    fn default() -> Self {
        Drag { tap_at: None, touch: "plain", pressed: false }
    }
}

/// A rolled view: the camera, and what it couldn't take, in points, positive going down the page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragView {
    pub camera: Point,
    pub left: f64,
}

/// The view after the box changed size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeepView {
    pub s: f64,
    pub camera: Point,
}

/// A value kept between two others.
fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

/// The whole desktop in the box.
pub fn fit_scale(box_size: Size, desk: Size) -> f64 {
    (box_size.width / desk.width).min(box_size.height / desk.height)
}

/// The scale control starts at: the box filled, no bands around the picture.
pub fn control_scale(box_size: Size, desk: Size) -> f64 {
    let fit = fit_scale(box_size, desk);
    let zoom =
        if box_size.width / box_size.height < desk.width / desk.height { CONTROL_ZOOM_UPRIGHT } else { CONTROL_ZOOM };
    clamp((box_size.width / desk.width).max(box_size.height / desk.height).max(fit * zoom), fit, MAX_SCALE)
}

/// The camera's corner kept on the desktop, centered on any side the box is larger than it.
pub fn bound_camera(x: f64, y: f64, s: f64, box_size: Size, desk: Size) -> Point {
    let width = box_size.width / s;
    let height = box_size.height / s;
    Point {
        x: if width >= desk.width { (desk.width - width) / 2.0 } else { clamp(x, 0.0, desk.width - width) },
        y: if height >= desk.height { (desk.height - height) / 2.0 } else { clamp(y, 0.0, desk.height - height) },
    }
}

/// The camera centered on a desktop position, as far as the desktop goes.
pub fn look_at(p: Point, s: f64, box_size: Size, desk: Size) -> Point {
    bound_camera(p.x - box_size.width / s / 2.0, p.y - box_size.height / s / 2.0, s, box_size, desk)
}

/// The scale changed to `next` with the desktop point under `focal` staying under it.
pub fn zoom_screen(camera: Point, s: f64, next: f64, focal: Point, box_size: Size, desk: Size) -> Point {
    let x = focal.x / s + camera.x;
    let y = focal.y / s + camera.y;
    bound_camera(x - focal.x / next, y - focal.y / next, next, box_size, desk)
}

/// The desktop position under a point in the box.
pub fn to_desktop(p: Point, camera: Point, s: f64, desk: Size) -> Point {
    Point { x: clamp(p.x / s + camera.x, 0.0, desk.width), y: clamp(p.y / s + camera.y, 0.0, desk.height) }
}

/// Desktop pixels per trackpad point: slow moves aim, fast ones travel, and closer covers less.
pub fn cursor_gain(speed: f64, s: f64) -> f64 {
    let fast = clamp((speed - AIM_SPEED) / (TRAVEL_SPEED - AIM_SPEED), 0.0, 1.0);
    (AIM_GAIN + (TRAVEL_GAIN - AIM_GAIN) * fast) / s
}

/// A finger rolling the view sideways: the camera goes as far as it can, the rest is left to the page.
pub fn drag_view(camera: Point, s: f64, change: Point, box_size: Size, desk: Size) -> DragView {
    let to = bound_camera(camera.x - change.x / s, camera.y - change.y / s, s, box_size, desk);
    DragView { camera: to, left: -change.y - (to.y - camera.y) * s }
}

/// Whether the cursor stands on the desktop's edge.
pub fn at_desktop_edge(cursor: Point, desk: Size) -> bool {
    cursor.x <= 0.0 || cursor.y <= 0.0 || cursor.x >= desk.width || cursor.y >= desk.height
}

/// The camera moved just enough to keep the cursor inside the view's margin.
pub fn follow_cursor(camera: Point, s: f64, cursor: Point, box_size: Size, desk: Size) -> Point {
    let margin = box_size.width.min(box_size.height) * FOLLOW_MARGIN;
    let px = (cursor.x - camera.x) * s;
    let py = (cursor.y - camera.y) * s;
    let mut x = camera.x;
    let mut y = camera.y;
    if px < margin {
        x -= (margin - px) / s;
    } else if px > box_size.width - margin {
        x += (px - box_size.width + margin) / s;
    }
    if py < margin {
        y -= (margin - py) / s;
    } else if py > box_size.height - margin {
        y += (py - box_size.height + margin) / s;
    }
    bound_camera(x, y, s, box_size, desk)
}

/// The box changed size under the same view: the zoom stays, as far as the new box allows, and the cursor stays in sight.
pub fn keep_view(camera: Point, s: f64, cursor: Point, box_size: Size, desk: Size) -> KeepView {
    let next = clamp(s, fit_scale(box_size, desk), MAX_SCALE);
    KeepView { s: next, camera: follow_cursor(camera, next, cursor, box_size, desk) }
}

/// The next state of the finger's drag, and what it sends.
pub fn drag_step(drag: &Drag, event: &str, at: i64) -> (Drag, Option<&'static str>) {
    match event {
        "touch" => {
            let soon = drag.tap_at.is_some_and(|tap| at - tap <= TAP_DRAG_MS);
            (
                Drag { tap_at: drag.tap_at, touch: if soon { "armed" } else { "plain" }, pressed: false },
                if drag.touch == "down" { Some("release") } else { None },
            )
        }
        "move" => {
            if drag.touch != "armed" {
                return (drag.clone(), None);
            }
            (Drag { touch: "down", pressed: true, ..drag.clone() }, Some("press"))
        }
        "hold" => {
            if drag.touch == "down" {
                return (drag.clone(), None);
            }
            (Drag { touch: "down", pressed: true, ..drag.clone() }, Some("press"))
        }
        "tap" => {
            if drag.pressed {
                (Drag { tap_at: None, ..drag.clone() }, None)
            } else {
                (Drag { tap_at: Some(at), ..drag.clone() }, Some("click"))
            }
        }
        "lift" => (Drag { touch: "plain", ..drag.clone() }, if drag.touch == "down" { Some("release") } else { None }),
        _ => (drag.clone(), None),
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let desk = DEFAULT_DESKTOP;
    let box_size = Size { width: 390.0, height: 844.0 };
    let camera = Point { x: 100.0, y: 80.0 };
    let focal = Point { x: 195.0, y: 422.0 };
    let drag = Drag { tap_at: Some(1_000), touch: "armed", pressed: false };
    let (pressed, act) = drag_step(&drag, "move", 1_100);
    let (tapped, tap_act) = drag_step(&Drag::default(), "tap", 1_000);
    let (released, release_act) = drag_step(&pressed, "lift", 1_200);
    let dragged = drag_view(
        Point { x: 0.0, y: 0.0 },
        1.0,
        Point { x: 10.0, y: -20.0 },
        Size { width: 640.0, height: 450.0 },
        desk,
    );
    let kept = keep_view(camera, 0.5, Point { x: 200.0, y: 200.0 }, box_size, desk);
    let small = Size { width: 640.0, height: 450.0 };
    let near = bound_camera(-50.0, -50.0, 1.0, small, desk);
    let far = bound_camera(9_999.0, 9_999.0, 1.0, small, desk);
    let looked = look_at(Point { x: 640.0, y: 450.0 }, 0.5, small, desk);
    let zoomed = zoom_screen(camera, 0.5, 1.0, focal, box_size, desk);
    let under = to_desktop(Point { x: 100.0, y: 100.0 }, Point { x: 0.0, y: 0.0 }, 0.5, desk);
    let followed = follow_cursor(Point { x: 0.0, y: 0.0 }, 1.0, Point { x: 1_200.0, y: 800.0 }, small, desk);
    json!({
        "headline": format!("{:.2} fit · {:.2} max", fit_scale(box_size, desk), MAX_SCALE),
        "tone": "accent",
        "icon": "display",
        "desk": { "w": desk.width, "h": desk.height },
        "fit": fit_scale(box_size, desk),
        "control": control_scale(box_size, desk),
        "bound": {
            "left": { "x": near.x, "y": near.y },
            "far": { "x": far.x, "y": far.y },
        },
        "look": { "x": looked.x, "y": looked.y },
        "zoom": { "x": zoomed.x, "y": zoomed.y },
        "desktop": { "x": under.x, "y": under.y },
        "gain": { "aim": cursor_gain(0.05, 0.5), "travel": cursor_gain(2.0, 0.5) },
        "drag": { "camera": { "x": dragged.camera.x, "y": dragged.camera.y }, "left": dragged.left },
        "edge": { "at": at_desktop_edge(Point { x: 0.0, y: 50.0 }, desk), "inside": at_desktop_edge(Point { x: 50.0, y: 50.0 }, desk) },
        "follow": { "x": followed.x, "y": followed.y },
        "kept": { "s": kept.s, "camera": { "x": kept.camera.x, "y": kept.camera.y } },
        "press": { "touch": pressed.touch, "pressed": pressed.pressed, "act": act },
        "tap": { "tapAt": tapped.tap_at, "act": tap_act },
        "release": { "touch": released.touch, "act": release_act },
        "wheel": WHEEL_STEP,
        "tapMs": TAP_DRAG_MS,
        "line": format!("{:.2} fit · {:?}", fit_scale(box_size, desk), act),
        "summary": [
            { "key": "fit", "value": format!("{:.2}", fit_scale(box_size, desk)) },
            { "key": "control", "value": format!("{:.2}", control_scale(box_size, desk)) },
            { "key": "tap", "value": TAP_DRAG_MS.to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn desk() -> Size {
        DEFAULT_DESKTOP
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn constants() {
        assert_eq!((DEFAULT_DESKTOP.width, DEFAULT_DESKTOP.height), (1280.0, 900.0));
        assert_eq!(MAX_SCALE, 2.4);
        assert_eq!((WHEEL_STEP, TAP_DRAG_MS as f64), (18.0, 300.0));
        assert_eq!((CONTROL_ZOOM, CONTROL_ZOOM_UPRIGHT, FOLLOW_MARGIN), (1.25, 2.2, 0.2));
    }

    #[test]
    fn the_scales() {
        let box_size = Size { width: 390.0, height: 844.0 };
        assert!(close(fit_scale(box_size, desk()), 390.0 / 1280.0));
        // upright: control fills the box's height
        assert!(close(control_scale(box_size, desk()), 844.0 / 900.0));
        // a wide box: the box's width rules
        let wide = Size { width: 1200.0, height: 500.0 };
        assert!(close(control_scale(wide, desk()), 1200.0 / 1280.0));
        // a box that fits the desktop whole: its fit
        let exact = Size { width: 640.0, height: 450.0 };
        assert!(close(fit_scale(exact, desk()), 0.5));
        assert!(close(control_scale(exact, desk()), 0.5));
    }

    #[test]
    fn the_camera_stays_on_the_desktop() {
        let box_size = Size { width: 640.0, height: 450.0 };
        // its whole view is the whole desktop: its corner
        assert_eq!(bound_camera(0.0, 0.0, 1.0, box_size, desk()), Point { x: 0.0, y: 0.0 });
        // a smaller view: kept inside
        let small = Size { width: 320.0, height: 225.0 };
        assert_eq!(bound_camera(-50.0, -50.0, 1.0, small, desk()), Point { x: 0.0, y: 0.0 });
        assert_eq!(bound_camera(9_999.0, 9_999.0, 1.0, small, desk()), Point { x: 960.0, y: 675.0 });
        // a view larger than the desktop: centered on that side
        let large = Size { width: 2560.0, height: 900.0 };
        assert_eq!(bound_camera(0.0, 0.0, 1.0, large, desk()), Point { x: -640.0, y: 0.0 });
        // centered on a place
        assert_eq!(look_at(Point { x: 640.0, y: 450.0 }, 0.5, box_size, desk()), Point { x: 0.0, y: 0.0 });
    }

    #[test]
    fn a_zoom_keeps_the_focal_point() {
        let box_size = Size { width: 640.0, height: 450.0 };
        let camera = Point { x: 0.0, y: 0.0 };
        let focal = Point { x: 320.0, y: 225.0 };
        let zoomed = zoom_screen(camera, 0.5, 1.0, focal, box_size, desk());
        assert_eq!(zoomed, Point { x: 320.0, y: 225.0 });
        // the same desktop point stays under the focal point
        let before = to_desktop(focal, camera, 0.5, desk());
        let after = to_desktop(focal, zoomed, 1.0, desk());
        assert_eq!(before, after);
        // a point past the desktop's edge is kept on it
        assert_eq!(to_desktop(Point { x: 9_999.0, y: 9_999.0 }, camera, 1.0, desk()), Point { x: 1280.0, y: 900.0 });
    }

    #[test]
    fn the_cursor_gain() {
        // slow: aiming; fast: traveling; closer covers less
        assert!(close(cursor_gain(0.05, 0.5), AIM_GAIN / 0.5));
        assert!(close(cursor_gain(2.0, 0.5), TRAVEL_GAIN / 0.5));
        assert!(close(cursor_gain(0.5, 1.0), (AIM_GAIN + (TRAVEL_GAIN - AIM_GAIN) * ((0.5 - 0.1) / 1.1))));
        // the edges
        assert!(close(cursor_gain(0.0, 1.0), AIM_GAIN));
        assert!(close(cursor_gain(9.0, 1.0), TRAVEL_GAIN));
    }

    #[test]
    fn rolling_the_view_and_following() {
        let box_size = Size { width: 640.0, height: 450.0 };
        // rolled up: the camera can't go past the top, the rest goes to the page
        let dragged = drag_view(Point { x: 0.0, y: 0.0 }, 1.0, Point { x: 10.0, y: -20.0 }, box_size, desk());
        assert_eq!(dragged.camera, Point { x: 0.0, y: 0.0 });
        assert_eq!(dragged.left, 20.0);
        // rolled down: the camera follows
        let dragged = drag_view(Point { x: 0.0, y: 100.0 }, 1.0, Point { x: 0.0, y: 100.0 }, box_size, desk());
        assert_eq!(dragged.camera, Point { x: 0.0, y: 0.0 });
        assert_eq!(dragged.left, 0.0);
        // the desktop's edges
        assert!(at_desktop_edge(Point { x: 0.0, y: 50.0 }, desk()));
        assert!(at_desktop_edge(Point { x: 1280.0, y: 50.0 }, desk()));
        assert!(!at_desktop_edge(Point { x: 50.0, y: 50.0 }, desk()));
        // far from the margin: the view moves to keep the cursor in sight
        let followed = follow_cursor(Point { x: 0.0, y: 0.0 }, 1.0, Point { x: 1_200.0, y: 800.0 }, box_size, desk());
        assert_eq!(followed, Point { x: 640.0, y: 450.0 });
        // already in sight: it stays
        let still = follow_cursor(Point { x: 0.0, y: 0.0 }, 1.0, Point { x: 300.0, y: 200.0 }, box_size, desk());
        assert_eq!(still, Point { x: 0.0, y: 0.0 });
        // the box changed: the zoom stays, as far as it can
        let kept = keep_view(Point { x: 0.0, y: 0.0 }, 0.5, Point { x: 300.0, y: 200.0 }, box_size, desk());
        assert_eq!(kept.s, 0.5);
        assert_eq!(kept.camera, Point { x: 0.0, y: 0.0 });
    }

    #[test]
    fn pressing_and_dragging() {
        let rest = Drag::default();
        // a touch
        let (touched, act) = drag_step(&rest, "touch", 1_000);
        assert_eq!((touched.touch, touched.tap_at, act), ("plain", None, None));
        // a tap clicks
        let (tapped, act) = drag_step(&rest, "tap", 1_000);
        assert_eq!((tapped.tap_at, act), (Some(1_000), Some("click")));
        // soon after it, a touch is armed; moving presses
        let (armed, act) = drag_step(&tapped, "touch", 1_100);
        assert_eq!((armed.touch, act), ("armed", None));
        let (down, act) = drag_step(&armed, "move", 1_120);
        assert_eq!((down.touch, down.pressed, act), ("down", true, Some("press")));
        // a tap while pressed is no click
        let (tapped, act) = drag_step(&down, "tap", 1_200);
        assert_eq!((tapped.tap_at, act), (None, None));
        // the lift lets go
        let (lifted, act) = drag_step(&down, "lift", 1_300);
        assert_eq!((lifted.touch, act), ("plain", Some("release")));
        // a hold presses too, and a lift from plain sends nothing
        let (held, act) = drag_step(&rest, "hold", 1_400);
        assert_eq!((held.touch, act), ("down", Some("press")));
        let (_, act) = drag_step(&rest, "lift", 1_500);
        assert_eq!(act, None);
        // a stale tap (past the window) is plain
        let (late, _) = drag_step(&tapped, "touch", 5_000);
        assert_eq!(late.touch, "plain");
        // a touch while the button is down lets go first
        let (_, act) = drag_step(&down, "touch", 6_000);
        assert_eq!(act, Some("release"));
        // a move that isn't armed doesn't press
        let (same, act) = drag_step(&rest, "move", 7_000);
        assert_eq!((same.touch, act), ("plain", None));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["desk"]["w"], 1280.0);
        assert_eq!(state["press"]["act"], "press");
        assert_eq!(state["tap"]["act"], "click");
        assert_eq!(state["release"]["act"], "release");
        assert_eq!(state["drag"]["left"], 20.0);
        assert_eq!(state["edge"]["at"], true);
        assert_eq!(state["edge"]["inside"], false);
        assert_eq!(state["follow"], json!({ "x": 640.0, "y": 450.0 }));
        assert_eq!(state["summary"][0]["key"], "fit");
    }
}
