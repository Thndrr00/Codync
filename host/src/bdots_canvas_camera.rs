#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/live-files/canvas/camera.ts` (Apache 2.0): the
//! camera over a canvas — where the world's top left is and how many points each world unit takes, so a world
//! point is on screen at `(p - (x, y)) * s`.
//!
//! The plane is endless: only the zoom is bounded, between a tenth and four. A zoom keeps the world point under
//! the fingers; a fit shows a box with room around it; and following someone fits what their view shows, while a
//! step between two cameras moves the zoom in its log so it feels even. The dotted plane doubles its spacing
//! before the dots crowd and fades as the plane zooms far out. Only `botInsights` uses this.
//!
//! `bdots_picture_zoom` zooms a photo; this moves over an endless canvas.

use serde_json::{Value, json};

/// A camera: the world point at the plane's top left, and points per world unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cam {
    pub x: f64,
    pub y: f64,
    pub s: f64,
}

/// What the plane is drawn in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub width: f64,
    pub height: f64,
}

/// A box in the world, or on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// A point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

/// What someone else's plane shows, as their presence says it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PeerView {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub zoom: f64,
}

/// The farthest out and in a canvas zooms.
pub const MIN_ZOOM: f64 = 0.1;
pub const MAX_ZOOM: f64 = 4.0;

/// Room kept around what a fit shows, in points.
pub const FIT_PAD: f64 = 40.0;

/// World units between two dots of the plane.
pub const DOT_STEP: f64 = 24.0;

/// A zoom kept in its range.
pub fn clamp_zoom(s: f64) -> f64 {
    if !s.is_finite() {
        return 1.0;
    }
    s.clamp(MIN_ZOOM, MAX_ZOOM)
}

/// The world point under a point of the screen.
pub fn to_world(p: Pt, cam: Cam) -> Pt {
    Pt { x: cam.x + p.x / cam.s, y: cam.y + p.y / cam.s }
}

/// Where a world point is on the screen.
pub fn to_screen(p: Pt, cam: Cam) -> Pt {
    Pt { x: (p.x - cam.x) * cam.s, y: (p.y - cam.y) * cam.s }
}

/// A world box on the screen.
pub fn box_on_screen(b: WBox, cam: Cam) -> WBox {
    WBox { x: (b.x - cam.x) * cam.s, y: (b.y - cam.y) * cam.s, w: b.w * cam.s, h: b.h * cam.s }
}

/// What the plane shows now, in world units.
pub fn view_box(cam: Cam, frame: Frame) -> WBox {
    WBox { x: cam.x, y: cam.y, w: frame.width / cam.s, h: frame.height / cam.s }
}

/// The zoom changed, with the world point under the fingers staying under them.
pub fn zoom_at(cam: Cam, next: f64, focal: Pt) -> Cam {
    let s = clamp_zoom(next);
    let wx = cam.x + focal.x / cam.s;
    let wy = cam.y + focal.y / cam.s;
    Cam { x: wx - focal.x / s, y: wy - focal.y / s, s }
}

/// The plane dragged by a finger: the world goes along with it.
pub fn pan_by(cam: Cam, dx: f64, dy: f64) -> Cam {
    Cam { x: cam.x - dx / cam.s, y: cam.y - dy / cam.s, s: cam.s }
}

/// The camera that shows a box whole in the middle, with room around it.
pub fn fit_cam(b: WBox, frame: Frame, padding: Option<f64>, max_zoom: f64) -> Cam {
    let pad = padding.unwrap_or(FIT_PAD);
    let room_w = (frame.width - 2.0 * pad).max(1.0);
    let room_h = (frame.height - 2.0 * pad).max(1.0);
    let s = clamp_zoom(max_zoom.min(room_w / b.w.max(1.0)).min(room_h / b.h.max(1.0)));
    Cam { x: b.x + b.w / 2.0 - frame.width / 2.0 / s, y: b.y + b.h / 2.0 - frame.height / 2.0 / s, s }
}

