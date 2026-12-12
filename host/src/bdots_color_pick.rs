#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/agents/color-pick.ts` (Apache 2.0): the custom
//! color sheet's math — the color under the finger and the two-tone tile it makes. The same steps as the agents' engine
//! (`hsvToHex`, the custom color's gradient), rounded where it rounds, so the tile drawn during a drag is the one the
//! color gets once chosen.
//!
//! The bottom of a tile holds its lightness where white eyes still read over it; the top is lighter, capped and
//! darkened until both it and the middle of the tile stay readable. Only `botInsights` uses this.
//!
//! `bdots_avatar` takes WCAG's relative luminance; `bdots_connector_gallery` mixes two hex colors.

use serde_json::{Value, json};

/// How much the lightness moves while a tile's tone is darkened.
pub const TILE_STEP: f64 = 0.01;

/// The bottom's lightness never goes below this.
pub const TILE_BOTTOM_MIN: f64 = 0.28;

/// The bottom's lightness never goes above this.
pub const TILE_BOTTOM_MAX: f64 = 0.55;

/// The bottom stops darkening here.
pub const TILE_BOTTOM_FLOOR: f64 = 0.2;

/// White eyes still read over a bottom below this luminance.
pub const TILE_EYES: f64 = 0.28;

/// The top's lightness never goes above this.
pub const TILE_TOP_CAP: f64 = 0.78;

/// How much lighter the top starts above the bottom.
pub const TILE_TOP_ABOVE: f64 = 0.26;

/// The top is darkened while its luminance is above this.
pub const TILE_TOP_LUMINANCE: f64 = 0.59;

/// The middle of the tile is darkened while its luminance is above this.
pub const TILE_MID_LUMINANCE: f64 = 0.405;

/// A color's red, green and blue, 0 to 255.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rgb {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}

/// A color as hue (0 to 360), saturation and value (0 to 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hsv {
    pub h: f64,
    pub s: f64,
    pub v: f64,
}

/// A color as hue (0 to 360), saturation and lightness (0 to 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hsl {
    pub h: f64,
    pub s: f64,
    pub l: f64,
}

/// The two tones of a tile, as six-digit hex.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tones {
    pub top: String,
    pub bottom: String,
}

/// Hue, saturation and value to its channels, rounded as the engine rounds them.
pub fn hsv_rgb(h: f64, s: f64, v: f64) -> Rgb {
    let k5 = (5.0 + h / 60.0) % 6.0;
    let k3 = (3.0 + h / 60.0) % 6.0;
    let k1 = (1.0 + h / 60.0) % 6.0;
    let channel = |k: f64| ((v - v * s * 0.0_f64.max(k.min(4.0 - k).min(1.0))) * 255.0).round();
    Rgb { r: channel(k5), g: channel(k3), b: channel(k1) }
}

/// `#rrggbb` of a color's channels.
pub fn rgb_hex(color: Rgb) -> String {
    let channel = |value: f64| value.round().clamp(0.0, 255.0) as u32;
    format!("#{:02x}{:02x}{:02x}", channel(color.r), channel(color.g), channel(color.b))
}

/// A `#rrggbb` (or `rrggbb`) color's channels; none when it isn't one.
pub fn hex_rgb(hex: &str) -> Option<Rgb> {
    let digits = hex.strip_prefix('#').unwrap_or(hex);
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |start: usize| u8::from_str_radix(&digits[start..start + 2], 16).ok().map(f64::from);
    Some(Rgb { r: channel(0)?, g: channel(2)?, b: channel(4)? })
}

/// Channels to hue, saturation and value, as the engine's `hexToHsv`.
pub fn rgb_hsv(color: Rgb) -> Hsv {
    let (r, g, b) = (color.r / 255.0, color.g / 255.0, color.b / 255.0);
    let max = r.max(g).max(b);
    let delta = max - r.min(g).min(b);
    let mut h = 0.0;
    if delta != 0.0 {
        h = if max == r {
            ((g - b) / delta) % 6.0
        } else if max == g {
            (b - r) / delta + 2.0
        } else {
            (r - g) / delta + 4.0
        };
    }
    Hsv { h: (h * 60.0 + 360.0) % 360.0, s: if max != 0.0 { delta / max } else { 0.0 }, v: max }
}

