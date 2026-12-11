#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/files/zoom.ts` (Apache 2.0): the picture
//! viewer's numbers — how a picture fits, how far a double tap zooms, where a tap falls on it, and how it
//! stretches, pans and closes under a finger.
//!
//! A picture is shown whole at 1× and may zoom to twice its own pixels, never past ten. A double tap fills the
//! screen, at least twice. Past an edge a drag gives less and less (a scroll view's rubber band), and a pinch
//! past its most gives a quarter more, resisting. A pull closes the viewer only when it would come to rest far
//! enough, so a flick closes from a short pull and a slow release does not, and a pull flung back stays. Only
//! `botInsights` uses this.
//!
//! `bdots_chat_pull` pulls a conversation sideways; this is the picture under a zoom and a pull.

use serde_json::{Value, json};

/// A size in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

/// A point, or a distance, in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Where a picture sits while it is scaled around its own centre.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Placed {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

/// The zoom steps: a double tap's, the pixels' own, and the cap.
pub const ZOOM: (f64, f64, f64) = (2.0, 2.0, 10.0);

/// A pull closes at this distance, or this share of a tall screen.
pub const DISMISS: (f64, f64) = (100.0, 0.15);

/// How long a let-go pull carries on, in seconds of its speed.
pub const PULL_PROJECTION: f64 = 0.1;

/// Pulled half a screen away, the picture is this small.
pub const DISMISS_MIN_SCALE: f64 = 0.75;

/// How closely the picture follows the finger sideways at the start of a pull.
pub const FOLLOW: f64 = 0.8;

/// How a zoomed picture resists past its edges.
pub const EDGE_RESISTANCE: f64 = 0.55;

/// How much more a pinch gives past 1× or its most.
pub const ZOOM_GIVE: f64 = 0.25;

/// A value kept between two others.
fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.min(max).max(min)
}

/// How far a picture may zoom in, from its own width in pixels.
pub fn max_zoom(pixel_width: Option<f64>, screen_width: f64) -> f64 {
    let Some(pixel_width) = pixel_width.filter(|width| *width > 0.0) else {
        return ZOOM.0;
    };
    if screen_width <= 0.0 {
        return ZOOM.0;
    }
    clamp(pixel_width / screen_width * ZOOM.1, ZOOM.0, ZOOM.2)
}

/// The picture whole on the screen at 1×, its own shape kept.
pub fn fitted(aspect: Option<f64>, screen: Size) -> Size {
    let Some(aspect) = aspect.filter(|aspect| aspect.is_finite() && *aspect > 0.0) else {
        return screen;
    };
    if aspect > screen.width / screen.height {
        Size { width: screen.width, height: screen.width / aspect }
    } else {
        Size { width: screen.height * aspect, height: screen.height }
    }
}

/// The zoom a double tap goes to: enough to fill the screen, at least twice, at most the most.
pub fn double_tap_zoom(picture: Size, screen: Size, max: f64) -> f64 {
    if picture.width <= 0.0 || picture.height <= 0.0 {
        return ZOOM.0;
    }
    let fill = (screen.width / picture.width).max(screen.height / picture.height);
    max.min(fill.max(ZOOM.0))
}

/// Where a double tap zooms in, for a zoom that scrolls: the part to show, in the picture's points at 1×.
pub fn zoom_in_rect(picture: Size, screen: Size, at: Point, max: f64) -> (f64, f64, f64, f64) {
    let zoom = double_tap_zoom(picture, screen, max);
    let width = screen.width / zoom;
    let height = screen.height / zoom;
    let spot_x = at.x - (screen.width - picture.width) / 2.0;
    let spot_y = at.y - (screen.height - picture.height) / 2.0;
    let x = if picture.width <= width {
        (picture.width - width) / 2.0
    } else {
        clamp(spot_x - at.x / zoom, 0.0, picture.width - width)
    };
    let y = if picture.height <= height {
        (picture.height - height) / 2.0
    } else {
        clamp(spot_y - at.y / zoom, 0.0, picture.height - height)
    };
    (x, y, width, height)
}

/// How far a picture zoomed to a scale may move each way and still cover the screen.
pub fn pan_room(picture: Size, scale: f64, screen: Size) -> Point {
    Point {
        x: ((picture.width * scale - screen.width) / 2.0).max(0.0),
        y: ((picture.height * scale - screen.height) / 2.0).max(0.0),
    }
}

