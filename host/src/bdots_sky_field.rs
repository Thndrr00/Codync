#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/sky/math.ts` and `packages/ui/src/sky/math.ts` (Apache
//! 2.0): the pixel drawings of the app as math — the home's sky, a request's fuse, the spend bar, a mission's plan
//! track, the working line's sweep, the conversation pill, the launch horizon, and the computer sprites rising through
//! the sky.
//!
//! A field gives the tone position (0 = first tone, 1 = last) of a cell at `(u, v)` and time `t`. The app draws them
//! with a Skia shader that does the same steps, so `shader_bayer`, `shader_tone_index` and `shader_cell` mirror it
//! line by line; the web's loop picks the same tone through the shared dither table. Only `botInsights` uses this.
//!
//! `bdots_aurora_field` owns the 4×4 Bayer table (`bayer_threshold`); `bdots_hub_themes::rgba` paints CSS.

/// The most plan items the shader's `states[48]` holds.
pub const MAX_PLAN_ITEMS: usize = 48;

/// A sprite is nine cells across and tall.
pub const SPRITE_CELLS: f64 = 9.0;

/// A pixel agent going up an agent's computer's sky: its column, pace (sky cells a second) and where it starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputerSprite {
    pub x: f64,
    pub speed: f64,
    pub phase: f64,
    pub blink: f64,
    pub ghost: bool,
}

/// At the sides, so they stay clear of the card in the middle.
pub const COMPUTER_SPRITES: &[ComputerSprite] = &[
    ComputerSprite { x: 0.03, speed: 5.0, phase: 0.1, blink: 0.4, ghost: true },
    ComputerSprite { x: 0.16, speed: 3.5, phase: 0.6, blink: 2.1, ghost: false },
    ComputerSprite { x: 0.84, speed: 4.5, phase: 0.35, blink: 1.2, ghost: true },
    ComputerSprite { x: 0.97, speed: 3.8, phase: 0.85, blink: 3.0, ghost: false },
];

/// A mission's plan as pixel cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanState {
    Done,
    Run,
    Todo,
}

/// A cell of a drawing, in points and in units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub x: f64,
    pub y: f64,
    pub u: f64,
    pub v: f64,
}

/// Up to eight tones as the shader's flat `pal[8]`, and its last index.
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub pal: Vec<f64>,
    pub last: usize,
}

/// GLSL `mod`: always positive for a positive divisor.
pub fn modulo(a: f64, b: f64) -> f64 {
    if b == 0.0 { a } else { a - b * (a / b).floor() }
}

/// GLSL `fract`.
pub fn fract(a: f64) -> f64 {
    a - a.floor()
}

/// A stable pseudo-random number from two cell coordinates.
pub fn hash2(a: f64, b: f64) -> f64 {
    let s = (a * 127.1 + b * 311.7).sin() * 43758.5453;
    s - s.floor()
}

/// The same thresholds without a table (the shader can't index arrays by a computed value).
pub fn shader_bayer(x: f64, y: f64) -> f64 {
    let sub = |a: f64, b: f64| {
        if a < 0.5 {
            if b < 0.5 { 0.0 } else { 3.0 }
        } else if b < 0.5 {
            2.0
        } else {
            1.0
        }
    };
    let x0 = modulo(x, 2.0);
    let y0 = modulo(y, 2.0);
    let x1 = modulo((x / 2.0).floor(), 2.0);
    let y1 = modulo((y / 2.0).floor(), 2.0);
    (4.0 * sub(x0, y0) + sub(x1, y1) + 0.5) / 16.0
}

/// Where a sprite stands at `t` seconds, in the sky cells of a `w`×`h` sky.
pub fn computer_sprite_at(sprite: &ComputerSprite, t: f64, w: f64, h: f64) -> (f64, f64) {
    let travel = h + 2.0 * SPRITE_CELLS;
    let risen = t * sprite.speed + sprite.phase * travel;
    let y = h + SPRITE_CELLS - (risen - travel * (risen / travel).floor());
    let sway = (t * 0.7 + sprite.phase * 6.28).sin() * 2.0;
    ((sprite.x * (w - SPRITE_CELLS) + sway).round(), y.round())
}