/// Channels to hue, saturation and lightness, as the engine's `hexToHsl`.
pub fn rgb_hsl(color: Rgb) -> Hsl {
    let hsv = rgb_hsv(color);
    let l = hsv.v * (1.0 - hsv.s / 2.0);
    Hsl { h: hsv.h, s: if l == 0.0 || l == 1.0 { 0.0 } else { (hsv.v - l) / l.min(1.0 - l) }, l }
}

/// Hue, saturation and lightness to its channels, as the engine's `hslToHex`.
pub fn hsl_rgb(h: f64, s: f64, l: f64) -> Rgb {
    let v = l + s * l.min(1.0 - l);
    hsv_rgb(h, if v != 0.0 { 2.0 * (1.0 - l / v) } else { 0.0 }, v)
}

/// `a` toward `b` by `k` (0 to 1), rounded per channel.
pub fn mix(a: Rgb, b: Rgb, k: f64) -> Rgb {
    hex_rgb(&crate::bdots_connector_gallery::mix_hex(&rgb_hex(a), &rgb_hex(b), k)).unwrap_or(a)
}

/// WCAG relative luminance (0 black to 1 white).
pub fn luminance(color: Rgb) -> f64 {
    crate::bdots_avatar::luminance(&rgb_hex(color))
}

/// WCAG relative luminance of a hue, saturation and value.
pub fn relative_luminance(h: f64, s: f64, v: f64) -> f64 {
    luminance(hsv_rgb(h, s, v))
}

/// The tile a picked color makes: the top lighter and capped, the bottom held where eyes still read.
pub fn tile_of(h: f64, s: f64, v: f64) -> Tones {
    let picked = rgb_hsl(hsv_rgb(h, s, v));
    let mut l = picked.l.clamp(TILE_BOTTOM_MIN, TILE_BOTTOM_MAX);
    let mut bottom = hsl_rgb(picked.h, picked.s, l);
    while luminance(bottom) > TILE_EYES && l > TILE_BOTTOM_FLOOR {
        l -= TILE_STEP;
        bottom = hsl_rgb(picked.h, picked.s, l);
    }
    let mut top_lightness = (l + TILE_TOP_ABOVE).min(TILE_TOP_CAP);
    let mut top = hsl_rgb(picked.h, picked.s, top_lightness);
    while (luminance(top) > TILE_TOP_LUMINANCE || luminance(mix(bottom, top, 0.5)) > TILE_MID_LUMINANCE)
        && top_lightness > l
    {
        top_lightness -= TILE_STEP;
        top = hsl_rgb(picked.h, picked.s, top_lightness);
    }
    Tones { top: rgb_hex(top), bottom: rgb_hex(bottom) }
}