/// The camera centred on a world point at a zoom.
pub fn center_on(p: Pt, frame: Frame, s: f64) -> Cam {
    let z = clamp_zoom(s);
    Cam { x: p.x - frame.width / 2.0 / z, y: p.y - frame.height / 2.0 / z, s: z }
}

/// `center_on` without the zoom's bounds, for a zoom already inside them.
fn center_on_raw(p: Pt, frame: Frame, s: f64) -> Cam {
    Cam { x: p.x - frame.width / 2.0 / s, y: p.y - frame.height / 2.0 / s, s }
}

/// The world point in the middle of the plane.
pub fn view_center(cam: Cam, frame: Frame) -> Pt {
    Pt { x: cam.x + frame.width / 2.0 / cam.s, y: cam.y + frame.height / 2.0 / cam.s }
}

/// A number in hundredths, for a presence record.
fn round2(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}

/// This plane's view, for its presence.
pub fn peer_view_of(cam: Cam, frame: Frame) -> PeerView {
    let b = view_box(cam, frame);
    let zoom = (cam.s * 1000.0).round() / 1000.0;
    PeerView { x: round2(b.x), y: round2(b.y), w: round2(b.w), h: round2(b.h), zoom }
}

/// The camera that shows what someone else sees.
pub fn follow_cam(view: PeerView, frame: Frame) -> Cam {
    if view.w > 0.0 && view.h > 0.0 {
        return fit_cam(WBox { x: view.x, y: view.y, w: view.w, h: view.h }, frame, Some(0.0), MAX_ZOOM);
    }
    center_on(Pt { x: view.x, y: view.y }, frame, if view.zoom > 0.0 { view.zoom } else { 1.0 })
}

/// A step of the way between two cameras, the zoom moving in its log.
pub fn lerp_cam(a: Cam, b: Cam, t: f64, frame: Frame) -> Cam {
    let s = (a.s.ln() + (b.s.ln() - a.s.ln()) * t).exp();
    let ca = view_center(a, frame);
    let cb = view_center(b, frame);
    center_on_raw(Pt { x: ca.x + (cb.x - ca.x) * t, y: ca.y + (cb.y - ca.y) * t }, frame, s)
}

/// Whether two cameras show nearly the same.
pub fn same_cam(a: Cam, b: Cam) -> bool {
    (a.x - b.x).abs() * a.s < 0.5 && (a.y - b.y).abs() * a.s < 0.5 && (a.s - b.s).abs() < 1e-4
}

/// The dots' spacing on screen at a zoom, doubling while they would crowd.
pub fn dot_spacing(s: f64) -> f64 {
    if !(s > 0.0) {
        return 12.0;
    }
    let mut step = DOT_STEP * s;
    while step < 12.0 {
        step *= 2.0;
    }
    step
}

/// Where the first dot is on the screen, on each axis.
pub fn dot_offset(cam: Cam, spacing: f64) -> Pt {
    if !(spacing > 0.0) {
        return Pt { x: 0.0, y: 0.0 };
    }
    let modulo = |a: f64| a - spacing * (a / spacing).floor();
    Pt { x: modulo(-cam.x * cam.s), y: modulo(-cam.y * cam.s) }
}

/// How strong the dots are: whole at 40% and closer, fading to a quarter as the plane zooms far out.
pub fn dot_alpha(s: f64) -> f64 {
    if s >= 0.4 { 1.0 } else { (s / 0.4).max(0.25) }
}

/// Summary rows for the card.
pub fn summary(cam: Cam, frame: Frame) -> Vec<(&'static str, String)> {
    let view = view_box(cam, frame);
    vec![
        ("zoom", format!("{:.2}×", cam.s)),
        ("view", format!("{:.0}×{:.0}", view.w, view.h)),
        ("dots", format!("{:.0}px", dot_spacing(cam.s))),
        ("alpha", format!("{:.2}", dot_alpha(cam.s))),
    ]
}

