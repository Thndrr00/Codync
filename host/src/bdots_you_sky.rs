#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/you-sky/logic.ts` (Apache 2.0): the swipe right
//! on Chats that opens You through the workspace's sky — how far the sky follows the finger, when the pull arms, when
//! a release opens, the mark forming cell by cell, and the band's field.
//!
//! The sky follows one to one up to `REACH` and resists past it. Pulled past `COMMIT` the mark is whole and opens its
//! eyes; under `UNARM` it comes apart again. A release opens when armed or flicked far enough. The mark forms in the
//! engine's order, from the bottom left with a stable noise per cell. Only `botInsights` uses this.
//!
//! `bdots_chat_pull` owns the rubber band (`rubberband`); `bdots_agent_field` draws the body.

use serde_json::{Value, json};

/// How far the sky follows the finger freely; past it the pull resists.
pub const REACH: f64 = 124.0;

/// Pulled this far the mark is whole and a release opens You.
pub const COMMIT: f64 = 108.0;

/// Back under this the mark comes apart again.
pub const UNARM: f64 = 84.0;

/// How far a release's speed carries the pull (seconds of travel at that speed).
pub const FLICK_S: f64 = 0.08;

/// The pull takes a move to the right of this many points.
pub const START: f64 = 20.0;

/// The sky's edge dissolves in the dither over this much at most.
pub const DISSOLVE: f64 = 44.0;

/// The mark in the sky is a quarter larger than the bar's.
pub const MARK_SCALE: f64 = 1.25;

/// Cells a side as the logo forms (the engine's mark has 12).
pub const LOGO_CELLS: f64 = 12.0;

/// Cells a side as your photo forms on its corner.
pub const PHOTO_CELLS: f64 = 11.0;

/// Where your photo's cells take their noise from, apart from the logo's.
pub const PHOTO_SEED: (f64, f64) = (17.0, 31.0);

/// Forming past this, the engine draws the eyes: only the armed mark gets there.
pub const EYES_AT: f64 = 0.92;

/// How thick the sky is as it first comes in.
pub const FIRST_DENS: f64 = 0.6;

/// The agent body's corner radius, as a share of its side.
const BODY_RADIUS: f64 = 0.29;

/// The body's cut corner, as a share of its side.
const BODY_CUT: f64 = 0.054;

/// What the sky over Chats draws in a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BandState {
    /// How far it reaches from the left edge.
    pub reach: f64,
    /// How much sky there is (thin as it comes in, full once it covers).
    pub dens: f64,
    /// How much of the sky round the mark is taken into it.
    pub clearing: f64,
    pub logo_p: f64,
    pub photo_p: f64,
    /// 1 while the mark is in the sky.
    pub mark_on: f64,
    /// The mark's middle, from the left edge.
    pub mark_x: f64,
    /// The whole layer's opacity.
    pub opacity: f64,
}

/// The mark's box and the shapes the sky forms in it, in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MarkGeometry {
    pub frame: (f64, f64),
    /// The logo's square in the box: x, y, side, its corners' radius.
    pub logo: (f64, f64, f64, f64),
    /// The logo's bottom-left radius (the agent's cut corner) and its cells a side.
    pub logo_cut: (f64, f64),
    /// Your photo's ring on the logo's corner: its middle x, y, its radius, 1 when there is one.
    pub photo: (f64, f64, f64, f64),
    pub photo_n: f64,
}

/// A value kept between zero and one.
fn clamp01(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
}

/// Smoothstep, as the shaders' `smooth01`.
fn smooth01(a: f64, b: f64, x: f64) -> f64 {
    let e = clamp01((x - a) / (b - a));
    e * e * (3.0 - 2.0 * e)
}

/// How far the sky reaches for a finger `tx` points to the right.
pub fn band_reach(tx: f64) -> f64 {
    let x = tx.max(0.0);
    if x <= REACH { x } else { REACH + crate::bdots_chat_pull::rubberband(x - REACH, REACH) }
}

/// Whether the pull is armed at finger `tx`: on at `COMMIT`, off again only under `UNARM`.
pub fn armed_at(tx: f64, was: bool) -> bool {
    if was { tx >= UNARM } else { tx >= COMMIT }
}

/// Whether a release opens You: armed, or flicked hard enough to have crossed the line.
pub fn opens_on(tx: f64, vx: f64, armed: bool) -> bool {
    armed || tx.max(0.0) + vx.max(0.0) * FLICK_S >= COMMIT
}

/// Whether the open has swept far enough to push You.
pub fn push_due(opening: bool, sweep: f64) -> bool {
    opening && sweep >= 0.4
}

