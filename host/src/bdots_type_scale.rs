#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/ui/type-scale.ts` (Apache 2.0): the native type
//! scale of two systems — Apple's HIG styles on iOS and Material 3's roles on Android — and where each of the
//! app's text variants sits on them.
//!
//! Text uses the system font at the platform's own sizes. Android has no semibold, so semibold is medium there;
//! Material 3 also sets a tracking for each of its roles, which the iOS scale does not. The person's text size
//! stacks on the system's own, and a dense piece of chrome caps how far it grows. A count in the chrome is
//! semibold and keeps its line, and a mark beside words centres on the capitals, a hair above where the words
//! read. Only `botInsights` uses this.
//!
//! `bdots_appearance` scales the web's tokens; this is the phone's scale.

use serde_json::{Value, json};

/// The system font weights.
pub const WEIGHTS: [(&str, &str); 4] = [("regular", "400"), ("medium", "500"), ("semibold", "600"), ("bold", "700")];

/// The most a dense piece of chrome grows with the person's text size.
pub const CHROME_MAX_SCALE: f64 = 1.3;

/// The styles, in the order Apple lists them.
pub const STYLES: [&str; 11] = [
    "largeTitle",
    "title1",
    "title2",
    "title3",
    "headline",
    "body",
    "callout",
    "subhead",
    "footnote",
    "caption",
    "caption2",
];

/// The app's text variants.
pub const TEXT_VARIANTS: [&str; 14] = [
    "display",
    "display2",
    "title2",
    "title3",
    "title",
    "body",
    "callout",
    "subhead",
    "small",
    "footnote",
    "label",
    "caption",
    "cardTitle",
    "cardKind",
];

/// The two systems.
pub const OSES: [&str; 2] = ["ios", "android"];

/// iOS: Apple's styles at the default text size, as size, line and weight.
pub const IOS: [(&str, f64, f64, &str); 11] = [
    ("largeTitle", 34.0, 41.0, "400"),
    ("title1", 28.0, 34.0, "400"),
    ("title2", 22.0, 28.0, "400"),
    ("title3", 20.0, 25.0, "400"),
    ("headline", 17.0, 22.0, "600"),
    ("body", 17.0, 22.0, "400"),
    ("callout", 16.0, 21.0, "400"),
    ("subhead", 15.0, 20.0, "400"),
    ("footnote", 13.0, 18.0, "400"),
    ("caption", 12.0, 16.0, "400"),
    ("caption2", 11.0, 13.0, "400"),
];

/// Android: Material 3's roles, each style one of them, as size, line and weight.
pub const ANDROID: [(&str, f64, f64, &str); 11] = [
    ("largeTitle", 28.0, 36.0, "400"),
    ("title1", 28.0, 36.0, "400"),
    ("title2", 22.0, 28.0, "400"),
    ("title3", 22.0, 28.0, "400"),
    ("headline", 16.0, 24.0, "500"),
    ("body", 16.0, 24.0, "400"),
    ("callout", 16.0, 24.0, "400"),
    ("subhead", 14.0, 20.0, "400"),
    ("footnote", 12.0, 16.0, "400"),
    ("caption", 12.0, 16.0, "400"),
    ("caption2", 11.0, 16.0, "500"),
];

/// iOS: the style and weight each variant sits on (nothing means the style's own).
pub const IOS_VARIANTS: [(&str, &str, &str); 14] = [
    ("display", "largeTitle", "700"),
    ("display2", "title1", "700"),
    ("title2", "title2", "600"),
    ("title3", "title3", "600"),
    ("title", "headline", ""),
    ("body", "body", ""),
    ("callout", "callout", ""),
    ("subhead", "subhead", ""),
    ("small", "subhead", ""),
    ("footnote", "footnote", ""),
    ("label", "footnote", "600"),
    ("caption", "caption", ""),
    ("cardTitle", "subhead", "600"),
    ("cardKind", "footnote", "600"),
];

/// Android: the style and weight each variant sits on.
pub const ANDROID_VARIANTS: [(&str, &str, &str); 14] = [
    ("display", "largeTitle", ""),
    ("display2", "title1", ""),
    ("title2", "title2", ""),
    ("title3", "headline", ""),
    ("title", "headline", ""),
    ("body", "body", ""),
    ("callout", "callout", ""),
    ("subhead", "subhead", ""),
    ("small", "subhead", ""),
    ("footnote", "footnote", ""),
    ("label", "subhead", "500"),
    ("caption", "caption", ""),
    ("cardTitle", "subhead", "500"),
    ("cardKind", "footnote", "500"),
];

