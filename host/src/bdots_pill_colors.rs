#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/core/pill-colors.ts`: the pill palette, hex
//! normalization and the per-pill colour preference. Only `botInsights` calls this.

use serde_json::{Map, Value, json};

/// Colours offered by the palette, in display order (PILL_PALETTE).
pub const PILL_PALETTE: [&str; 10] =
    ["#F5F6F8", "#F4505E", "#F29B38", "#FACC15", "#4ADE80", "#2DD4BF", "#38BDF8", "#818CF8", "#C084FC", "#E879F9"];

/// First palette colour, used when no better candidate exists.
pub const DEFAULT_PILL_COLOR: &str = "#F5F6F8";

/// `"#RRGGBB"` in upper case, or `None` for anything that is not six hex digits (normalizeHex).
pub fn normalize_hex(raw: Option<&str>) -> Option<String> {
    let trimmed = raw?.trim();
    let digits = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("#{}", digits.to_ascii_uppercase()))
}

/// A stored preference as pill ID → colour; invalid entries are dropped (parsePillColors).
pub fn parse_pill_colors(raw: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    if let Some(object) = raw.as_object() {
        for (id, value) in object {
            if id.is_empty() {
                continue;
            }
            if let Some(hex) = normalize_hex(value.as_str()) {
                out.insert(id.clone(), Value::String(hex));
            }
        }
    }
    out
}

/// A pill's colour: the user's choice when there is one, else the catalog's (pillColor).
pub fn pill_color(id: &str, catalog: &str, colors: &Value) -> String {
    parse_pill_colors(colors).get(id).and_then(Value::as_str).map_or_else(|| catalog.to_owned(), ToOwned::to_owned)
}

/// The preference after picking `hex`: a default or invalid pick clears the entry (withPillColor).
pub fn with_pill_color(colors: &Value, id: &str, hex: Option<&str>, catalog: &str) -> Map<String, Value> {
    let mut next = parse_pill_colors(colors);
    if let Some(picked) = normalize_hex(hex) {
        if Some(&picked) != normalize_hex(Some(catalog)).as_ref() {
            next.insert(id.to_owned(), Value::String(picked));
            return next;
        }
    }
    next.remove(id);
    next
}

/// Whether a raw value is a colour the preference could store.
pub fn is_valid_color(value: &Value) -> bool {
    normalize_hex(value.as_str()).is_some()
}

/// Whether a hex is one of the palette colours.
pub fn is_palette_color(hex: &str) -> bool {
    normalize_hex(Some(hex)).is_some_and(|normalized| PILL_PALETTE.contains(&normalized.as_str()))
}

/// Index of a palette colour, if it is one.
pub fn palette_index(hex: &str) -> Option<usize> {
    let normalized = normalize_hex(Some(hex))?;
    PILL_PALETTE.iter().position(|candidate| *candidate == normalized)
}

/// Number of colours the palette offers.
pub fn palette_count() -> usize {
    PILL_PALETTE.len()
}

/// A palette colour by index, wrapping around (used by the card's swatches).
pub fn palette_color(index: usize) -> &'static str {
    PILL_PALETTE.get(index % palette_count()).copied().unwrap_or(DEFAULT_PILL_COLOR)
}

/// The RGB channels of a hex colour.
pub fn rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let normalized = normalize_hex(Some(hex))?;
    let digits = normalized.trim_start_matches('#');
    let channel = |start: usize| u8::from_str_radix(&digits[start..start + 2], 16).ok();
    Some((channel(0)?, channel(2)?, channel(4)?))
}

/// Perceived brightness of a colour, from 0.0 (black) to 1.0 (white).
pub fn luminance(hex: &str) -> f64 {
    rgb(hex).map_or(0.0, |(r, g, b)| (f64::from(r) * 0.2126 + f64::from(g) * 0.7152 + f64::from(b) * 0.0722) / 255.0)
}

/// Whether a colour stays readable on the island's black background.
pub fn readable_on_dark(hex: &str) -> bool {
    luminance(hex) >= 0.35
}

/// Closest palette colour by squared RGB distance.
pub fn nearest_palette_color(hex: &str) -> &'static str {
    let Some(target) = rgb(hex) else {
        return DEFAULT_PILL_COLOR;
    };
    let distance = |candidate: &str| -> i64 {
        let Some((r, g, b)) = rgb(candidate) else {
            return i64::MAX;
        };
        let dr = i64::from(target.0) - i64::from(r);
        let dg = i64::from(target.1) - i64::from(g);
        let db = i64::from(target.2) - i64::from(b);
        dr * dr + dg * dg + db * db
    };
    PILL_PALETTE.iter().copied().min_by_key(|candidate| distance(candidate)).unwrap_or(DEFAULT_PILL_COLOR)
}