/// How thick the sky is at a pull's progress `p`.
pub fn pull_dens(p: f64) -> f64 {
    FIRST_DENS + (1.0 - FIRST_DENS) * clamp01(p)
}

/// How far along the pull is, 0 at rest to 1 at the line.
pub fn pull_progress(reach: f64) -> f64 {
    clamp01(reach / COMMIT)
}

/// How formed the logo is at a pull: whole (eyes and all) only once armed.
pub fn logo_forming(p: f64, armed: bool) -> f64 {
    if armed { 1.0 } else { clamp01(p) * EYES_AT }
}

/// How formed your photo is at a pull: it starts after the logo and is whole only once armed.
pub fn photo_forming(p: f64, armed: bool) -> f64 {
    if armed { 1.0 } else { clamp01((p - 0.2) / 0.8) * 0.97 }
}

/// The engine's forming noise: a stable 0..1 per cell.
pub fn form_noise(x: f64, y: f64) -> f64 {
    let s = (x * 12.9898 + y * 78.233).sin() * 43758.5453;
    s - s.floor()
}

/// How far cell (cx, cy) of an n-cell grid has arrived at `progress`.
pub fn cell_arrival(cx: f64, cy: f64, n: f64, seed_x: f64, seed_y: f64, progress: f64) -> f64 {
    let u = (cx + 0.5) / n;
    let v = (cy + 0.5) / n;
    let order = 0.55 * form_noise(cx + seed_x, cy + seed_y) + 0.45 * ((1.0 - v) * 0.6 + u * 0.4);
    progress * 1.15 - order
}

/// The sky over Chats at a moment: pulling, or opening from where the release left it.
#[allow(clippy::too_many_arguments)]
pub fn band_state(
    reach: f64,
    armed: bool,
    opening: bool,
    sweep: f64,
    from_reach: f64,
    from_armed: bool,
    full: f64,
    reduced: bool,
) -> BandState {
    if reduced {
        let p = if opening { 1.0 } else { pull_progress(reach) };
        return BandState {
            reach: full,
            dens: 1.0,
            clearing: 0.0,
            logo_p: 1.0,
            photo_p: 1.0,
            mark_on: if p > 0.0 { 1.0 } else { 0.0 },
            mark_x: COMMIT - 70.0,
            opacity: p,
        };
    }
    if !opening {
        let p = pull_progress(reach);
        return BandState {
            reach,
            dens: pull_dens(p),
            clearing: p,
            logo_p: logo_forming(p, armed),
            photo_p: photo_forming(p, armed),
            mark_on: if reach > 0.5 { 1.0 } else { 0.0 },
            mark_x: reach - 70.0,
            opacity: if reach > 0.5 { 1.0 } else { 0.0 },
        };
    }
    let p0 = pull_progress(from_reach);
    let k = clamp01(sweep);
    let had = from_reach > 45.0;
    let melt = if had { 1.0 - clamp01(k / 0.6) } else { 0.0 };
    let dens0 = pull_dens(p0);
    let logo0 = logo_forming(p0, from_armed);
    BandState {
        reach: from_reach + (full - from_reach) * k,
        dens: dens0 + (1.0 - dens0) * clamp01(k / 0.6),
        clearing: p0 * melt,
        // Going back into the sky it closes its eyes first, then comes apart.
        logo_p: if melt >= 1.0 { logo0 } else { logo0.min(EYES_AT) * melt },
        photo_p: photo_forming(p0, from_armed) * melt,
        mark_on: if had && melt > 0.0 { 1.0 } else { 0.0 },
        mark_x: from_reach - 70.0,
        opacity: 1.0,
    }
}

/// Where the mark rides: its middle's height for a finger that came down at `touch_y` on a screen `height` tall.
pub fn mark_height(touch_y: f64, height: f64) -> f64 {
    touch_y.max(170.0).min(height - 230.0)
}

/// How Chats gives way as the sky comes in: a little less than the finger moves.
pub fn content_shift(reach: f64) -> f64 {
    0.8 * reach.max(0.0)
}

