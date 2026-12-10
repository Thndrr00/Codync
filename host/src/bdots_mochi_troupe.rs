#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/FlowHubMochis.swift`: the troupe of mini
//! Mochis that walk around the top of a page, stop now and then, say hello when they meet, and blush when
//! poked.
//!
//! A walker moves by a share of the scene each second, never in one jump, and stops when it reaches the
//! place it picked. Two who come within a hair say hello, but not again for twelve seconds. A frame never
//! advances more than fifty milliseconds, so a window that was hidden does not make them leap across the
//! page. Only `botInsights` uses this.
//!
//! `bdots_mochi_desktop` owns where the Mochi sits on the desktop and where it looks; this owns the small
//! walkers of the page, and the numbers of their drawing.

use serde_json::{Value, json};

/// Where they walk, from the left of the scene to the right.
pub const RANGE: (f64, f64) = (0.05, 0.95);

/// How fast a walker may go, as a share of the scene per second.
pub const SPEED: (f64, f64) = (0.035, 0.08);

/// How long a walker rests once it arrives, in seconds.
pub const REST: (f64, f64) = (1.2, 5.0);

/// The longest frame that is stepped, in seconds: a hidden window does not make them leap.
pub const STEP_MAX_S: f64 = 0.05;

/// A walker closer than this to its place has arrived.
pub const ARRIVE_EPS: f64 = 0.004;

/// Two walkers closer than this say hello.
pub const MEET_DISTANCE: f64 = 0.09;

/// And not again for this long, in seconds.
pub const HELLO_EVERY_S: f64 = 12.0;

/// A poke lands within this share of the Mochi's size from its centre.
pub const POKE_SHARE: f64 = 0.6;

/// The walk lifts the drawing by this share of its size, at most.
pub const LIFT_SHARE: f64 = 0.07;

/// The centre used to measure a poke is this share of the size above the floor.
pub const BODY_DROP: f64 = 0.45;

/// The shadow under a Mochi: its width, and its height, as shares of the size.
pub const SHADOW: (f64, f64) = (0.52, 0.09);

/// The hop grows at this rate, and comes down at this one.
pub const HOP_RATE: f64 = 9.0;
pub const HOP_DECAY: f64 = 4.0;

/// One Mochi of the troupe, as far as the movement is concerned.
#[derive(Clone, Debug, PartialEq)]
pub struct Walker {
    /// The drawing's width, in points.
    pub size: f64,
    /// Where it starts, from 0 (left) to 1 (right).
    pub start: f64,
    /// Whether it walks; otherwise it stays where it started.
    pub roams: bool,
}

/// The frame to step: the time since the last one, never longer than a step.
pub fn step_dt(now: f64, last: f64) -> f64 {
    (now - last).clamp(0.0, STEP_MAX_S)
}

/// Where a walker is after a frame: it moves towards its place, never past it.
pub fn moved(x: f64, target: f64, speed: f64, dt: f64) -> f64 {
    let distance = target - x;
    let step = (distance.abs()).min(speed * dt);
    x + if distance > 0.0 { step } else { -step }
}

/// Whether a walker has reached the place it picked.
pub fn arrived(x: f64, target: f64) -> bool {
    (target - x).abs() < ARRIVE_EPS
}

/// Where a walker is drawn: a share of the scene, keeping half of it inside on both sides.
pub fn x_position(x: f64, size: f64, width: f64) -> f64 {
    size / 2.0 + x * (width - size).max(0.0)
}

/// How high the walk lifts the drawing: its hop, as a small share of its size.
pub fn lift(hop: f64, size: f64) -> f64 {
    hop.sin().abs() * size * LIFT_SHARE
}

/// How dark the shadow stays as the Mochi lifts off the floor.
pub fn shadow_opacity(lift: f64, size: f64) -> f64 {
    if size <= 0.0 {
        return 0.28;
    }
    (0.28 - lift / size).clamp(0.0, 0.28)
}

