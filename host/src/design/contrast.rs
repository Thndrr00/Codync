//! WCAG contrast for a design system's own token pairs: what `designSystems` reports beside each
//! system, so a client can warn before a bot ships unreadable text.
//!
//! Only text-on-ground pairs are measured. A border or a shadow isn't text, and a decorative
//! accent isn't either, so the report stays about what a reader actually has to read.

use super::tokens::{self, Resolved};
use serde_json::{Value, json};

/// A pair the report measures: its name and the two color tokens.
const PAIRS: [(&str, &str, &str); 8] = [
    ("text", "color-text", "color-background"),
    ("text-on-surface", "color-text", "color-surface"),
    ("secondary", "color-text-secondary", "color-background"),
    ("secondary-on-surface", "color-text-secondary", "color-surface"),
    ("accent", "color-accent", "color-background"),
    ("on-accent", "color-on-accent", "color-accent"),
    ("on-surface", "color-on-surface", "color-surface"),
    ("link-on-surface", "color-accent", "color-surface"),
];

/// The smallest ratio WCAG AA asks of body text, and the one AAA asks.
pub const AA: f64 = 4.5;
pub const AAA: f64 = 7.0;

/// Every pair this system actually carries, as `{name, fg, bg, fgColor, bgColor, ratio, aa, aaa}`.
pub fn pairs(system: &Resolved) -> Vec<Value> {
    let mut report = Vec::new();
    for (name, fg, bg) in PAIRS {
        let (Some(fg_color), Some(bg_color)) = (system.color(fg), system.color(bg)) else { continue };
        let Some(ratio) = ratio(fg_color, bg_color) else { continue };
        report.push(json!({
            "name": name,
            "fg": fg,
            "bg": bg,
            "fgColor": fg_color,
            "bgColor": bg_color,
            "ratio": round(ratio),
            "aa": ratio >= AA,
            "aaa": ratio >= AAA,
        }));
    }
    report
}

/// The WCAG 2 contrast ratio of two colors, 1 to 21, or `None` for a value that isn't a color.
pub fn ratio(fg: &str, bg: &str) -> Option<f64> {
    let fg = f64::from(tokens::relative_luminance(fg)?);
    let bg = f64::from(tokens::relative_luminance(bg)?);
    let (light, dark) = if fg > bg { (fg, bg) } else { (bg, fg) };
    Some((light + 0.05) / (dark + 0.05))
}

fn round(ratio: f64) -> f64 {
    (ratio * 100.0).round() / 100.0
}

/// [`pairs`] as the JSON a client reads, `[]` only when the system carries no palette at all.
pub fn report(system: &Resolved) -> Value {
    Value::Array(pairs(system))
}

#[cfg(test)]
mod tests {
    use super::super::catalog::get;
    use super::*;

    #[test]
    fn black_on_white_is_the_highest_ratio_and_gray_fails_aa() {
        assert_eq!(round(ratio("#000000", "#ffffff").expect("a ratio")), 21.0);
        assert_eq!(round(ratio("#ffffff", "#000000").expect("a ratio")), 21.0);
        let gray = round(ratio("#777777", "#ffffff").expect("a ratio"));
        assert!(gray >= 4.4 && gray < AA, "{gray}");
        assert!(ratio("#767676", "#ffffff").expect("a ratio") >= AA, "the AA boundary reads at 4.54");
        assert_eq!(ratio("not a color", "#ffffff"), None);
    }

    #[test]
    fn a_system_reports_a_ratio_for_each_pair_it_carries() {
        let neutral = get("neutral").expect("neutral");
        let report = pairs(&Resolved::of(neutral));
        let text = report.iter().find(|pair| pair["name"] == "text").expect("text on background");
        assert_eq!(text["fg"], "color-text");
        assert_eq!(text["bg"], "color-background");
        assert_eq!(text["aa"], true);
        assert_eq!(text["aaa"], true);
        let on_accent = report.iter().find(|pair| pair["name"] == "on-accent").expect("on accent");
        assert_eq!(on_accent["fg"], "color-on-accent");
        assert_eq!(on_accent["bg"], "color-accent");
        // The Terminal catalog carries no `color-on-surface`; the pair is simply absent.
        let terminal = pairs(&Resolved::of(get("terminal").expect("terminal")));
        assert!(terminal.iter().all(|pair| pair["name"] != "on-surface"));
    }

    #[test]
    fn a_secondary_text_that_misses_aa_is_reported_as_failing() {
        let mut system = Resolved::of(get("neutral").expect("neutral"));
        for (name, value) in &mut system.colors {
            if name.as_str() == "color-text-secondary" {
                *value = "#bbbbbb".into();
            }
        }
        let secondary = pairs(&system).into_iter().find(|pair| pair["name"] == "secondary").expect("secondary");
        assert_eq!(secondary["aa"], false);
        assert_eq!(secondary["aaa"], false);
    }
}