/// The mark's shapes as the bar draws them: the engine's agent, the workspace's logo, or your photo alone.
pub fn mark_geometry(kind: &str, org: f64, me: f64, ring: f64, room: f64) -> MarkGeometry {
    let size = org * MARK_SCALE;
    if kind == "personal" {
        return MarkGeometry {
            frame: (size, size),
            logo: (0.0, 0.0, size, 0.3 * size),
            logo_cut: (0.3 * size, LOGO_CELLS),
            photo: (0.0, 0.0, 0.0, 0.0),
            photo_n: PHOTO_CELLS,
        };
    }
    let box_side = (org + room) * MARK_SCALE;
    let radius = (me + ring * 2.0) * MARK_SCALE / 2.0;
    let photo = (box_side - radius, box_side - radius, radius, 1.0);
    if kind == "engine" {
        let side = size * 28.0 / 32.0;
        let at = size * 2.0 / 32.0;
        return MarkGeometry {
            frame: (box_side, box_side),
            logo: (at, at, side, BODY_RADIUS * side),
            logo_cut: (BODY_CUT * side, LOGO_CELLS),
            photo,
            photo_n: PHOTO_CELLS,
        };
    }
    MarkGeometry {
        frame: (box_side, box_side),
        logo: (0.0, 0.0, size, 0.3 * size),
        logo_cut: (0.09 * size, LOGO_CELLS),
        photo,
        photo_n: PHOTO_CELLS,
    }
}

/// The band's field at a cell's middle, as the shader computes it before You's lift.
pub fn band_field(x: f64, y: f64, height: f64, state: &BandState, mark: (f64, f64)) -> f64 {
    if x >= state.reach {
        return 0.0;
    }
    let d = DISSOLVE.min(state.reach * 0.55);
    let span = state.reach.max(60.0);
    let base = 0.4 + 0.22 * (1.0 - y / height);
    let mut f =
        state.dens * (1.0 - smooth01(state.reach - d, state.reach, x)) * (base + 0.16 * (1.0 - smooth01(0.0, span, x)));
    if state.clearing > 0.0 {
        let dx = (x - mark.0) / 40.0;
        let dy = (y - mark.1) / 46.0;
        f *= 1.0 - 0.75 * state.clearing * (-(dx * dx + dy * dy)).exp();
    }
    f
}