/// Where a double tap leaves a picture scaled around its centre, the tapped spot under the finger.
pub fn zoom_in_at(picture: Size, screen: Size, focal: Point, max: f64) -> Placed {
    let scale = double_tap_zoom(picture, screen, max);
    let room = pan_room(picture, scale, screen);
    Placed {
        x: clamp(focal.x * (1.0 - scale), -room.x, room.x),
        y: clamp(focal.y * (1.0 - scale), -room.y, room.y),
        scale,
    }
}

/// Where a tap falls on a picture shown by a scrolling zoom: (x, y, width, height).
pub fn tap_on_zoomed(at: Point, picture: Size, screen: Size, zoom: f64, offset: Point) -> (f64, f64, f64, f64) {
    let width = picture.width * zoom;
    let height = picture.height * zoom;
    let left = if width < screen.width { (screen.width - width) / 2.0 } else { -offset.x };
    let top = if height < screen.height { (screen.height - height) / 2.0 } else { -offset.y };
    ((at.x - left) / width, (at.y - top) / height, width, height)
}

/// Where a tap falls on a picture scaled around its centre.
pub fn tap_on_placed(at: Point, picture: Size, screen: Size, placed: Placed) -> (f64, f64, f64, f64) {
    let width = picture.width * placed.scale;
    let height = picture.height * placed.scale;
    (
        0.5 + (at.x - screen.width / 2.0 - placed.x) / width,
        0.5 + (at.y - screen.height / 2.0 - placed.y) / height,
        width,
        height,
    )
}

/// A drag past an edge: it starts at a share of the finger and tapers off, never reaching the limit.
pub fn rubber_band(distance: f64, limit: f64, follow: f64) -> f64 {
    if limit <= 0.0 {
        return 0.0;
    }
    let damped = (1.0 - 1.0 / ((distance.abs() * follow) / limit + 1.0)) * limit;
    distance.signum() * damped
}

/// The finger's travel for a damped distance: the rubber band undone.
pub fn un_rubber_band(damped: f64, limit: f64, follow: f64) -> f64 {
    if limit <= 0.0 || follow <= 0.0 {
        return 0.0;
    }
    let part = (damped.abs() / limit).min(0.999);
    damped.signum() * part * limit / (follow * (1.0 - part))
}

/// Where a position past an edge shows: inside as it is, past it resisted, never past the limit.
pub fn rubber_clamp(value: f64, min: f64, max: f64, limit: f64) -> f64 {
    if max <= min {
        return min;
    }
    if value > max {
        return max + rubber_band(value - max, limit, EDGE_RESISTANCE);
    }
    if value < min {
        return min + rubber_band(value - min, limit, EDGE_RESISTANCE);
    }
    value
}

/// A drag's next position, from one that may already be past an edge, coming out at the rate it went in.
pub fn drag_within(position: f64, change: f64, min: f64, max: f64, limit: f64) -> f64 {
    if max <= min {
        return min;
    }
    let free = if position > max {
        max + un_rubber_band(position - max, limit, EDGE_RESISTANCE)
    } else if position < min {
        min + un_rubber_band(position - min, limit, EDGE_RESISTANCE)
    } else {
        position
    };
    rubber_clamp(free + change, min, max, limit)
}

/// A pinch's zoom past its most or below 1×: a quarter more at most, resisting all the way.
pub fn resisted_zoom(scale: f64, min: f64, max: f64) -> f64 {
    if scale > max {
        return max + rubber_band(scale - max, max * ZOOM_GIVE, EDGE_RESISTANCE);
    }
    if scale < min {
        return min + rubber_band(scale - min, min * ZOOM_GIVE, EDGE_RESISTANCE);
    }
    scale
}

/// Where a pinch let go comes to rest: back inside 1×…the most, around the spot between the fingers.
pub fn pinch_rest(picture: Size, screen: Size, at: Placed, focal: Point, max: f64) -> Placed {
    let scale = clamp(at.scale, 1.0, max);
    if at.scale <= 0.0 {
        return Placed { scale, ..Placed::default() };
    }
    let grown = scale / at.scale;
    let room = pan_room(picture, scale, screen);
    Placed {
        x: clamp(focal.x - grown * (focal.x - at.x), -room.x, room.x),
        y: clamp(focal.y - grown * (focal.y - at.y), -room.y, room.y),
        scale,
    }
}