/// A sprite blinks for a moment every four seconds.
pub fn computer_sprite_blinks(sprite: &ComputerSprite, t: f64) -> bool {
    (t + sprite.blink) % 4.0 < 0.16
}

/// The home's sky: a soft glow low in the middle, fading to the top, with a few twinkling stars.
pub fn sky_field(u: f64, v: f64, t: f64, x: f64, y: f64) -> f64 {
    let dx = (u - 0.5) * 1.5;
    let dy = (v - 0.78) * 1.8;
    let mut f = 0.85 * (-(dx * dx + dy * dy) / 0.26).exp();
    f *= 1.0 + 0.06 * (t * 0.6 + u * 5.0).sin();
    let k = (1.0 - v).min(1.0) / 0.5;
    f *= k * k * (3.0 - 2.0 * k);
    let h = hash2(x, y);
    if f < 0.12 && h > 0.988 && v < 0.7 {
        f = 0.45 + 0.4 * (t * 1.6 + h * 90.0).sin();
    }
    f
}

/// The fuse of a request: lit up to `remaining` (0..1) with a bright, flickering edge; dotted after it.
pub fn fuse_field(remaining: f64, u: f64, t: f64) -> f64 {
    let rem = remaining.max(0.0);
    if u > rem {
        return if (u * 140.0).floor() as i64 % 3 == 0 { 0.12 } else { 0.0 };
    }
    let d = rem - u;
    let edge = (-(d * d) / 0.0006).exp() * (0.75 + 0.25 * (t * 9.0 + u * 40.0).sin());
    (0.38 + 0.1 * (t * 1.4 - u * 18.0).sin() + edge).min(1.0)
}

/// The spend bar: filled up to `k` (0..1), dotted after it.
pub fn bar_field(k: f64, u: f64) -> f64 {
    if u > k { if (u * 120.0).floor() as i64 % 3 == 0 { 0.12 } else { 0.0 } } else { 0.45 + 0.25 * u }
}

/// A mission's plan as pixel cells: done = solid, running = breathing, to do = dotted outline.
pub fn track_field(items: &[PlanState], u: f64, v: f64, t: f64, x: f64, y: f64) -> f64 {
    let n = items.len().max(1);
    let k = ((u * n as f64).floor() as usize).min(n - 1);
    let local = u * n as f64 - k as f64;
    if local > 0.8 {
        return 0.0;
    }
    match items.get(k).copied().unwrap_or(PlanState::Todo) {
        PlanState::Done => 0.62 + 0.25 * (1.0 - v),
        PlanState::Run => 0.3 + 0.32 * (0.5 + 0.5 * (t * 4.0 + k as f64).sin()),
        PlanState::Todo => {
            let outline = v < 0.2 || v > 0.8 || local < 0.12 || local > 0.68;
            if outline && (x + y) % 2.0 == 0.0 { 0.2 } else { 0.0 }
        }
    }
}

/// The working line's background: a soft band sweeping left to right every five seconds.
pub fn sweep_field(u: f64, t: f64) -> f64 {
    let c = modulo(t * 0.32, 1.6) - 0.3;
    let d = u - c;
    0.08 + 0.5 * (-(d * d) / 0.035).exp()
}

/// The conversation header's pill: a little of the agent's sky at its right end, breathing.
pub fn pill_field(u: f64, v: f64, t: f64) -> f64 {
    let e = ((u - 0.55) / 0.45).max(0.0);
    0.55 * e * e * (0.8 + 0.2 * (v * 5.0 + t * 0.7).sin())
}

/// The pill while the agent works: a sweep in its color crossing it, stronger to the right.
pub fn pill_work_field(u: f64, v: f64, t: f64) -> f64 {
    let p = modulo(t * 0.42, 1.6) - 0.3;
    let d = u - p;
    let band = 0.32 * u * u * u + 0.5 * (-(d * d) / 0.02).exp() * (0.5 + 0.5 * u);
    band.min(0.75) + 0.04 * (v * 6.0 + t).sin()
}

/// The launch splash's sky up to `level` (share of the height from the bottom), deepest at the bottom.
pub fn horizon_field(level: f64, u: f64, v: f64, t: f64) -> f64 {
    let edge = v - (1.0 - level) + 0.08 * level * (u * 6.0 + t * 1.1).sin();
    let s = (edge / level.max(0.0001)).clamp(0.0, 1.0);
    s * s * (3.0 - 2.0 * s) * 0.97
}