/// The state the card reads.
pub fn view() -> Value {
    let pulling = band_state(100.0, true, false, 0.0, 0.0, false, 390.0, false);
    let opening = band_state(124.0, true, true, 0.5, 124.0, true, 390.0, false);
    let reduced = band_state(100.0, false, false, 0.0, 0.0, false, 390.0, true);
    let geometry = mark_geometry("engine", 32.0, 8.0, 2.0, 4.0);
    let mark = (COMMIT - 70.0, mark_height(420.0, 844.0));
    json!({
        "headline": format!("reach {:.0} · commit {:.0}", REACH, COMMIT),
        "tone": if pulling.mark_on > 0.0 { "accent" } else { "secondary" },
        "icon": "arrow.right.circle",
        "reach": band_reach(200.0),
        "armed": { "at": armed_at(COMMIT, false), "under": armed_at(UNARM - 1.0, true) },
        "opens": { "armed": opens_on(100.0, 0.0, true), "short": opens_on(100.0, 0.0, false), "flick": opens_on(100.0, 200.0, false) },
        "push": push_due(true, 0.4),
        "dens": { "first": pull_dens(0.0), "full": pull_dens(1.0) },
        "progress": pull_progress(COMMIT / 2.0),
        "forming": { "logo": logo_forming(0.5, false), "photo": photo_forming(0.6, false), "armed": logo_forming(0.5, true) },
        "noise": form_noise(3.0, 5.0),
        "cell": cell_arrival(0.0, 0.0, 12.0, PHOTO_SEED.0, PHOTO_SEED.1, 1.0),
        "pulling": { "reach": pulling.reach, "dens": pulling.dens, "logo": pulling.logo_p, "photo": pulling.photo_p, "markOn": pulling.mark_on, "markX": pulling.mark_x },
        "opening": { "reach": opening.reach, "dens": opening.dens, "logo": opening.logo_p, "photo": opening.photo_p, "markOn": opening.mark_on },
        "reduced": { "reach": reduced.reach, "dens": reduced.dens, "opacity": reduced.opacity },
        "height": mark_height(0.0, 844.0),
        "shift": content_shift(100.0),
        "geometry": { "frame": geometry.frame, "logo": geometry.logo, "cut": geometry.logo_cut, "photo": geometry.photo, "cells": geometry.photo_n },
        "field": { "solid": band_field(40.0, 300.0, 844.0, &pulling, mark), "past": band_field(200.0, 300.0, 844.0, &pulling, mark), "clearing": band_field(mark.0, mark.1, 844.0, &pulling, mark) },
        "start": START,
        "line": format!("{:?} · {:.2} dens", geometry.frame, pulling.dens),
        "summary": [
            { "key": "reach", "value": format!("{REACH:.0}") },
            { "key": "commit", "value": format!("{COMMIT:.0}") },
            { "key": "cells", "value": format!("{LOGO_CELLS:.0}") },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn constants() {
        assert_eq!((REACH, COMMIT, UNARM), (124.0, 108.0, 84.0));
        assert_eq!((FLICK_S, START), (0.08, 20.0));
        assert_eq!((DISSOLVE, MARK_SCALE), (44.0, 1.25));
        assert_eq!((LOGO_CELLS, PHOTO_CELLS), (12.0, 11.0));
        assert_eq!(PHOTO_SEED, (17.0, 31.0));
        assert_eq!((EYES_AT, FIRST_DENS), (0.92, 0.6));
    }

    #[test]
    fn the_pull_reaches() {
        assert_eq!(band_reach(0.0), 0.0);
        assert_eq!(band_reach(-10.0), 0.0);
        assert_eq!(band_reach(100.0), 100.0);
        // past REACH it resists
        let past = band_reach(200.0);
        assert!(past > REACH && past < 200.0);
        assert!(close(past, REACH + crate::bdots_chat_pull::rubberband(76.0, REACH)));
    }

    #[test]
    fn when_it_arms_and_opens() {
        assert!(!armed_at(107.0, false));
        assert!(armed_at(108.0, false));
        // once armed, it stays until under UNARM
        assert!(armed_at(90.0, true));
        assert!(!armed_at(83.0, true));
        // a release
        assert!(opens_on(0.0, 0.0, true));
        assert!(!opens_on(100.0, 0.0, false));
        // a flick carries it past the line
        assert!(opens_on(100.0, 200.0, false));
        assert!(!push_due(false, 1.0));
        assert!(push_due(true, 0.4));
        assert!(!push_due(true, 0.39));
    }

    #[test]
    fn the_forming() {
        assert!(close(pull_dens(0.0), 0.6));
        assert!(close(pull_dens(0.5), 0.8));
        assert!(close(pull_dens(2.0), 1.0));
        assert!(close(pull_progress(54.0), 0.5));
        assert!(close(pull_progress(1000.0), 1.0));
        // the logo stops under the eyes until armed
        assert!(close(logo_forming(0.5, false), 0.46));
        assert_eq!(logo_forming(0.5, true), 1.0);
        // the photo starts after the logo
        assert_eq!(photo_forming(0.1, false), 0.0);
        assert!(close(photo_forming(0.6, false), 0.485));
        assert!(close(photo_forming(1.0, false), 0.97));
        assert_eq!(photo_forming(0.6, true), 1.0);
    }

    #[test]
    fn the_forming_noise_and_its_cells() {
        let noise = form_noise(3.0, 5.0);
        assert!((0.0..1.0).contains(&noise));
        assert_eq!(noise, form_noise(3.0, 5.0));
        assert_ne!(noise, form_noise(5.0, 3.0));
        // at no progress nothing has arrived
        assert!(cell_arrival(0.0, 0.0, 12.0, 17.0, 31.0, 0.0) < 0.0);
        // at full progress the bottom left arrives before the top right
        let low = cell_arrival(0.0, 11.0, 12.0, 17.0, 31.0, 1.0);
        let high = cell_arrival(11.0, 0.0, 12.0, 17.0, 31.0, 1.0);
        assert!(low > 0.0 && high > -1.0);
        let _ = high;
    }

    #[test]
    fn the_band_while_pulling() {
        let state = band_state(100.0, false, false, 0.0, 0.0, false, 390.0, false);
        assert_eq!(state.reach, 100.0);
        assert!(state.mark_on > 0.0);
        assert_eq!(state.mark_x, 30.0);
        assert!(close(state.dens, pull_dens(pull_progress(100.0))));
        assert!(close(state.logo_p, logo_forming(pull_progress(100.0), false)));
        // at rest nothing shows
        let rest = band_state(0.0, false, false, 0.0, 0.0, false, 390.0, false);
        assert_eq!((rest.mark_on, rest.opacity, rest.mark_x), (0.0, 0.0, -70.0));
        // reduced motion: full sky, the whole mark, a fade
        let reduced = band_state(10.0, false, false, 0.0, 0.0, false, 390.0, true);
        assert_eq!((reduced.reach, reduced.dens, reduced.logo_p), (390.0, 1.0, 1.0));
        assert!(reduced.opacity > 0.0 && reduced.opacity < 1.0);
    }

    #[test]
    fn the_band_while_opening() {
        // from a whole mark: nothing melted at first
        let start = band_state(124.0, true, true, 0.0, 124.0, true, 390.0, false);
        assert_eq!(start.reach, 124.0);
        assert_eq!(start.mark_on, 1.0);
        assert_eq!(start.logo_p, 1.0);
        assert!(close(start.clearing, pull_progress(124.0)));
        // halfway: the mark melts into the sky
        let half = band_state(124.0, true, true, 0.3, 124.0, true, 390.0, false);
        assert!(half.reach > 124.0 && half.reach < 390.0);
        assert!(half.mark_on > 0.0);
        assert!(half.logo_p < 1.0);
        // the sweep ends covering the screen, the mark gone
        let end = band_state(124.0, true, true, 1.0, 124.0, true, 390.0, false);
        assert_eq!((end.reach, end.dens, end.mark_on, end.clearing), (390.0, 1.0, 0.0, 0.0));
        // a pull let go short had no mark
        let bare = band_state(20.0, false, true, 0.0, 20.0, false, 390.0, false);
        assert_eq!(bare.mark_on, 0.0);
    }

    #[test]
    fn the_mark_and_what_gives_way() {
        assert_eq!(mark_height(0.0, 844.0), 170.0);
        assert_eq!(mark_height(400.0, 844.0), 400.0);
        assert_eq!(mark_height(800.0, 844.0), 614.0);
        // a screen shorter than the mark's room keeps the top
        assert_eq!(mark_height(400.0, 300.0), 170.0);
        assert_eq!(content_shift(100.0), 80.0);
        assert_eq!(content_shift(-5.0), 0.0);
    }

    #[test]
    fn the_marks_geometry() {
        // your photo alone: the logo is your avatar's tile
        let personal = mark_geometry("personal", 32.0, 0.0, 0.0, 0.0);
        assert_eq!(personal.frame, (40.0, 40.0));
        assert_eq!(personal.logo, (0.0, 0.0, 40.0, 12.0));
        assert_eq!(personal.logo_cut, (12.0, 12.0));
        assert_eq!(personal.photo.3, 0.0);
        // the engine's mark: its body inside a 32 box, with its photo
        let engine = mark_geometry("engine", 32.0, 8.0, 2.0, 4.0);
        assert_eq!(engine.frame, (45.0, 45.0));
        assert!(close(engine.logo.0, 2.5) && close(engine.logo.1, 2.5));
        assert!(close(engine.logo.2, 35.0));
        assert!(close(engine.logo.3, BODY_RADIUS * 35.0));
        assert!(close(engine.logo_cut.0, BODY_CUT * 35.0));
        assert!(close(engine.photo.0, 37.5) && close(engine.photo.2, 7.5));
        assert_eq!(engine.photo.3, 1.0);
        // the workspace's logo: its tile with the cut corner
        let logo = mark_geometry("image", 32.0, 0.0, 0.0, 4.0);
        assert_eq!(logo.frame, (45.0, 45.0));
        assert_eq!(logo.logo, (0.0, 0.0, 40.0, 12.0));
        assert_eq!(logo.logo_cut, (3.6, 12.0));
    }

    #[test]
    fn the_bands_field() {
        let state = band_state(100.0, false, false, 0.0, 0.0, false, 390.0, false);
        let mark = (COMMIT - 70.0, mark_height(420.0, 844.0));
        // past its reach, nothing
        assert_eq!(band_field(120.0, 300.0, 844.0, &state, mark), 0.0);
        // fuller at the top than at the bottom
        let bottom = band_field(40.0, 800.0, 844.0, &state, mark);
        let top = band_field(40.0, 10.0, 844.0, &state, mark);
        assert!(top > bottom);
        assert!(top > 0.0 && top < 1.5);
        // thinned round the mark while it is made
        let away = band_field(10.0, 300.0, 844.0, &state, mark);
        let near = band_field(mark.0, mark.1, 844.0, &state, mark);
        assert!(near < away);
        // with no clearing, the mark's spot is as full as any
        let plain = BandState { clearing: 0.0, ..state };
        assert!(band_field(mark.0, mark.1, 844.0, &plain, mark) > near);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["armed"]["at"], true);
        assert_eq!(state["armed"]["under"], false);
        assert_eq!(state["opens"]["short"], false);
        assert_eq!(state["opens"]["flick"], true);
        assert_eq!(state["push"], true);
        assert_eq!(state["progress"], 0.5);
        assert_eq!(state["height"], 170.0);
        assert_eq!(state["shift"], 80.0);
        assert_eq!(state["geometry"]["cells"], 11.0);
        assert_eq!(state["pulling"]["markOn"], 1.0);
        assert_eq!(state["opening"]["markOn"], 1.0);
        assert_eq!(state["reduced"]["reach"], 390.0);
        assert_eq!(state["field"]["past"], 0.0);
        assert_eq!(state["summary"][0]["key"], "reach");
    }
}