/// Where a let-go pull would come to rest: its travel and the way its speed carries it.
fn pull_projection(travel: f64, velocity: f64) -> f64 {
    travel + velocity * PULL_PROJECTION
}

/// Whether letting go closes the viewer: it would come to rest far enough away, either way.
pub fn pull_closes(travel: f64, velocity: f64, screen_height: f64) -> bool {
    pull_projection(travel, velocity).abs() > DISMISS.0.max(screen_height * DISMISS.1)
}

/// Which way a closing pull leaves: toward where it would come to rest.
pub fn pull_direction(travel: f64, velocity: f64) -> i32 {
    if pull_projection(travel, velocity) < 0.0 { -1 } else { 1 }
}

/// The speed a closing picture leaves with, never back toward the middle.
pub fn away_speed(direction: i32, velocity: f64) -> f64 {
    if direction > 0 { velocity.max(0.0) } else { velocity.min(0.0) }
}

/// A pull's progress, 0 at rest to 1 half a screen away.
pub fn pull_progress(translation_y: f64, screen_height: f64) -> f64 {
    if screen_height <= 0.0 {
        return 0.0;
    }
    (translation_y.abs() / (screen_height / 2.0)).min(1.0)
}

/// Where the picture sits for a pull of the finger: with it up and down, more loosely sideways, a little smaller.
pub fn pulled_placement(travel_x: f64, travel_y: f64, screen: Size, grab: Point) -> Placed {
    let scale = 1.0 - (1.0 - DISMISS_MIN_SCALE) * pull_progress(travel_y, screen.height);
    Placed {
        x: rubber_band(travel_x, screen.width / 2.0, FOLLOW) + grab.x * (1.0 - scale),
        y: travel_y + grab.y * (1.0 - scale),
        scale,
    }
}