/// The state the card reads.
pub fn view(cam: Cam, frame: Frame) -> Value {
    let center = view_center(cam, frame);
    json!({
        "x": cam.x,
        "y": cam.y,
        "zoom": cam.s,
        "view": { "w": frame.width / cam.s, "h": frame.height / cam.s },
        "center": { "x": center.x, "y": center.y },
        "dots": dot_spacing(cam.s),
        "line": format!("{:.2}× · {:.0},{:.0}", cam.s, center.x, center.y),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cam() -> Cam {
        Cam { x: 100.0, y: 50.0, s: 2.0 }
    }

    fn frame() -> Frame {
        Frame { width: 390.0, height: 844.0 }
    }

    fn point(x: f64, y: f64) -> Pt {
        Pt { x, y }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn constants() {
        assert_eq!((MIN_ZOOM, MAX_ZOOM), (0.1, 4.0));
        assert_eq!(FIT_PAD, 40.0);
        assert_eq!(DOT_STEP, 24.0);
    }

    #[test]
    fn the_zoom_stays_in_range() {
        assert_eq!(clamp_zoom(2.0), 2.0);
        assert_eq!(clamp_zoom(0.01), MIN_ZOOM);
        assert_eq!(clamp_zoom(99.0), MAX_ZOOM);
        assert_eq!(clamp_zoom(f64::NAN), 1.0);
    }

    #[test]
    fn the_two_conversions() {
        // a world point and where it sits
        assert_eq!(to_screen(point(110.0, 60.0), cam()), point(20.0, 20.0));
        // and back
        assert_eq!(to_world(point(20.0, 20.0), cam()), point(110.0, 60.0));
        // the plane's top left is the world's own corner
        assert_eq!(to_screen(point(100.0, 50.0), cam()), point(0.0, 0.0));
        // a box grows by the zoom
        let b = box_on_screen(WBox { x: 100.0, y: 50.0, w: 10.0, h: 5.0 }, cam());
        assert_eq!((b.x, b.y, b.w, b.h), (0.0, 0.0, 20.0, 10.0));
    }

    #[test]
    fn what_the_plane_shows() {
        let view = view_box(cam(), frame());
        assert_eq!(view.x, 100.0);
        assert_eq!(view.w, 390.0 / 2.0);
        assert_eq!(view.h, 844.0 / 2.0);
        // its middle
        let center = view_center(cam(), frame());
        assert!(close(center.x, 100.0 + 97.5));
        assert!(close(center.y, 50.0 + 211.0));
    }

    #[test]
    fn a_zoom_keeps_the_focal_point() {
        let focal = point(195.0, 422.0);
        let before = to_world(focal, cam());
        let zoomed = zoom_at(cam(), 3.0, focal);
        assert_eq!(zoomed.s, 3.0);
        // the same world point is still under the finger
        let after = to_world(focal, zoomed);
        assert!(close(before.x, after.x));
        assert!(close(before.y, after.y));
        // a zoom past the most is kept in range
        assert_eq!(zoom_at(cam(), 99.0, focal).s, MAX_ZOOM);
    }

    #[test]
    fn a_drag_moves_the_world_with_the_finger() {
        let dragged = pan_by(cam(), 20.0, 10.0);
        assert_eq!((dragged.x, dragged.y), (90.0, 45.0));
        // dragging right shows what was left
        assert!(dragged.x < cam().x);
    }

    #[test]
    fn a_fit_and_a_centre() {
        let b = WBox { x: 0.0, y: 0.0, w: 195.0, h: 422.0 };
        let fitted = fit_cam(b, frame(), None, 1.0);
        // 390 - 80 of room for a 195 wide box: twice, but never past 1
        assert_eq!(fitted.s, 1.0);
        // its centre is the plane's middle
        let center = view_center(fitted, frame());
        assert!(close(center.x, 97.5));
        assert!(close(center.y, 211.0));
        // without room, a box the size of the screen fits at 1
        let full = fit_cam(WBox { x: 0.0, y: 0.0, w: 390.0, h: 844.0 }, frame(), Some(0.0), MAX_ZOOM);
        assert_eq!(full.s, 1.0);
        // a centred camera shows that point in the middle
        let centred = center_on(point(10.0, 20.0), frame(), 2.0);
        let middle = view_center(centred, frame());
        assert!(close(middle.x, 10.0));
        assert!(close(middle.y, 20.0));
    }

    #[test]
    fn what_presence_says() {
        let view = peer_view_of(cam(), frame());
        assert_eq!(view.w, 195.0);
        assert_eq!(view.zoom, 2.0);
        // following it shows the same middle
        let followed = follow_cam(view, frame());
        let middle = view_center(followed, frame());
        assert!(close(middle.x, view.x + view.w / 2.0));
        assert!(close(middle.y, view.y + view.h / 2.0));
        // a view with no size falls back to its corner and zoom
        let odd = PeerView { x: 5.0, y: 6.0, w: 0.0, h: 0.0, zoom: 2.0 };
        let followed = follow_cam(odd, frame());
        assert_eq!(followed.s, 2.0);
        // a zoom of nothing reads as one
        let odd = PeerView { x: 5.0, y: 6.0, w: 0.0, h: 0.0, zoom: 0.0 };
        assert_eq!(follow_cam(odd, frame()).s, 1.0);
    }

    #[test]
    fn a_step_between_two_cameras() {
        let a = center_on(point(0.0, 0.0), frame(), 1.0);
        let b = center_on(point(100.0, 100.0), frame(), 4.0);
        // halfway: the zoom in its log, the middle halfway
        let middle = lerp_cam(a, b, 0.5, frame());
        assert!(close(middle.s, 2.0));
        let m = view_center(middle, frame());
        assert!(close(m.x, 50.0));
        assert!(close(m.y, 50.0));
        // the ends are the ends
        assert!(close(lerp_cam(a, b, 0.0, frame()).s, 1.0));
        assert!(close(lerp_cam(a, b, 1.0, frame()).s, 4.0));
    }

    #[test]
    fn nearly_the_same() {
        assert!(same_cam(cam(), cam()));
        // a hair apart, within half a point on screen
        assert!(same_cam(cam(), Cam { x: 100.1, ..cam() }));
        assert!(!same_cam(cam(), Cam { x: 110.0, ..cam() }));
        assert!(!same_cam(cam(), Cam { s: 2.1, ..cam() }));
    }

    #[test]
    fn the_dotted_plane() {
        // at 1× the dots are 24 apart, and they double while they crowd
        assert_eq!(dot_spacing(1.0), 24.0);
        assert_eq!(dot_spacing(0.25), 12.0);
        // 2.4 doubles three times to 19.2
        assert!(close(dot_spacing(0.1), 19.2));
        // a zoom of nothing does not loop
        assert_eq!(dot_spacing(0.0), 12.0);
        assert_eq!(dot_spacing(f64::NAN), 12.0);
        // the first dot starts in the first cell
        let offset = dot_offset(cam(), 24.0);
        assert!(offset.x >= 0.0 && offset.x < 24.0);
        assert!(offset.y >= 0.0 && offset.y < 24.0);
        assert_eq!(dot_offset(cam(), 0.0), point(0.0, 0.0));
        // and they fade as the plane zooms far out
        assert_eq!(dot_alpha(1.0), 1.0);
        assert_eq!(dot_alpha(0.4), 1.0);
        assert!(close(dot_alpha(0.2), 0.5));
        assert_eq!(dot_alpha(0.01), 0.25);
    }

    #[test]
    fn the_state() {
        let state = view(cam(), frame());
        assert_eq!(state["zoom"], 2.0);
        assert_eq!(state["view"]["w"], 195.0);
        assert_eq!(state["dots"], 48.0);
        assert!(state["line"].as_str().unwrap().starts_with("2.00× · "));
        assert_eq!(summary(cam(), frame()).len(), 4);
        assert_eq!(summary(cam(), frame())[0].1, "2.00×");
    }
}
