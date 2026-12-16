#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/hub/hero.ts`: the theme palette, the Mochi cast
//! and the hero band's CSS variables. Colour parsing comes from `bdots_pill_colors`. Only
//! `botInsights` calls this.

use serde_json::{Value, json};

/// Theme pages with their colour and cast (`size@phase;...`), in THEMES order.
pub const THEMES: [(&str, &str, &str); 19] = [
    ("dictation", "#FB923C", "66@0.2;52@0.65;44@0.95"),
    ("notes", "#3B9EFF", "58@0.1;50@0.5;46@0.9"),
    ("insights", "#34D399", "62@0.3;48@0.75;40@1"),
    ("dictionary", "#A78BFA", "60@0.2;48@0.8"),
    ("snippets", "#F7B32B", "56@0.15;46@0.6;40@0.95"),
    ("styles", "#F472B6", "60@0.25;48@0.7;42@1"),
    ("flowsettings", "#8E939C", "56@0.3;46@0.95"),
    ("general", "#8E939C", "60@0.4;46@0.85"),
    ("pills", "#F5A524", "44@0.05;44@0.3;44@0.55;44@0.8;44@1"),
    ("agents", "#3B9EFF", "56@0.1;50@0.5;50@0.9"),
    ("chat", "#E07950", "58@0.3;48@0.85"),
    ("integrations", "#7C5CFF", "54@0.15;46@0.55;42@0.95"),
    ("phone", "#3DDC84", "56@0.25;46@0.8"),
    ("voice", "#F97316", "60@0.3;48@0.85"),
    ("shortcuts", "#6366F1", "56@0.2;46@0.8"),
    ("mailOverview", "#2F8CFF", "58@0.2;46@0.7;40@1"),
    ("mailRules", "#34D399", "56@0.3;46@0.85"),
    ("mailBanned", "#FF453A", "54@0.25;44@0.8"),
    ("mailVIP", "#F5A524", "60@0.3;46@0.85"),
];

/// Page used when a theme is missing.
pub const DEFAULT_THEME: &str = "general";

/// Hero CSS variables and their opacity (line, glow, tint).
pub const HERO_ALPHAS: [(&str, f64); 3] = [("--hero-line", 0.16), ("--hero-glow", 0.3), ("--hero-tint", 0.1)];

/// A theme's entry, falling back to `general` (THEMES[page] ?? THEMES.general).
pub fn theme_for(page: &str) -> &'static str {
    THEMES.iter().find(|(name, _, _)| *name == page).map_or(DEFAULT_THEME, |(name, _, _)| *name)
}

/// A theme's accent colour.
pub fn theme_color(page: &str) -> &'static str {
    let resolved = theme_for(page);
    THEMES.iter().find(|(name, _, _)| *name == resolved).map_or(THEMES[7].1, |(_, color, _)| *color)
}

/// Whether a page has its own theme.
pub fn has_theme(page: &str) -> bool {
    THEMES.iter().any(|(name, _, _)| *name == page)
}

/// Number of themes.
pub fn theme_count() -> usize {
    THEMES.len()
}

/// A theme's cast specification.
pub fn cast_spec(page: &str) -> &'static str {
    let resolved = theme_for(page);
    THEMES.iter().find(|(name, _, _)| *name == resolved).map_or("", |(_, _, cast)| *cast)
}

/// Sizes of a theme's Mochis.
pub fn cast_sizes(page: &str) -> Vec<f64> {
    cast_spec(page).split(';').filter_map(|spec| spec.split('@').next()).filter_map(|size| size.parse().ok()).collect()
}

/// Horizontal phases of a theme's Mochis.
pub fn cast_phases(page: &str) -> Vec<f64> {
    cast_spec(page)
        .split(';')
        .filter_map(|spec| spec.split('@').nth(1))
        .filter_map(|phase| phase.parse().ok())
        .collect()
}

/// Number of Mochis in a theme's cast.
pub fn cast_count(page: &str) -> usize {
    cast_sizes(page).len()
}

/// A colour as an `rgba(...)` CSS value.
pub fn rgba(hex: &str, alpha: f64) -> String {
    match crate::bdots_pill_colors::rgb(hex) {
        Some((r, g, b)) => format!("rgba({r}, {g}, {b}, {alpha})"),
        None => format!("rgba(0, 0, 0, {alpha})"),
    }
}

/// CSS variables set on the hero band.
pub fn hero_styles(page: &str) -> Value {
    let color = theme_color(page);
    let mut styles = json!({});
    if let Some(object) = styles.as_object_mut() {
        for (name, alpha) in HERO_ALPHAS {
            object.insert((*name).to_owned(), Value::String(rgba(color, alpha)));
        }
    }
    styles
}