/// The state the card reads.
pub fn view() -> Value {
    let red = hsv_rgb(0.0, 1.0, 1.0);
    let green = hsv_rgb(120.0, 1.0, 1.0);
    let blue = hsv_rgb(240.0, 1.0, 1.0);
    let red_tile = tile_of(0.0, 1.0, 1.0);
    let blue_tile = tile_of(240.0, 0.7, 0.9);
    let white_tile = tile_of(0.0, 0.0, 1.0);
    let gray = Rgb { r: 128.0, g: 128.0, b: 128.0 };
    json!({
        "headline": format!("{} · {}", red_tile.top, red_tile.bottom),
        "tone": "accent",
        "icon": "paintpalette",
        "colors": {
            "red": { "hex": rgb_hex(red), "hsv": hsv_json(rgb_hsv(red)), "hsl": hsl_json(rgb_hsl(red)) },
            "green": { "hex": rgb_hex(green), "hsv": hsv_json(rgb_hsv(green)) },
            "blue": { "hex": rgb_hex(blue), "hsv": hsv_json(rgb_hsv(blue)) },
            "gray": { "hex": rgb_hex(gray), "hsv": hsv_json(rgb_hsv(gray)), "luminance": luminance(gray) },
        },
        "parsed": {
            "sharp": hex_rgb("#c2c2c2").map(|color| rgb_hex(color)),
            "bare": hex_rgb("ff8585").map(|color| rgb_hex(color)),
            "bad": hex_rgb("nope").map(|color| rgb_hex(color)),
        },
        "mix": {
            "half": rgb_hex(mix(Rgb { r: 0.0, g: 0.0, b: 0.0 }, Rgb { r: 255.0, g: 255.0, b: 255.0 }, 0.5)),
            "quarter": rgb_hex(mix(red, blue, 0.25)),
        },
        "luminance": {
            "white": luminance(Rgb { r: 255.0, g: 255.0, b: 255.0 }),
            "black": luminance(Rgb { r: 0.0, g: 0.0, b: 0.0 }),
            "red": relative_luminance(0.0, 1.0, 1.0),
        },
        "tiles": {
            "red": tones_json(&red_tile),
            "blue": tones_json(&blue_tile),
            "white": tones_json(&white_tile),
            "redReadable": luminance(hex_rgb(&red_tile.bottom).unwrap_or_default()) <= TILE_EYES + 1e-9,
            "whiteReadable": luminance(hex_rgb(&white_tile.bottom).unwrap_or_default()) <= TILE_EYES + 1e-9,
        },
        "roundTrip": {
            "red": rgb_hex(hsl_rgb(rgb_hsl(red).h, rgb_hsl(red).s, rgb_hsl(red).l)),
            "green": rgb_hex(hsl_rgb(rgb_hsl(green).h, rgb_hsl(green).s, rgb_hsl(green).l)),
        },
        "steps": { "bottom": TILE_BOTTOM_MIN, "top": TILE_TOP_CAP, "step": TILE_STEP },
        "line": format!("{} · {} · {}", rgb_hex(red), rgb_hex(green), rgb_hex(blue)),
        "summary": [
            { "key": "colors", "value": "3" },
            { "key": "tiles", "value": "3" },
            { "key": "top", "value": red_tile.top },
        ],
    })
}

/// A hue, saturation and value for the card.
fn hsv_json(color: Hsv) -> Value {
    json!({ "h": color.h, "s": color.s, "v": color.v })
}

/// A hue, saturation and lightness for the card.
fn hsl_json(color: Hsl) -> Value {
    json!({ "h": color.h, "s": color.s, "l": color.l })
}