/// The state the card reads.
pub fn view(screen: Size, picture: Size) -> Value {
    let room = pan_room(picture, ZOOM.0, screen);
    json!({
        "scale": ZOOM.0,
        "doubleTap": double_tap_zoom(picture, screen, ZOOM.2),
        "max": max_zoom(Some(picture.width * 2.0), screen.width),
        "roomX": room.x,
        "roomY": room.y,
        "line": format!("{:.1}× · {:.0}×{:.0}", ZOOM.0, picture.width, picture.height),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen() -> Size {
        Size { width: 390.0, height: 844.0 }
    }

    fn picture() -> Size {
        Size { width: 1200.0, height: 800.0 }
    }

    fn point(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn constants() {
        assert_eq!(ZOOM, (2.0, 2.0, 10.0));
        assert_eq!(DISMISS, (100.0, 0.15));
        assert_eq!(PULL_PROJECTION, 0.1);
        assert_eq!(DISMISS_MIN_SCALE, 0.75);
        assert_eq!((FOLLOW, EDGE_RESISTANCE, ZOOM_GIVE), (0.8, 0.55, 0.25));
    }

    #[test]
    fn how_far_it_may_zoom() {
        // a picture smaller than the screen still zooms twice
        assert_eq!(max_zoom(Some(200.0), 390.0), 2.0);
        // a large one zooms to twice its pixels, never past ten
        assert!(close(max_zoom(Some(1200.0), 390.0), 1200.0 / 390.0 * 2.0));
        assert_eq!(max_zoom(Some(5000.0), 390.0), 10.0);
        // nothing known yet
        assert_eq!(max_zoom(None, 390.0), 2.0);
        assert_eq!(max_zoom(Some(0.0), 390.0), 2.0);
        assert_eq!(max_zoom(Some(1200.0), 0.0), 2.0);
    }

    #[test]
    fn fitting_the_screen() {
        // a wide picture is as wide as the screen
        let fitted = fitted(Some(2.0), screen());
        assert!(close(fitted.width, 390.0));
        assert!(close(fitted.height, 195.0));
        // a tall one is as tall
        let tall = fitted(Some(0.4), screen());
        assert!(close(tall.width, 337.6));
        assert!(close(tall.height, 844.0));
        // unknown or broken keeps the screen
        assert_eq!(fitted(None, screen()), screen());
        assert_eq!(fitted(Some(f64::NAN), screen()), screen());
        assert_eq!(fitted(Some(0.0), screen()), screen());
    }

    #[test]
    fn the_double_tap_zoom() {
        // it fills the screen: 390/1200 is not enough, 844/800 is
        let zoom = double_tap_zoom(picture(), screen(), 10.0);
        assert!(close(zoom, 844.0 / 800.0));
        // a small picture still goes to twice
        let small = Size { width: 100.0, height: 100.0 };
        assert_eq!(double_tap_zoom(small, screen(), 10.0), 10.0.min((390.0_f64).max(844.0) / 100.0));
        // and the most caps it
        assert_eq!(double_tap_zoom(small, screen(), 3.0), 3.0);
        // a picture of no size does not divide by nothing
        assert_eq!(double_tap_zoom(Size::default(), screen(), 10.0), 2.0);
    }

    #[test]
    fn the_zoomed_rect() {
        let (x, y, width, height) = zoom_in_rect(picture(), screen(), point(195.0, 422.0), 10.0);
        let zoom = double_tap_zoom(picture(), screen(), 10.0);
        assert!(close(width, 390.0 / zoom));
        assert!(close(height, 844.0 / zoom));
        // the tapped spot stays inside the picture
        assert!(x >= 0.0 && x <= picture().width - width);
        assert!(y >= 0.0 && y <= picture().height - height);
    }

    #[test]
    fn the_room_to_pan() {
        // zoomed twice, the picture is wider and taller than the screen
        let room = pan_room(picture(), 2.0, screen());
        assert!(close(room.x, (2400.0 - 390.0) / 2.0));
        assert!(close(room.y, (1600.0 - 844.0) / 2.0));
        // at 1× the wide picture covers the width but not the height: only the width has room
        let room = pan_room(picture(), 1.0, screen());
        assert!(close(room.x, (1200.0 - 390.0) / 2.0));
        assert_eq!(room.y, 0.0);
    }

    #[test]
    fn zooming_at_a_focal_point() {
        let placed = zoom_in_at(picture(), screen(), point(100.0, -50.0), 10.0);
        let room = pan_room(picture(), placed.scale, screen());
        assert!(placed.x >= -room.x && placed.x <= room.x);
        assert!(placed.y >= -room.y && placed.y <= room.y);
        // the middle moves nowhere
        let middle = zoom_in_at(picture(), screen(), point(0.0, 0.0), 10.0);
        assert_eq!((middle.x, middle.y), (0.0, 0.0));
    }

    #[test]
    fn where_a_tap_falls() {
        // at 1× on a picture that covers the width, the top left corner is at the top of the picture
        let (x, y, width, height) = tap_on_zoomed(point(0.0, 0.0), picture(), screen(), 1.0, point(0.0, 0.0));
        assert_eq!(x, 0.0);
        // the picture is not as tall as the screen, so it sits centered: the screen's top is above it
        assert!(close(y, -22.0 / 800.0));
        assert_eq!((width, height), (1200.0, 800.0));
        // the middle is half of each
        let (x, y, _, _) = tap_on_zoomed(point(195.0, 200.0), picture(), screen(), 1.0, point(0.0, 0.0));
        assert!(close(x, 195.0 / 1200.0));
        assert!(close(y, (200.0 - 22.0) / 800.0));
        // the placed one counts from the centre
        let placed = Placed { x: 0.0, y: 0.0, scale: 1.0 };
        let (x, y, _, _) = tap_on_placed(point(195.0, 422.0), picture(), screen(), placed);
        assert!(close(x, 0.5));
        assert!(close(y, 0.5));
    }

    #[test]
    fn the_rubber_band() {
        // it moves, but less than the finger, and never reaches the limit
        let damped = rubber_band(50.0, 100.0, 0.55);
        assert!(damped > 0.0 && damped < 50.0);
        assert!(rubber_band(10_000.0, 100.0, 0.55) < 100.0);
        // the sign follows the finger
        assert!(rubber_band(-50.0, 100.0, 0.55) < 0.0);
        assert_eq!(rubber_band(50.0, 0.0, 0.55), 0.0);
        // undone, it gives the finger back
        let back = un_rubber_band(damped, 100.0, 0.55);
        assert!(close(back, 50.0));
        assert_eq!(un_rubber_band(50.0, 0.0, 0.55), 0.0);
        assert_eq!(un_rubber_band(50.0, 100.0, 0.0), 0.0);
    }

    #[test]
    fn the_rubber_clamp_and_the_drag() {
        // inside, nothing changes
        assert_eq!(rubber_clamp(50.0, 0.0, 100.0, 20.0), 50.0);
        // past the end it gives, and never past the limit
        let past = rubber_clamp(150.0, 0.0, 100.0, 20.0);
        assert!(past > 100.0 && past < 120.0);
        // an axis with no room does not move
        assert_eq!(rubber_clamp(50.0, 10.0, 10.0, 20.0), 10.0);
        // a drag from past the end comes back at the rate it went in
        assert_eq!(drag_within(50.0, 10.0, 0.0, 100.0, 20.0), 60.0);
        let out = drag_within(100.0, 10.0, 0.0, 100.0, 20.0);
        assert!(out > 100.0 && out < 110.0);
        let back = drag_within(out, -10.0, 0.0, 100.0, 20.0);
        assert!(close(back, 100.0));
        assert_eq!(drag_within(50.0, 10.0, 10.0, 10.0, 20.0), 10.0);
    }

    #[test]
    fn the_resisted_zoom_and_the_rest() {
        assert_eq!(resisted_zoom(2.0, 1.0, 4.0), 2.0);
        // past the most it gives a quarter more at most
        let past = resisted_zoom(5.0, 1.0, 4.0);
        assert!(past > 4.0 && past < 4.0 + 4.0 * ZOOM_GIVE);
        // below 1× the same
        let under = resisted_zoom(0.5, 1.0, 4.0);
        assert!(under < 1.0 && under > 1.0 - ZOOM_GIVE);
        // letting go comes back inside, around the fingers
        let at = Placed { x: 10.0, y: -5.0, scale: 5.0 };
        let rest = pinch_rest(picture(), screen(), at, point(0.0, 0.0), 4.0);
        assert_eq!(rest.scale, 4.0);
        let room = pan_room(picture(), 4.0, screen());
        assert!(rest.x >= -room.x && rest.x <= room.x);
    }

    #[test]
    fn the_pull() {
        // a slow release travels only its own distance
        assert!(close(pull_projection(50.0, 0.0), 50.0));
        // a flick carries on
        assert!(close(pull_projection(50.0, 3000.0), 350.0));
        // enough closes it, a short slow pull does not
        assert!(pull_closes(50.0, 3000.0, 844.0));
        assert!(!pull_closes(50.0, 0.0, 844.0));
        // a tall screen closes at 15% of its height
        assert!(pull_closes(160.0, 0.0, 1000.0));
        assert!(!pull_closes(140.0, 0.0, 1000.0));
        // the way it leaves
        assert_eq!(pull_direction(-10.0, 0.0), -1);
        assert_eq!(pull_direction(10.0, 0.0), 1);
        // and its speed never goes back toward the middle
        assert_eq!(away_speed(1, -50.0), 0.0);
        assert_eq!(away_speed(-1, 50.0), 0.0);
        assert_eq!(away_speed(1, 50.0), 50.0);
    }

    #[test]
    fn the_pulled_placement() {
        // at rest it is the picture as it was
        let placed = pulled_placement(0.0, 0.0, screen(), point(0.0, 0.0));
        assert_eq!(placed.scale, 1.0);
        assert_eq!((placed.x, placed.y), (0.0, 0.0));
        // half a screen down it is a quarter smaller, and the grabbed spot stays under the finger
        let placed = pulled_placement(0.0, 422.0, screen(), point(10.0, -10.0));
        assert!(close(placed.scale, DISMISS_MIN_SCALE));
        assert!(close(placed.y, 422.0 + -10.0 * (1.0 - DISMISS_MIN_SCALE)));
        // sideways it follows more loosely
        let placed = pulled_placement(100.0, 0.0, screen(), point(0.0, 0.0));
        assert!(placed.x > 0.0 && placed.x < 100.0);
        // a screen of no height makes no progress
        assert!(close(pull_progress(100.0, 0.0), 0.0));
        assert!(close(pull_progress(1000.0, 844.0), 1.0));
    }

    #[test]
    fn the_state() {
        let state = view(screen(), picture());
        assert_eq!(state["scale"], 2.0);
        assert!(state["doubleTap"].as_f64().unwrap() > 1.0);
        assert_eq!(state["roomY"], 378.0);
        assert_eq!(state["line"], "2.0× · 1200×800");
    }
}
