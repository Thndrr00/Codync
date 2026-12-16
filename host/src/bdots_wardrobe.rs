#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/mochi/wardrobe.ts`: outfit selections, seasonal
//! outfits and the wardrobe header. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Outfit selections in wardrobe order (OUTFIT_SELECTIONS).
pub const OUTFIT_SELECTIONS: [&str; 13] = [
    "auto",
    "none",
    "partyHat",
    "beanie",
    "crown",
    "sunglasses",
    "roundGlasses",
    "bow",
    "scarf",
    "witchHat",
    "pumpkin",
    "santaHat",
    "bunnyEars",
];

/// Default outfit selection (DEFAULT_OUTFIT).
pub const DEFAULT_OUTFIT: &str = "auto";

/// English labels of the selections (OUTFIT_KEYS).
pub const OUTFIT_LABELS: [(&str, &str); 13] = [
    ("auto", "Auto (seasons)"),
    ("none", "None"),
    ("partyHat", "Party hat"),
    ("beanie", "Beanie"),
    ("crown", "Crown"),
    ("sunglasses", "Sunglasses"),
    ("roundGlasses", "Round glasses"),
    ("bow", "Bow"),
    ("scarf", "Scarf"),
    ("witchHat", "Witch hat"),
    ("pumpkin", "Pumpkin"),
    ("santaHat", "Santa hat"),
    ("bunnyEars", "Bunny ears"),
];

/// Whether an outfit can actually be worn (not "auto").
pub fn is_outfit(selection: &str) -> bool {
    selection != "auto" && OUTFIT_SELECTIONS.contains(&selection)
}

/// A stored preference to a selection; unknown values mean "auto" (parseOutfit).
pub fn parse_outfit(raw: Option<&str>) -> &'static str {
    raw.filter(|value| OUTFIT_SELECTIONS.contains(value)).unwrap_or(DEFAULT_OUTFIT)
}

/// Easter Sunday of a year as (month, day), 1-based (easterDate).
pub fn easter_date(year: i64) -> (i64, i64) {
    let a = year % 19;
    let b = year / 100;
    let c = year % 100;
    let d = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - d - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    (month, day)
}

/// Days from a civil date, for calendar arithmetic.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let mp = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// Seasonal outfit for a date (seasonalOutfit).
pub fn seasonal_outfit(year: i64, month: i64, day: i64) -> &'static str {
    if (month == 12 && day == 31) || (month == 1 && day <= 2) {
        return "partyHat";
    }
    if month == 12 && day <= 26 {
        return "santaHat";
    }
    if month == 10 || (month == 11 && day == 1) {
        return "witchHat";
    }
    let (easter_month, easter_day) = easter_date(year);
    let delta = days_from_civil(year, month, day) - days_from_civil(year, easter_month, easter_day);
    if (-2..=1).contains(&delta) {
        return "bunnyEars";
    }
    if (month == 6 && day >= 21) || month == 7 || month == 8 {
        return "sunglasses";
    }
    "none"
}

/// "auto" to the season's outfit; anything else is worn as chosen (resolveOutfit).
pub fn resolve_outfit(selection: &str, year: i64, month: i64, day: i64) -> &'static str {
    if selection == "auto" {
        seasonal_outfit(year, month, day)
    } else {
        OUTFIT_SELECTIONS.iter().find(|candidate| **candidate == selection).copied().unwrap_or(DEFAULT_OUTFIT)
    }
}

/// Label of a selection.
pub fn outfit_label(selection: &str) -> &'static str {
    OUTFIT_LABELS.iter().find(|(id, _)| *id == selection).map_or(selection, |(_, label)| *label)
}

/// Text at the right of the wardrobe header (wardrobeHeader).
pub fn wardrobe_header(hovered: Option<&str>, selection: &str, year: i64, month: i64, day: i64) -> String {
    let season = outfit_label(seasonal_outfit(year, month, day));
    match hovered {
        Some("auto") => format!("Auto → follows the seasons (now: {season})"),
        Some(hovered) => outfit_label(hovered).to_owned(),
        None if selection == "auto" => format!("Auto → {season}"),
        None => outfit_label(selection).to_owned(),
    }
}

/// The cache key for a resolved outfit on a given day.
pub fn season_key(selection: &str, year: i64, month: i64, day: i64) -> String {
    format!("{selection}:{year}-{month:02}-{day:02}")
}

/// Outfit ids that can actually be worn.
pub fn wearable_outfits() -> Vec<&'static str> {
    OUTFIT_SELECTIONS.iter().copied().filter(|id| is_outfit(id)).collect()
}

/// Number of wearable outfits.
pub fn outfit_count() -> usize {
    wearable_outfits().len()
}

/// Whether a selection is the default.
pub fn is_default(selection: &str) -> bool {
    selection == DEFAULT_OUTFIT
}

/// Outfit id from a preference key.
pub fn from_preference(raw: Option<&str>) -> &'static str {
    parse_outfit(raw)
}

/// Preference key for an outfit selection.
pub fn preference_key() -> &'static str {
    "mochiOutfit"
}

/// Whether an outfit is seasonal (worn only through auto).
pub fn is_seasonal(selection: &str) -> bool {
    matches!(selection, "partyHat" | "santaHat" | "witchHat" | "bunnyEars" | "sunglasses")
}

/// One line describing a selection (outfitLine).
pub fn outfit_line(selection: &str) -> String {
    format!("{selection} · {}", outfit_label(selection))
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(selections: usize, outfits: usize, seasons: usize, auto: bool) -> Vec<(&'static str, String)> {
    vec![
        ("selections", count_label(selections)),
        ("outfits", count_label(outfits)),
        ("seasons", count_label(seasons)),
        ("auto", if auto { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selections() {
        assert_eq!(OUTFIT_SELECTIONS.len(), 13);
        assert_eq!(DEFAULT_OUTFIT, "auto");
        assert_eq!(OUTFIT_LABELS.len(), 13);
        assert!(!is_outfit("auto"));
        assert!(is_outfit("crown"));
        assert!(!is_outfit("topHat"));
        assert_eq!(parse_outfit(Some("crown")), "crown");
        assert_eq!(parse_outfit(Some("topHat")), "auto");
        assert_eq!(parse_outfit(None), "auto");
    }

    #[test]
    fn easter_and_seasons() {
        assert_eq!(easter_date(2026), (4, 5));
        assert_eq!(seasonal_outfit(2026, 1, 1), "partyHat");
        assert_eq!(seasonal_outfit(2026, 12, 31), "partyHat");
        assert_eq!(seasonal_outfit(2026, 12, 25), "santaHat");
        assert_eq!(seasonal_outfit(2026, 10, 15), "witchHat");
        assert_eq!(seasonal_outfit(2026, 7, 15), "sunglasses");
        assert_eq!(seasonal_outfit(2026, 3, 15), "none");
        assert_eq!(resolve_outfit("auto", 2026, 12, 25), "santaHat");
        assert_eq!(resolve_outfit("crown", 2026, 3, 15), "crown");
    }

    #[test]
    fn presentation() {
        assert_eq!(outfit_label("bow"), "Bow");
        assert!(wardrobe_header(None, "auto", 2026, 12, 25).contains("Santa hat"));
        assert!(wardrobe_header(Some("crown"), "auto", 2026, 3, 15).contains("Crown"));
        assert!(wardrobe_header(None, "bow", 2026, 3, 15).contains("Bow"));
        assert_eq!(season_key("auto", 2026, 12, 25), "auto:2026-12-25");
        assert!(outfit_line("crown").contains("Crown"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(13, 12, 6, true).len(), 4);
    }
}