/// A tile for the card.
fn tones_json(tones: &Tones) -> Value {
    json!({ "top": tones.top, "bottom": tones.bottom })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-6
    }

    #[test]
    fn the_primaries() {
        assert_eq!(hsv_rgb(0.0, 1.0, 1.0), Rgb { r: 255.0, g: 0.0, b: 0.0 });
        assert_eq!(hsv_rgb(120.0, 1.0, 1.0), Rgb { r: 0.0, g: 255.0, b: 0.0 });
        assert_eq!(hsv_rgb(240.0, 1.0, 1.0), Rgb { r: 0.0, g: 0.0, b: 255.0 });
        // a full turn is red again
        assert_eq!(hsv_rgb(360.0, 1.0, 1.0), Rgb { r: 255.0, g: 0.0, b: 0.0 });
        assert_eq!(rgb_hex(hsv_rgb(0.0, 1.0, 1.0)), "#ff0000");
        assert_eq!(rgb_hex(Rgb { r: 18.0, g: 52.0, b: 86.0 }), "#123456");
        // channels back to hue, saturation and value
        let red = rgb_hsv(Rgb { r: 255.0, g: 0.0, b: 0.0 });
        assert!(close(red.h, 0.0) && close(red.s, 1.0) && close(red.v, 1.0));
        assert!(close(rgb_hsv(Rgb { r: 0.0, g: 255.0, b: 0.0 }).h, 120.0));
        assert!(close(rgb_hsv(Rgb { r: 0.0, g: 0.0, b: 255.0 }).h, 240.0));
        let gray = rgb_hsv(Rgb { r: 128.0, g: 128.0, b: 128.0 });
        assert!(close(gray.s, 0.0) && close(gray.v, 128.0 / 255.0));
        // lightness, and back
        let hsl = rgb_hsl(Rgb { r: 255.0, g: 0.0, b: 0.0 });
        assert!(close(hsl.h, 0.0) && close(hsl.s, 1.0) && close(hsl.l, 0.5));
        assert_eq!(rgb_hex(hsl_rgb(hsl.h, hsl.s, hsl.l)), "#ff0000");
        assert_eq!(rgb_hex(hsl_rgb(120.0, 1.0, 0.5)), "#00ff00");
    }

    #[test]
    fn the_hex_and_the_mix() {
        assert_eq!(hex_rgb("#c2c2c2"), Some(Rgb { r: 194.0, g: 194.0, b: 194.0 }));
        assert_eq!(hex_rgb("ff8585"), Some(Rgb { r: 255.0, g: 133.0, b: 133.0 }));
        assert_eq!(hex_rgb("nope"), None);
        assert_eq!(hex_rgb("#12345"), None);
        assert_eq!(hex_rgb("#12345g"), None);
        // halves and quarters, as the engine rounds
        assert_eq!(rgb_hex(mix(Rgb { r: 0.0, g: 0.0, b: 0.0 }, Rgb { r: 255.0, g: 255.0, b: 255.0 }, 0.5)), "#808080");
        assert_eq!(rgb_hex(mix(Rgb { r: 255.0, g: 0.0, b: 0.0 }, Rgb { r: 0.0, g: 0.0, b: 255.0 }, 0.25)), "#bf0040");
    }

    #[test]
    fn the_luminance() {
        assert!(close(luminance(Rgb { r: 255.0, g: 255.0, b: 255.0 }), 1.0));
        assert!(close(luminance(Rgb { r: 0.0, g: 0.0, b: 0.0 }), 0.0));
        assert!((luminance(Rgb { r: 255.0, g: 0.0, b: 0.0 }) - 0.2126).abs() < 1e-3);
        assert!(close(relative_luminance(0.0, 0.0, 1.0), 1.0));
        assert!(relative_luminance(0.0, 1.0, 1.0) < relative_luminance(60.0, 1.0, 1.0));
    }

    #[test]
    fn the_tiles() {
        let red = tile_of(0.0, 1.0, 1.0);
        assert_eq!(red.bottom, "#ff0000");
        assert!(red.top.starts_with('#'));
        assert_eq!(red.top.len(), 7);
        // the top is lighter than the bottom
        assert!(luminance(hex_rgb(&red.top).unwrap()) > luminance(hex_rgb(&red.bottom).unwrap()));
        // white's eyes still read over the bottom
        let white = tile_of(0.0, 0.0, 1.0);
        assert!(luminance(hex_rgb(&white.bottom).unwrap()) <= TILE_EYES + 1e-9);
        assert!(luminance(hex_rgb(&white.top).unwrap()) <= TILE_TOP_LUMINANCE + 1e-9);
        // a dark blue keeps its hue and stays readable
        let blue = tile_of(240.0, 0.7, 0.9);
        let bottom = rgb_hsv(hex_rgb(&blue.bottom).unwrap());
        assert!((bottom.h - 240.0).abs() < 2.0);
        assert!(luminance(hex_rgb(&blue.bottom).unwrap()) <= TILE_EYES + 1e-9);
        assert!(luminance(hex_rgb(&blue.top).unwrap()) <= TILE_TOP_LUMINANCE + 1e-9);
        // the middle of the tile is checked too
        let mid = mix(hex_rgb(&blue.bottom).unwrap(), hex_rgb(&blue.top).unwrap(), 0.5);
        assert!(luminance(mid) <= TILE_MID_LUMINANCE + 1e-9);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["colors"]["red"]["hex"], "#ff0000");
        assert_eq!(state["colors"]["green"]["hex"], "#00ff00");
        assert_eq!(state["colors"]["blue"]["hex"], "#0000ff");
        assert_eq!(state["parsed"]["sharp"], "#c2c2c2");
        assert_eq!(state["parsed"]["bad"], null);
        assert_eq!(state["mix"]["half"], "#808080");
        assert_eq!(state["tiles"]["red"]["bottom"], "#ff0000");
        assert_eq!(state["tiles"]["redReadable"], true);
        assert_eq!(state["tiles"]["whiteReadable"], true);
        assert_eq!(state["roundTrip"]["red"], "#ff0000");
        assert_eq!(state["summary"][0]["key"], "colors");
    }
}