/// Number of pills with a stored colour.
pub fn color_count(colors: &Value) -> usize {
    parse_pill_colors(colors).len()
}

/// Whether a pill has a stored colour.
pub fn has_color(colors: &Value, id: &str) -> bool {
    parse_pill_colors(colors).contains_key(id)
}

/// Base colours with an overlay's valid entries applied on top.
pub fn merge_colors(base: &Value, overlay: &Value) -> Map<String, Value> {
    let mut next = parse_pill_colors(base);
    for (id, hex) in parse_pill_colors(overlay) {
        next.insert(id, hex);
    }
    next
}

/// The preference as a JSON object for the card.
pub fn colors_view(colors: &Value) -> Value {
    Value::Object(parse_pill_colors(colors))
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// One line describing a pill's colour (colorLine).
pub fn line(id: &str, catalog: &str, colors: &Value) -> String {
    format!("{id} · {}", pill_color(id, catalog, colors))
}

/// Summary rows for the card.
pub fn summary(colors: &Value, pills: usize) -> Vec<(&'static str, String)> {
    vec![
        ("palette", count_label(palette_count())),
        ("colored", count_label(color_count(colors))),
        ("pills", count_label(pills)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette() {
        assert_eq!(PILL_PALETTE.len(), 10);
        assert_eq!(palette_count(), 10);
        assert_eq!(DEFAULT_PILL_COLOR, "#F5F6F8");
        assert!(is_palette_color("#f5f6f8"));
        assert!(!is_palette_color("#123456"));
        assert_eq!(palette_index("#F4505E"), Some(1));
        assert_eq!(palette_index("#123456"), None);
        assert_eq!(palette_color(10), PILL_PALETTE[0]);
    }

    #[test]
    fn normalization_and_preference() {
        assert_eq!(normalize_hex(Some(" #f5f6f8 ")), Some("#F5F6F8".to_owned()));
        assert_eq!(normalize_hex(Some("F4505E")), Some("#F4505E".to_owned()));
        assert_eq!(normalize_hex(Some("#123")), None);
        assert_eq!(normalize_hex(Some("nope")), None);
        assert_eq!(normalize_hex(None), None);
        assert!(is_valid_color(json!("#ffffff")));
        assert!(!is_valid_color(json!(42)));
        let stored = json!({"mochi": "#f4505e", "bad": "oops", "": "#ffffff"});
        let parsed = parse_pill_colors(&stored);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed["mochi"], "#F4505E");
        assert_eq!(pill_color("mochi", "#FFFFFF", &stored), "#F4505E");
        assert_eq!(pill_color("other", "#FFFFFF", &stored), "#FFFFFF");
        assert_eq!(color_count(&stored), 1);
        assert!(has_color(&stored, "mochi"));
        assert!(!has_color(&stored, "other"));
    }

    #[test]
    fn edits() {
        let stored = json!({"mochi": "#f4505e"});
        let picked = with_pill_color(&stored, "mochi", " #38bdf8 ", "#FFFFFF");
        assert_eq!(picked["mochi"], "#38BDF8");
        let cleared = with_pill_color(&stored, "mochi", "#ffffff", "#FFFFFF");
        assert!(cleared.is_empty());
        let cleared = with_pill_color(&stored, "mochi", "nope", "#FFFFFF");
        assert!(cleared.is_empty());
        let merged = merge_colors(&stored, &json!({"new": "#4ade80"}));
        assert_eq!(merged.len(), 2);
        assert_eq!(colors_view(&stored)["mochi"], "#F4505E");
    }

    #[test]
    fn presentation() {
        assert_eq!(rgb("#F4505E"), Some((244, 80, 94)));
        assert_eq!(rgb("bad"), None);
        assert!(readable_on_dark("#F5F6F8"));
        assert!(!readable_on_dark("#000000"));
        assert!(PILL_PALETTE.contains(&nearest_palette_color("#000001")));
        assert_eq!(count_label(1500), "1.5K");
        assert!(line("mochi", "#FFFFFF", &json!({})).contains("mochi"));
        assert_eq!(summary(&json!({}), 3).len(), 3);
    }
}