/// Class of the hero band.
pub fn hero_class(compact: bool) -> &'static str {
    if compact { "hub-hero compact" } else { "hub-hero" }
}

/// Text of the hero band: the subtitle follows the title.
pub fn hero_label(title: &str, subtitle: &str) -> String {
    if subtitle.is_empty() { title.to_owned() } else { format!("{title} · {subtitle}") }
}

/// Outfit of the first Mochi of a theme.
pub fn first_outfit(page: &str) -> &'static str {
    match theme_for(page) {
        "notes" | "dictionary" | "voice" | "mailRules" => "roundGlasses",
        "insights" | "mailVIP" => "crown",
        "styles" | "shortcuts" | "mailBanned" => "sunglasses",
        "general" | "phone" => "scarf",
        _ => "",
    }
}

/// Whether a cast member roams around the band.
pub fn roams(page: &str, index: usize) -> bool {
    !matches!((theme_for(page), index), ("flowsettings", 1) | ("agents", 0 | 1) | ("chat", 0) | ("mailBanned", 1))
}

/// State of a cast member.
pub fn theme_state(page: &str, index: usize) -> &'static str {
    match (theme_for(page), index) {
        ("agents", 0) | ("mailOverview", 0) => "working",
        ("agents", 1) | ("chat", 0) => "thinking",
        ("flowsettings", 1) | ("mailBanned", 1) => "sleeping",
        _ => "idle",
    }
}

/// Number of cast members that can be drawn with `live` Mochis available.
pub fn visible_cast(page: &str, live: usize) -> usize {
    cast_count(page).min(live)
}

/// Draw size of a Mochi relative to the canvas width.
pub fn scale_for_mochi(size: f64, canvas_width: f64) -> f64 {
    if canvas_width <= 0.0 { 0.0 } else { size / canvas_width }
}

/// One line describing a theme (heroLine).
pub fn theme_line(page: &str) -> String {
    format!("{} · {} · {}", theme_for(page), theme_color(page), cast_count(page))
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(page: &str, live: usize) -> Vec<(&'static str, String)> {
    vec![
        ("themes", count_label(theme_count())),
        ("cast", count_label(cast_count(page))),
        ("visible", count_label(visible_cast(page, live))),
        ("color", theme_color(page).to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn themes() {
        assert_eq!(THEMES.len(), 19);
        assert_eq!(theme_count(), 19);
        assert_eq!(DEFAULT_THEME, "general");
        assert_eq!(theme_for("dictation"), "dictation");
        assert_eq!(theme_for("unknown"), "general");
        assert!(has_theme("mailVIP"));
        assert!(!has_theme("unknown"));
        assert_eq!(theme_color("dictation"), "#FB923C");
        assert_eq!(theme_color("unknown"), "#8E939C");
        assert_eq!(theme_line("notes"), "notes · #3B9EFF · 3");
        assert_eq!(count_label(1500), "1.5K");
    }

    #[test]
    fn casts() {
        assert_eq!(cast_spec("dictation"), "66@0.2;52@0.65;44@0.95");
        assert_eq!(cast_count("dictation"), 3);
        assert_eq!(cast_sizes("dictation"), [66.0, 52.0, 44.0]);
        assert_eq!(cast_phases("dictation")[0], 0.2);
        assert_eq!(cast_count("pills"), 5);
        assert_eq!(visible_cast("pills", 2), 2);
        assert_eq!(visible_cast("pills", 9), 5);
        assert!((scale_for_mochi(44.0, 220.0) - 0.2).abs() < 0.001);
        assert_eq!(scale_for_mochi(44.0, 0.0), 0.0);
    }

    #[test]
    fn presentation() {
        assert_eq!(rgba("#FB923C", 0.16), "rgba(251, 146, 60, 0.16)");
        assert_eq!(rgba("bad", 0.5), "rgba(0, 0, 0, 0.5)");
        let styles = hero_styles("dictation");
        assert_eq!(styles.as_object().map_or(0, |o| o.len()), 3);
        assert_eq!(hero_class(false), "hub-hero");
        assert_eq!(hero_class(true), "hub-hero compact");
        assert_eq!(hero_label("Notes", ""), "Notes");
        assert_eq!(hero_label("Notes", "Your notes"), "Notes · Your notes");
        assert_eq!(first_outfit("insights"), "crown");
        assert!(first_outfit("chat").is_empty());
        assert!(!roams("agents", 0));
        assert!(roams("agents", 2));
        assert_eq!(theme_state("chat", 0), "thinking");
        assert_eq!(theme_state("unknown", 0), "idle");
        assert_eq!(summary("dictation", 2).len(), 4);
    }
}