/// The grid of a drawing `width`×`height` (points) at `pixel` points per cell.
pub fn grid_of(width: f64, height: f64, pixel: f64) -> (f64, f64) {
    if !(pixel > 0.0) {
        return (2.0, 2.0);
    }
    ((width / pixel).ceil().max(2.0), (height / pixel).ceil().max(2.0))
}

/// The shared dither's threshold at a sky pixel.
fn bayer_at(x: f64, y: f64) -> f64 {
    let row = (y as i64).rem_euclid(4) as usize;
    let col = (x as i64).rem_euclid(4) as usize;
    crate::bdots_aurora_field::bayer_threshold(row, col)
}

/// A tone index from a field's value, with the shared dither table (the web's `ditherIndex`).
fn dither_index(f: f64, levels: usize, x: f64, y: f64) -> usize {
    let c = f.clamp(0.0, 1.0);
    let s = c * levels as f64;
    let lo = s as usize;
    let idx = if s - lo as f64 > bayer_at(x, y) { lo + 1 } else { lo };
    idx.min(levels)
}

/// The web's choice of tone for a cell: the index in a palette of `count` tones.
pub fn web_tone_index(f: f64, count: usize, x: f64, y: f64) -> usize {
    dither_index(f, count.saturating_sub(1), x, y)
}

/// The shader's choice, step by step as in SkSL (`clamp`, `floor`, the Bayer formula, `min`).
pub fn shader_tone_index(f: f64, count: usize, x: f64, y: f64) -> usize {
    let levels = count.saturating_sub(1);
    let c = f.clamp(0.0, 1.0);
    let s = c * levels as f64;
    let b = s.floor();
    let idx = if s - b > shader_bayer(x, y) { b + 1.0 } else { b };
    (idx as usize).min(levels)
}

/// The shader's cell for a point (px, py) in points: its integer coordinates and (u, v).
pub fn shader_cell(px: f64, py: f64, width: f64, height: f64, pixel: f64) -> Cell {
    let safe = if pixel > 0.0 { pixel } else { 1.0 };
    let x = (px / safe).floor();
    let y = (py / safe).floor();
    let (w, h) = grid_of(width, height, safe);
    Cell { x, y, u: x / w, v: y / h }
}

/// "#rrggbb" → [r, g, b, 1] in 0..1 (a shader uniform).
pub fn rgba_units(hex: &str) -> [f64; 4] {
    let digits = hex.strip_prefix('#').unwrap_or(hex);
    let digits = if digits.len() >= 6 { &digits[..6] } else { digits };
    let n = u32::from_str_radix(digits, 16).unwrap_or(0);
    [f64::from((n >> 16) & 255) / 255.0, f64::from((n >> 8) & 255) / 255.0, f64::from(n & 255) / 255.0, 1.0]
}

/// Up to eight tones as the shader's `pal[8]` (flat, padded with the last tone) and its last index.
pub fn palette_uniform(tones: &[&str]) -> Palette {
    let list: Vec<&str> = tones.iter().take(8).copied().collect();
    let mut pal: Vec<f64> = Vec::with_capacity(8 * 4);
    for index in 0..8 {
        let tone = list.get(index.min(list.len().saturating_sub(1))).copied().unwrap_or("#000000");
        pal.extend(rgba_units(tone));
    }
    Palette { pal, last: list.len().saturating_sub(1) }
}