/// The person's text size, as a multiplier over the scale.
pub const APP_TEXT_SCALE: [(&str, f64); 5] =
    [("xs", 13.0 / 17.0), ("sm", 15.0 / 17.0), ("md", 1.0), ("lg", 19.0 / 17.0), ("xl", 21.0 / 17.0)];

/// One style's metrics.
#[derive(Clone, Debug, PartialEq)]
pub struct Metrics {
    pub size: f64,
    pub line: f64,
    pub weight: String,
    /// Material 3's tracking, in points; nothing on iOS.
    pub tracking: f64,
}

/// Whether a name is one of the systems.
pub fn is_os(os: &str) -> bool {
    OSES.contains(&os)
}

/// Whether a name is one of the styles.
pub fn is_style(style: &str) -> bool {
    STYLES.contains(&style)
}

/// Whether a name is one of the text variants.
pub fn is_variant(variant: &str) -> bool {
    TEXT_VARIANTS.contains(&variant)
}

/// A weight as the system sets it: Android has no semibold, so it is medium there.
pub fn weight_on(os: &str, weight: &str) -> &'static str {
    if os == "android" && weight == "600" {
        return "500";
    }
    WEIGHTS.iter().find(|(_, value)| *value == weight).map_or("400", |(_, value)| *value)
}

/// A weight however it is written: "600", "semibold", or nothing.
pub fn weight_of(written: &str) -> Option<&'static str> {
    match written {
        "400" | "normal" | "regular" => Some("400"),
        "500" | "medium" => Some("500"),
        "600" | "semibold" => Some("600"),
        "700" | "bold" => Some("700"),
        _ => None,
    }
}

/// Material 3's tracking for a size, set in regular or in medium and bold.
pub fn material_tracking(size: f64, weight: &str) -> f64 {
    let strong = weight != "400";
    if size == 16.0 {
        return if strong { 0.15 } else { 0.5 };
    }
    if size == 14.0 {
        return if strong { 0.1 } else { 0.25 };
    }
    if size == 12.0 {
        return if strong { 0.5 } else { 0.4 };
    }
    if size == 11.0 { 0.5 } else { 0.0 }
}

/// One style's metrics on a system, with another weight when asked.
pub fn style_metrics(os: &str, style: &str, weight: Option<&str>) -> Option<Metrics> {
    let table = if os == "android" { &ANDROID[..] } else { &IOS[..] };
    let entry = table.iter().find(|(known, _, _, _)| *known == style)?;
    let (size, line, base) = (entry.1, entry.2, entry.3);
    let weight = weight.and_then(weight_of).unwrap_or(base);
    let weight = weight_on(os, weight);
    let tracking = if os == "android" { material_tracking(size, weight) } else { 0.0 };
    Some(Metrics { size, line, weight: weight.to_owned(), tracking })
}

/// One text variant's metrics on a system.
pub fn variant_metrics(os: &str, variant: &str, weight: Option<&str>) -> Option<Metrics> {
    let table = if os == "android" { &ANDROID_VARIANTS[..] } else { &IOS_VARIANTS[..] };
    let entry = table.iter().find(|(known, _, _)| *known == variant)?;
    let (style, base) = (entry.1, entry.2);
    let weight = weight.or(if base.is_empty() { None } else { Some(base) });
    style_metrics(os, style, weight)
}

/// The person's text size, by its step.
pub fn app_text_scale(size: &str) -> f64 {
    APP_TEXT_SCALE.iter().find(|(known, _)| *known == size).map_or(1.0, |(_, scale)| *scale)
}

/// A size and its line at a multiplier, in whole points, the line keeping the style's own ratio.
pub fn scale_metrics(size: f64, line: f64, k: f64) -> (f64, f64) {
    if k == 1.0 || size <= 0.0 {
        return (size, line);
    }
    let scaled = (size * k).round();
    (scaled, (scaled * line / size).round())
}

/// A number in the chrome: semibold (medium on Android), its line a fifth over its size.
pub fn count_style(size: f64, weight: &str, os: &str) -> Metrics {
    Metrics {
        size,
        line: (size * 1.2).round(),
        weight: weight_on(os, weight_of(weight).unwrap_or("600")).to_owned(),
        tracking: 0.0,
    }
}

/// The height of a count's pill: half again its size.
pub fn count_badge_height(size: f64) -> f64 {
    (size * 1.55).round()
}

/// Where the eye reads a line of text, from the top of its line box.
pub fn reading_middle(size: f64, line: f64) -> f64 {
    line / 2.0 + 0.08 * size
}

/// Where a line's capitals' middle sits, from the top of its line box.
pub fn caps_middle(line: f64) -> f64 {
    line / 2.0
}