/// The walkers back to front: the small ones are drawn behind.
pub fn draw_order(sizes: &[f64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by(|left, right| sizes[*left].total_cmp(&sizes[*right]));
    order
}

/// Whether two walkers are close enough to say hello.
pub fn meets(left: f64, right: f64) -> bool {
    (left - right).abs() < MEET_DISTANCE
}

/// Whether a walker may say hello again: only after the pause.
pub fn can_say_hello(now: f64, last_hello: f64) -> bool {
    now - last_hello > HELLO_EVERY_S
}

/// Whether a click at that distance from a Mochi's centre lands on it.
pub fn poked(distance: f64, size: f64) -> bool {
    distance < size * POKE_SHARE
}

/// The hop after a frame: it grows while the Mochi walks, and comes down while it rests.
pub fn hop_frame(hop: f64, dt: f64, walking: bool) -> f64 {
    if walking { hop + dt * HOP_RATE } else { (hop - dt * HOP_DECAY).max(0.0) }
}

/// The line a card shows: how many walk, and how many stay.
pub fn troupe_line(walkers: &[Walker]) -> String {
    let roams = walkers.iter().filter(|walker| walker.roams).count();
    let stays = walkers.len() - roams;
    match (roams, stays) {
        (0, 0) => "No Mochi here".to_owned(),
        (0, stays) => format!("{stays} standing still"),
        (roams, 0) => format!("{roams} walking"),
        (roams, stays) => format!("{roams} walking · {stays} standing still"),
    }
}

/// Summary rows for the card.
pub fn summary(walkers: &[Walker]) -> Vec<(&'static str, String)> {
    let roams = walkers.iter().filter(|walker| walker.roams).count();
    vec![
        ("walkers", walkers.len().to_string()),
        ("roaming", roams.to_string()),
        ("range", format!("{:.0}–{:.0}%", RANGE.0 * 100.0, RANGE.1 * 100.0)),
        ("meet", format!("{MEET_DISTANCE:.2}")),
    ]
}

/// The state the card reads.
pub fn state(walkers: &[Walker], now: f64) -> Value {
    let order = draw_order(&walkers.iter().map(|walker| walker.size).collect::<Vec<f64>>());
    json!({
        "walkers": walkers.len(),
        "roaming": walkers.iter().filter(|walker| walker.roams).count(),
        "line": troupe_line(walkers),
        "order": order,
        "smallest": order.first().map(|index| walkers[*index].size),
        "largest": order.last().map(|index| walkers[*index].size),
        "hello": can_say_hello(now, 0.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walkers() -> Vec<Walker> {
        vec![
            Walker { size: 40.0, start: 0.2, roams: true },
            Walker { size: 28.0, start: 0.5, roams: true },
            Walker { size: 52.0, start: 0.8, roams: false },
        ]
    }

    #[test]
    fn constants() {
        assert_eq!(RANGE, (0.05, 0.95));
        assert_eq!(SPEED, (0.035, 0.08));
        assert_eq!(REST, (1.2, 5.0));
        assert_eq!(STEP_MAX_S, 0.05);
        assert_eq!(ARRIVE_EPS, 0.004);
        assert_eq!(MEET_DISTANCE, 0.09);
        assert_eq!(HELLO_EVERY_S, 12.0);
        assert_eq!(POKE_SHARE, 0.6);
        assert_eq!(LIFT_SHARE, 0.07);
        assert_eq!(BODY_DROP, 0.45);
        assert_eq!(SHADOW, (0.52, 0.09));
        assert_eq!((HOP_RATE, HOP_DECAY), (9.0, 4.0));
    }

    #[test]
    fn a_frame_never_jumps() {
        assert_eq!(step_dt(10.2, 10.0).round(), 0.05_f64.round());
        assert_eq!(step_dt(10.0, 10.2), 0.0);
        assert_eq!(step_dt(10.01, 10.0), 0.01);
    }

    #[test]
    fn a_walker_moves_towards_its_place_and_stops() {
        // a tenth of the scene a second at 0.05 for half a second: 0.02
        assert!((moved(0.5, 0.9, 0.08, 0.25) - 0.52).abs() < 1e-9);
        // never past it
        assert_eq!(moved(0.5, 0.51, 0.08, 1.0), 0.51);
        assert_eq!(moved(0.5, 0.49, 0.08, 1.0), 0.49);
        // and it has arrived within a hair
        assert!(arrived(0.5, 0.503));
        assert!(!arrived(0.5, 0.52));
        assert!(arrived(0.5, 0.5));
    }

    #[test]
    fn where_a_walker_is_drawn() {
        // half of it stays inside on the left
        assert_eq!(x_position(0.0, 40.0, 400.0), 20.0);
        assert_eq!(x_position(1.0, 40.0, 400.0), 380.0);
        // a scene narrower than the Mochi still draws it at its half
        assert_eq!(x_position(0.5, 40.0, 20.0), 20.0);
    }

    #[test]
    fn the_lift_and_the_shadow() {
        // no hop, no lift
        assert_eq!(lift(0.0, 40.0), 0.0);
        // the walk lifts it a little
        let up = lift(std::f64::consts::FRAC_PI_2, 40.0);
        assert!((up - 40.0 * LIFT_SHARE).abs() < 1e-9);
        // the shadow fades as it lifts, and never goes below nothing
        assert!((shadow_opacity(0.0, 40.0) - 0.28).abs() < 1e-9);
        assert!(shadow_opacity(up, 40.0) < 0.28);
        assert_eq!(shadow_opacity(100.0, 40.0), 0.0);
        assert_eq!(shadow_opacity(0.0, 0.0), 0.28);
    }

    #[test]
    fn the_small_ones_are_drawn_behind() {
        assert_eq!(draw_order(&[40.0, 28.0, 52.0]), [1, 0, 2]);
        assert!(draw_order(&[]).is_empty());
        assert_eq!(draw_order(&[10.0]), [0]);
    }

    #[test]
    fn meeting_and_greeting() {
        assert!(meets(0.40, 0.48));
        assert!(!meets(0.40, 0.50));
        // a hello now, and not again until the pause is over
        assert!(can_say_hello(20.0, 0.0));
        assert!(!can_say_hello(12.0, 0.0));
        assert!(can_say_hello(12.1, 0.0));
        assert!(!can_say_hello(0.0, 0.0));
    }

    #[test]
    fn poking_and_hopping() {
        assert!(poked(10.0, 40.0));
        assert!(!poked(24.0, 40.0));
        // a poke needs a real size
        assert!(!poked(1.0, 0.0));
        // the hop grows while walking and comes down while resting
        assert!((hop_frame(0.0, 0.05, true) - 0.45).abs() < 1e-9);
        assert!((hop_frame(0.5, 0.05, false) - 0.3).abs() < 1e-9);
        assert_eq!(hop_frame(0.1, 1.0, false), 0.0);
    }

    #[test]
    fn the_troupe_and_its_state() {
        let troupe = walkers();
        assert_eq!(troupe_line(&troupe), "2 walking · 1 standing still");
        assert_eq!(troupe_line(&[]), "No Mochi here");
        assert_eq!(troupe_line(&[Walker { size: 10.0, start: 0.5, roams: false }]), "1 standing still");
        let state = state(&troupe, 20.0);
        assert_eq!(state["walkers"], 3);
        assert_eq!(state["roaming"], 2);
        assert_eq!(state["order"], json!([1, 0, 2]));
        assert_eq!(state["smallest"], 28.0);
        assert_eq!(state["largest"], 52.0);
        assert_eq!(state["hello"], true);
        assert_eq!(summary(&troupe).len(), 4);
        assert_eq!(summary(&troupe)[1].1, "2");
    }
}