/// Plan states as the shader's `states[48]`: 2 done, 1 running, 0 to do.
pub fn states_uniform(items: &[PlanState]) -> Vec<u8> {
    (0..MAX_PLAN_ITEMS)
        .map(|index| match items.get(index) {
            Some(PlanState::Done) => 2,
            Some(PlanState::Run) => 1,
            _ => 0,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn constants() {
        assert_eq!(MAX_PLAN_ITEMS, 48);
        assert_eq!(SPRITE_CELLS, 9.0);
        assert_eq!(COMPUTER_SPRITES.len(), 4);
        // at the sides, clear of the card in the middle
        assert!(COMPUTER_SPRITES[0].x < 0.1 && COMPUTER_SPRITES[3].x > 0.9);
    }

    #[test]
    fn the_shader_bayer_matches_the_table() {
        // the analytic thresholds are the 4×4 table's
        for y in 0..4 {
            for x in 0..4 {
                let table = crate::bdots_aurora_field::bayer_threshold(y, x);
                assert!(close(shader_bayer(x as f64, y as f64), table), "{x},{y}");
            }
        }
        assert!(close(shader_bayer(0.0, 0.0), 0.03125));
        assert!(close(shader_bayer(1.0, 0.0), 0.53125));
        // beyond the table it repeats every two
        assert!(close(shader_bayer(2.0, 2.0), shader_bayer(0.0, 0.0)));
    }

    #[test]
    fn glsl_bits() {
        assert!(close(modulo(5.0, 1.6), 0.2));
        assert!(close(modulo(-1.0, 2.0), 1.0));
        // a divisor of nothing doesn't hang or go inf
        assert_eq!(modulo(3.0, 0.0), 3.0);
        assert!(close(fract(-0.25), 0.75));
        assert!(close(fract(2.25), 0.25));
        let h = hash2(3.0, 5.0);
        assert!((0.0..1.0).contains(&h));
        assert_eq!(hash2(3.0, 5.0), h);
        assert_ne!(hash2(3.0, 5.0), hash2(5.0, 3.0));
    }

    #[test]
    fn the_computer_sprites() {
        let sprite = COMPUTER_SPRITES[0];
        let (x, y) = computer_sprite_at(&sprite, 0.0, 100.0, 100.0);
        // under the sky's bottom, on its way up
        assert!(y > 90.0 && y <= 109.0);
        assert!(x > 0.0 && x < 10.0);
        // higher a moment later
        let (_, later) = computer_sprite_at(&sprite, 2.0, 100.0, 100.0);
        assert!(later < y);
        // it wraps around rather than leaving for good
        let (_, wrapped) = computer_sprite_at(&sprite, 100.0, 100.0, 100.0);
        assert!(wrapped >= 0.0 && wrapped <= 118.0);
        // blinks for a moment every four seconds
        let blinking = ComputerSprite { blink: 0.4, ..sprite };
        assert!(computer_sprite_blinks(&blinking, 3.6));
        assert!(!computer_sprite_blinks(&blinking, 0.0));
    }

    #[test]
    fn the_sky_and_its_stars() {
        // the glow is low in the middle
        let low = sky_field(0.5, 0.78, 0.0, 4.0, 6.0);
        let high = sky_field(0.5, 0.05, 0.0, 4.0, 6.0);
        assert!(low > high);
        assert!((0.2..0.5).contains(&low));
        // every value stays a tone position
        for step in 0..10 {
            let u = f64::from(step) / 10.0;
            let f = sky_field(u, 0.5, 1.2, u * 40.0, 3.0);
            assert!((0.0..=1.0).contains(&f));
        }
    }

    #[test]
    fn the_fuse_and_the_bar() {
        // the edge is the brightest part
        let edge = fuse_field(0.5, 0.5, 0.0);
        assert!(edge >= 0.3);
        // past what is left: dotted, one cell in three
        assert_eq!(fuse_field(0.5, 0.8, 0.0), 0.0);
        assert_eq!(fuse_field(0.5, 0.52, 0.0), 0.12);
        // nothing left is all dotted
        assert!(fuse_field(-1.0, 0.5, 0.0) <= 0.12);
        // the spending bar fills, then dots
        assert!(close(bar_field(0.5, 0.2), 0.5));
        // filled, it brightens up to the end
        assert!(bar_field(0.5, 0.49) > bar_field(0.5, 0.0));
    }

    #[test]
    fn the_plan_track() {
        let items = [PlanState::Done, PlanState::Run, PlanState::Todo];
        // done is solid
        assert!(close(track_field(&items, 0.1, 0.5, 0.0, 0.0, 0.0), 0.745));
        // running breathes around a third
        let run = track_field(&items, 0.5, 0.5, 1.0, 0.0, 0.0);
        assert!((0.3..=0.62).contains(&run));
        // to do is a dotted outline: inside is empty, its edge is not
        assert_eq!(track_field(&items, 0.9, 0.5, 0.0, 0.0, 0.0), 0.0);
        assert_eq!(track_field(&items, 0.9, 0.1, 0.0, 0.0, 0.0), 0.2);
        // an empty plan is one to-do item
        assert_eq!(track_field(&[], 0.5, 0.5, 0.0, 1.0, 0.0), 0.0);
        // the gap after an item is empty
        assert_eq!(track_field(&items, 0.28, 0.5, 0.0, 0.0, 0.0), 0.0);
    }

    #[test]
    fn the_sweep_and_the_pills() {
        // the band is brightest where the sweep is
        let at_band = sweep_field(-0.3, 0.0);
        assert!(close(at_band, 0.58));
        assert!(sweep_field(0.5, 0.0) < at_band);
        // the pill only lights its right end, breathing
        assert_eq!(pill_field(0.2, 0.5, 0.0), 0.0);
        assert!(close(pill_field(1.0, 0.0, 0.0), 0.44));
        // working, it sweeps across, never past three quarters
        let work = pill_work_field(0.8, 0.5, 1.2);
        assert!((0.0..=0.79).contains(&work));
        assert!(pill_work_field(1.0, 0.5, 0.0) > pill_work_field(0.1, 0.5, 0.0));
    }

    #[test]
    fn the_horizon() {
        // nothing at all at level zero
        assert_eq!(horizon_field(0.0, 0.5, 0.5, 0.0), 0.0);
        // the deepest at the bottom, the top fading out
        let bottom = horizon_field(0.6, 0.5, 0.9, 0.0);
        let top = horizon_field(0.6, 0.5, 0.0, 0.0);
        assert!(bottom > top);
        assert!((0.0..=0.97).contains(&bottom));
    }

    #[test]
    fn the_grid_and_the_cells() {
        assert_eq!(grid_of(390.0, 844.0, 4.0), (98.0, 211.0));
        // never smaller than two cells
        assert_eq!(grid_of(1.0, 1.0, 4.0), (2.0, 2.0));
        // a pixel of nothing doesn't divide by it
        assert_eq!(grid_of(10.0, 10.0, 0.0), (2.0, 2.0));
        let cell = shader_cell(10.0, 6.0, 390.0, 844.0, 4.0);
        assert_eq!((cell.x, cell.y), (2.0, 1.0));
        assert!(close(cell.u, 2.0 / 98.0));
        assert!(close(cell.v, 1.0 / 211.0));
    }

    #[test]
    fn the_tone_indexes_agree() {
        for y in 0..8 {
            for x in 0..8 {
                for f in [0.0, 0.13, 0.37, 0.5, 0.86, 1.0] {
                    let web = web_tone_index(f, 8, f64::from(x), f64::from(y));
                    let shader = shader_tone_index(f, 8, f64::from(x), f64::from(y));
                    assert_eq!(web, shader, "f={f} at {x},{y}");
                    assert!(web < 8);
                }
            }
        }
        // clamped at both ends
        assert_eq!(web_tone_index(-1.0, 4, 0.0, 0.0), 0);
        assert_eq!(web_tone_index(2.0, 4, 0.0, 0.0), 3);
        assert_eq!(web_tone_index(0.5, 1, 0.0, 0.0), 0);
    }

    #[test]
    fn the_uniforms() {
        let [r, g, b, a] = rgba_units("#ff8000");
        assert_eq!((r, g, b, a), (1.0, 128.0 / 255.0, 0.0, 1.0));
        // anything unreadable is black, never a panic
        assert_eq!(rgba_units("not a color"), [0.0, 0.0, 0.0, 1.0]);
        let palette = palette_uniform(&["#000000", "#ffffff"]);
        assert_eq!(palette.pal.len(), 32);
        assert_eq!(palette.last, 1);
        // padded with the last tone
        assert!(close(palette.pal[4], 1.0));
        assert!(close(palette.pal[31], 1.0));
        assert_eq!(palette_uniform(&[]).last, 0);
        let states = states_uniform(&[PlanState::Done, PlanState::Run, PlanState::Todo]);
        assert_eq!(states.len(), MAX_PLAN_ITEMS);
        assert_eq!(&states[..3], [2, 1, 0]);
        assert!(states[3..].iter().all(|state| *state == 0));
    }
}