/// The box that sets a mark this tall on a line's reading middle, never above the line's top.
pub fn lead_box(line_height: f64, middle: f64, size: f64) -> (f64, f64) {
    let padding = (middle - size / 2.0).max(0.0);
    (padding, line_height.max(padding + size))
}

/// Summary rows for the card.
pub fn summary(os: &str, style: &str) -> Vec<(&'static str, String)> {
    let metrics = style_metrics(os, style, None);
    vec![
        ("os", os.to_owned()),
        ("style", style.to_owned()),
        ("size", metrics.as_ref().map_or(String::new(), |metrics| metrics.size.to_string())),
        ("line", metrics.as_ref().map_or(String::new(), |metrics| metrics.line.to_string())),
        ("chrome", format!("{CHROME_MAX_SCALE}")),
    ]
}

/// The state the card reads.
pub fn view(os: &str, style: &str, variant: &str) -> Value {
    let metrics = style_metrics(os, style, None);
    let variant_metrics = variant_metrics(os, variant, None);
    json!({
        "os": os,
        "style": style,
        "size": metrics.as_ref().map(|metrics| metrics.size),
        "lineHeight": metrics.as_ref().map(|metrics| metrics.line),
        "weight": metrics.as_ref().map(|metrics| metrics.weight.clone()),
        "tracking": metrics.as_ref().map(|metrics| metrics.tracking),
        "variant": variant,
        "variantSize": variant_metrics.as_ref().map(|metrics| metrics.size),
        "variantWeight": variant_metrics.as_ref().map(|metrics| metrics.weight.clone()),
        "line": metrics.as_ref().map(|metrics| format!("{} · {} / {}", os, metrics.size, metrics.line)),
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
        assert_eq!(WEIGHTS.len(), 4);
        assert_eq!(STYLES.len(), 11);
        assert_eq!(TEXT_VARIANTS.len(), 14);
        assert_eq!(OSES, ["ios", "android"]);
        assert_eq!(IOS.len(), 11);
        assert_eq!(ANDROID.len(), 11);
        assert_eq!(IOS_VARIANTS.len(), 14);
        assert_eq!(ANDROID_VARIANTS.len(), 14);
        assert_eq!(APP_TEXT_SCALE.len(), 5);
        assert!(close(CHROME_MAX_SCALE, 1.3));
    }

    #[test]
    fn the_names() {
        assert!(is_os("ios"));
        assert!(is_os("android"));
        assert!(!is_os("web"));
        assert!(is_style("largeTitle"));
        assert!(is_style("caption2"));
        assert!(!is_style("display"));
        assert!(is_variant("display"));
        assert!(is_variant("cardKind"));
        assert!(!is_variant("body2"));
    }

    #[test]
    fn the_weights() {
        assert_eq!(weight_on("ios", "600"), "600");
        // Android has no semibold
        assert_eq!(weight_on("android", "600"), "500");
        assert_eq!(weight_on("android", "700"), "700");
        assert_eq!(weight_on("ios", "nonsense"), "400");
        assert_eq!(weight_of("600"), Some("600"));
        assert_eq!(weight_of("semibold"), Some("600"));
        assert_eq!(weight_of("medium"), Some("500"));
        assert_eq!(weight_of("normal"), Some("400"));
        assert_eq!(weight_of("heavy"), None);
    }

    #[test]
    fn the_material_tracking() {
        // regular is roomier than medium at the same size
        assert!(close(material_tracking(16.0, "400"), 0.5));
        assert!(close(material_tracking(16.0, "500"), 0.15));
        assert!(close(material_tracking(14.0, "400"), 0.25));
        assert!(close(material_tracking(14.0, "500"), 0.1));
        assert!(close(material_tracking(12.0, "400"), 0.4));
        assert!(close(material_tracking(12.0, "500"), 0.5));
        assert!(close(material_tracking(11.0, "400"), 0.5));
        // titles have none
        assert!(close(material_tracking(22.0, "400"), 0.0));
    }

    #[test]
    fn the_ios_styles() {
        let body = style_metrics("ios", "body", None).unwrap();
        assert_eq!((body.size, body.line), (17.0, 22.0));
        assert_eq!(body.weight, "400");
        assert!(close(body.tracking, 0.0));
        let headline = style_metrics("ios", "headline", None).unwrap();
        assert_eq!(headline.weight, "600");
        // another weight replaces the style's own
        let bold = style_metrics("ios", "body", Some("bold")).unwrap();
        assert_eq!(bold.weight, "700");
        assert_eq!((bold.size, bold.line), (17.0, 22.0));
        assert!(style_metrics("ios", "nowhere", None).is_none());
    }

    #[test]
    fn the_android_roles() {
        let body = style_metrics("android", "body", None).unwrap();
        assert_eq!((body.size, body.line), (16.0, 24.0));
        assert!(close(body.tracking, 0.5));
        // headline is medium there, with its tighter tracking
        let headline = style_metrics("android", "headline", None).unwrap();
        assert_eq!(headline.weight, "500");
        assert!(close(headline.tracking, 0.15));
        // a semibold asked on Android is medium
        let semibold = style_metrics("android", "body", Some("600")).unwrap();
        assert_eq!(semibold.weight, "500");
        // the big titles share a role
        assert_eq!(style_metrics("android", "title1", None).unwrap().size, 28.0);
    }

    #[test]
    fn the_variants() {
        // a label on iOS is footnote semibold
        let label = variant_metrics("ios", "label", None).unwrap();
        assert_eq!((label.size, label.line, label.weight.as_str()), (13.0, 18.0, "600"));
        // on Android it is subhead medium
        let label = variant_metrics("android", "label", None).unwrap();
        assert_eq!((label.size, label.line, label.weight.as_str()), (14.0, 20.0, "500"));
        assert!(close(label.tracking, 0.1));
        // a card's title is a subhead in semibold on iOS
        let card = variant_metrics("ios", "cardTitle", None).unwrap();
        assert_eq!((card.size, card.weight.as_str()), (15.0, "600"));
        // a weight over the variant wins
        let heavy = variant_metrics("ios", "body", Some("700")).unwrap();
        assert_eq!(heavy.weight, "700");
        assert!(variant_metrics("ios", "nowhere", None).is_none());
    }

    #[test]
    fn the_persons_text_size() {
        assert!(close(app_text_scale("md"), 1.0));
        assert!(close(app_text_scale("xs"), 13.0 / 17.0));
        assert!(close(app_text_scale("xl"), 21.0 / 17.0));
        // an unknown step changes nothing
        assert!(close(app_text_scale("huge"), 1.0));
        // a size and its line keep the ratio
        assert_eq!(scale_metrics(17.0, 22.0, 1.0), (17.0, 22.0));
        assert_eq!(scale_metrics(17.0, 22.0, 2.0), (34.0, 44.0));
        // rounding goes to whole points, the line keeping the style's ratio
        assert_eq!(scale_metrics(11.0, 13.0, 1.5), (17.0, 20.0));
        assert_eq!(scale_metrics(0.0, 0.0, 2.0), (0.0, 0.0));
    }

    #[test]
    fn the_chrome_count() {
        let count = count_style(13.0, "600", "ios");
        assert_eq!((count.size, count.line), (13.0, 16.0));
        assert_eq!(count.weight, "600");
        // on Android the same count is medium
        assert_eq!(count_style(13.0, "600", "android").weight, "500");
        // a weight that is not one falls back to semibold
        assert_eq!(count_style(13.0, "heavy", "ios").weight, "600");
        assert!(close(count_badge_height(13.0), 20.0));
        assert!(close(count_badge_height(10.0), 16.0));
    }

    #[test]
    fn the_reading_middle_and_the_lead() {
        // a 17/22 line reads a hair under its middle
        let middle = reading_middle(17.0, 22.0);
        assert!(close(middle, 11.0 + 1.36));
        assert!(close(caps_middle(22.0), 11.0));
        assert!(middle > caps_middle(22.0));
        // a mark sits on the reading middle
        let (padding, height) = lead_box(22.0, middle, 10.0);
        assert!(close(padding, middle - 5.0));
        assert!(close(height, 22.0));
        // a mark taller than the line pushes it
        let (padding, height) = lead_box(22.0, middle, 20.0);
        assert!(close(padding, middle - 10.0));
        assert!(close(height, padding + 20.0));
        // never above the top
        assert!(close(lead_box(22.0, 2.0, 10.0).0, 0.0));
    }

    #[test]
    fn the_state() {
        let state = view("ios", "body", "label");
        assert_eq!(state["os"], "ios");
        assert_eq!(state["size"], 17.0);
        assert_eq!(state["line"], 22.0);
        assert_eq!(state["weight"], "400");
        assert_eq!(state["variantSize"], 13.0);
        assert_eq!(state["variantWeight"], "600");
        assert_eq!(state["line"], "ios · 17 / 22");
        assert_eq!(summary("ios", "body").len(), 5);
        assert_eq!(summary("ios", "body")[0].1, "ios");
        // an unknown style has no metrics
        assert!(view("ios", "nowhere", "body")["size"].is_null());
    }
}
