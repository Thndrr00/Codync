#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/recap/share.ts`: the weekly recap image canvas,
//! its palette and the text-fitting arithmetic. Only `botInsights` calls this.

use serde_json::Value;

/// Width of the share image (SHARE_W).
pub const SHARE_W: u64 = 1080;

/// Height of the share image (SHARE_H).
pub const SHARE_H: u64 = 1920;

/// Main text colour (INK).
pub const INK: &str = "#F1F2F4";

/// Secondary text colour (DIM).
pub const DIM: &str = "#8E939C";

/// Accent colour (INDIGO_TEXT).
pub const INDIGO_TEXT: &str = "#818CF8";

/// Height of a stat badge (BADGE_H).
pub const BADGE_H: f64 = 66.0;

/// Gap between stat badges (BADGE_GAP).
pub const BADGE_GAP: f64 = 16.0;

/// Body font stack (FONT).
pub const FONT_FAMILY: &str =
    "system-ui, \"Segoe UI Variable Display\", \"Segoe UI\", \"Cantarell\", \"Ubuntu\", sans-serif";

/// Monospace font stack (MONO).
pub const MONO_FAMILY: &str = "\"Cascadia Mono\", \"Consolas\", \"DejaVu Sans Mono\", ui-monospace, monospace";

/// CSS font shorthand for a weight and size.
pub fn font_string(weight: u64, size: u64, mono: bool) -> String {
    let family = if mono { MONO_FAMILY } else { FONT_FAMILY };
    format!("{weight} {size}px {family}")
}

/// Whether a script joins or stacks letters and must be drawn whole (JOINED_SCRIPT).
pub fn is_joined_script(text: &str) -> bool {
    text.chars().any(|character| {
        let code = u32::from(character);
        (0x0590..=0x08FF).contains(&code)
            || (0x0900..=0x0DFF).contains(&code)
            || (0x3000..=0x9FFF).contains(&code)
            || (0xAC00..=0xD7AF).contains(&code)
            || (0xFB1D..=0xFEFF).contains(&code)
    })
}

/// Approximate width of one glyph at a font size; CJK glyphs are full width.
pub fn glyph_width(size: f64, character: char) -> f64 {
    let code = u32::from(character);
    if (0x3000..=0x9FFF).contains(&code) || (0xAC00..=0xD7AF).contains(&code) { size } else { size * 0.55 }
}

/// Width of text with letter spacing.
pub fn text_width(text: &str, size: f64, spacing: f64) -> f64 {
    let mut width = 0.0;
    let mut count = 0;
    for character in text.chars() {
        width += glyph_width(size, character);
        count += 1;
    }
    width + spacing * (count.saturating_sub(1)) as f64
}

/// Font size reduced until text fits `max_w` (fitFont / shrinkToFit).
pub fn fit_font_size(text: &str, size: u64, max_w: f64, min_scale: f64, spacing: f64, step: u64) -> u64 {
    if !max_w.is_finite() {
        return size;
    }
    let mut current = size;
    while text_width(text, current as f64, spacing) > max_w && current as f64 > size as f64 * min_scale {
        current = current.saturating_sub(step);
    }
    current
}

/// Width of spaced text, including its letter spacing (spaced).
pub fn spaced_width(text: &str, size: f64, spacing: f64) -> f64 {
    text_width(text, size, if is_joined_script(text) { 0.0 } else { spacing })
}

/// Left edge of a block centred on `cx`.
pub fn centered_start(cx: f64, width: f64) -> f64 {
    cx - width / 2.0
}

/// Text shortened with an ellipsis until it fits (ellipsize).
pub fn ellipsize(text: &str, max_w: f64, size: f64) -> String {
    if text_width(text, size, 0.0) <= max_w {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while chars.len() > 1 && text_width(&format!("{}…", chars.iter().collect::<String>()), size, 0.0) > max_w {
        chars.pop();
    }
    format!("{}…", chars.iter().collect::<String>())
}

/// X position of a badge's label.
pub fn badge_label_x(left: f64) -> f64 {
    left + 32.0
}

/// X position of a badge's right-aligned value.
pub fn badge_value_x(left: f64, width: f64) -> f64 {
    left + width - 32.0
}

/// Vertical middle of a badge.
pub fn badge_mid(top: f64) -> f64 {
    top + BADGE_H / 2.0
}

/// Room left for a badge's value after its label.
pub fn badge_value_width(width: f64, label_width: f64) -> f64 {
    (width - 64.0 - label_width - 16.0).max(0.0)
}

/// Top edges of `count` badges in a column.
pub fn badge_tops(start: f64, count: usize) -> Vec<f64> {
    let step = BADGE_H + BADGE_GAP;
    (0..count).map(|index| start + index as f64 * step).collect()
}

/// Headline of a share card, reusing the recap formatters.
pub fn share_line(week_start: &str, week_end: &str, turns: u64, minutes: i64) -> String {
    format!(
        "{} · {} · {}",
        crate::bdots_recap::week_range_label(week_start, week_end),
        crate::bdots_recap::format_count(turns),
        crate::bdots_recap::format_duration(minutes)
    )
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(badges: usize, joined: bool, width: u64, height: u64) -> Vec<(&'static str, String)> {
    vec![
        ("badges", count_label(badges)),
        ("canvas", format!("{width}×{height}")),
        ("script", if joined { "joined" } else { "spaced" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_and_palette() {
        assert_eq!(SHARE_W, 1080);
        assert_eq!(SHARE_H, 1920);
        assert_eq!(INK, "#F1F2F4");
        assert_eq!(DIM, "#8E939C");
        assert_eq!(INDIGO_TEXT, "#818CF8");
        assert_eq!(BADGE_H, 66.0);
        assert_eq!(BADGE_GAP, 16.0);
        assert!(font_string(600, 24, false).contains("24px"));
        assert!(font_string(400, 20, true).contains("Cascadia Mono"));
    }

    #[test]
    fn scripts_and_widths() {
        assert!(is_joined_script("مرحبا"));
        assert!(is_joined_script("你好"));
        assert!(!is_joined_script("Hello"));
        assert_eq!(glyph_width(20.0, '你'), 20.0);
        assert_eq!(glyph_width(20.0, 'a'), 11.0);
        assert_eq!(text_width("ab", 20.0, 4.0), 26.0);
        assert_eq!(spaced_width("abc", 20.0, 4.0), 41.0);
        assert_eq!(centered_start(100.0, 40.0), 80.0);
    }

    #[test]
    fn fitting() {
        assert_eq!(fit_font_size("abc", 24, 1000.0, 0.6, 0.0, 2), 24);
        let small = fit_font_size("abcdefgh", 24, 20.0, 0.5, 0.0, 2);
        assert!(small < 24);
        assert!(small >= 12);
        assert_eq!(fit_font_size("abc", 24, f64::INFINITY, 0.6, 0.0, 2), 24);
        assert_eq!(ellipsize("abc", 100.0, 20.0), "abc");
        assert!(ellipsize("abcdefgh", 40.0, 20.0).ends_with('…'));
    }

    #[test]
    fn badges_and_presentation() {
        assert_eq!(badge_label_x(10.0), 42.0);
        assert_eq!(badge_value_x(10.0, 100.0), 78.0);
        assert_eq!(badge_mid(20.0), 53.0);
        assert_eq!(badge_value_width(200.0, 40.0), 80.0);
        assert_eq!(badge_tops(10.0, 3), [10.0, 92.0, 174.0]);
        assert!(share_line("2026-11-23", "2026-11-29", 12, 90).contains("·"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(4, false, SHARE_W, SHARE_H).len(), 3);
    }
}
