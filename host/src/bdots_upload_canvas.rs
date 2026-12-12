#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/upload/canvas.ts`: the upload card's text fitting,
//! buttons, chips and Mochi's superellipse body. Text fitting reuses `bdots_share_card`. Only
//! `botInsights` calls this.

use serde_json::{Value, json};

/// Right edge of the card's text (TEXT_RIGHT = CARD_X + CARD_W - 16).
pub const TEXT_RIGHT: f64 = 614.0;

/// Position and width of the primary button (ASK_BTN).
pub const ASK_BUTTON: (f64, f64) = (114.0, 168.0);

/// Position and width of the secondary button (CANCEL_BTN).
pub const CANCEL_BUTTON: (f64, f64) = (290.0, 120.0);

/// Top of the choose buttons (USC.CHOOSE_Y).
pub const BUTTON_Y: f64 = 101.0;

/// Height of the choose buttons.
pub const BUTTON_H: f64 = 44.0;

/// Drop-zone chip keys (CHIPS).
pub const CHIPS: [&str; 4] = ["PDF", "Images", "Code", "Docs"];

/// Body font stack (FONT).
pub const FONT_FAMILY: &str = "system-ui, \"Segoe UI Variable Text\", \"Segoe UI\", sans-serif";

/// Number of points sampled around the superellipse body.
pub const BODY_STEPS: u64 = 96;

/// Smallest font size as a fraction of the requested size (minSize = size * 0.75).
pub const MIN_FONT_SCALE: f64 = 0.75;

/// Rounded-rectangle radius clamped to half the box (rr).
pub fn clamp_radius(radius: f64, width: f64, height: f64) -> f64 {
    radius.max(0.0).min(width / 2.0).min(height / 2.0)
}

/// Superellipse exponent for a mouth openness of `m` (n in bodyPath).
pub fn superellipse_n(mouth: f64) -> f64 {
    2.15 + (5.5 - 2.15) * mouth.clamp(0.0, 1.0)
}

/// Half-width and half-height of the superellipse body (bodyPath).
pub fn superellipse_radii(mouth: f64, radius: f64) -> (f64, f64) {
    let m = mouth.clamp(0.0, 1.0);
    (radius * (1.04 - 0.04 * m), radius * (0.97 - 0.03 * m))
}

/// A point on the superellipse at step `index` of `BODY_STEPS`.
pub fn superellipse_point(rx: f64, ry: f64, n: f64, index: u64) -> (f64, f64) {
    let angle = index as f64 / BODY_STEPS as f64 * std::f64::consts::TAU;
    let cosine = angle.cos();
    let sine = angle.sin();
    let exponent = 2.0 / n;
    (rx * cosine.signum() * cosine.abs().powf(exponent), ry * sine.signum() * sine.abs().powf(exponent))
}

/// Font size reduced until `text` fits `max_w` (fitFont).
pub fn fit_font_px(text: &str, max_w: f64, size: f64, min_size: f64) -> f64 {
    let mut px = size;
    while crate::bdots_share_card::text_width(text, px, 0.0) > max_w && px > min_size {
        px = (min_size).max(px - 0.5);
    }
    px
}

/// CSS font shorthand for a weight and pixel size.
pub fn font_shorthand(weight: u64, px: f64) -> String {
    format!("{weight} {px}px {FONT_FAMILY}")
}

/// A label and its fitted font (fitted).
pub fn fitted_label(text: &str, max_w: f64, weight: u64, size: f64) -> Value {
    let min_size = size * MIN_FONT_SCALE;
    let px = fit_font_px(text, max_w, size, min_size);
    json!({"font": font_shorthand(weight, px), "text": crate::bdots_share_card::ellipsize(text, max_w, px)})
}

/// A file name shortened with an ellipsis so it fits (ellipsize).
pub fn ellipsize_px(text: &str, max_w: f64, px: f64) -> String {
    crate::bdots_share_card::ellipsize(text, max_w, px)
}

/// Right edge of the drop text, sooner while sessions are listed.
pub fn text_right(sessions_listed: bool) -> f64 {
    if sessions_listed { TEXT_RIGHT - 180.0 } else { TEXT_RIGHT }
}

/// A choose button's bounds.
pub fn button_bounds(button: (f64, f64)) -> Value {
    json!({"x": button.0, "y": BUTTON_Y, "width": button.1, "height": BUTTON_H})
}

/// Which choose button contains a point, if any.
pub fn button_at(x: f64, y: f64) -> Option<&'static str> {
    if y < BUTTON_Y || y > BUTTON_Y + BUTTON_H {
        return None;
    }
    if (ASK_BUTTON.0..ASK_BUTTON.0 + ASK_BUTTON.1).contains(&x) {
        return Some("ask");
    }
    if (CANCEL_BUTTON.0..CANCEL_BUTTON.0 + CANCEL_BUTTON.1).contains(&x) {
        return Some("cancel");
    }
    None
}

/// Number of drop-zone chips.
pub fn chip_count() -> usize {
    CHIPS.len()
}

/// Label of a chip, using the translations in display order.
pub fn chip_label(index: usize, translations: &[String]) -> String {
    CHIPS.get(index).map_or_else(String::new, |key| {
        translations.get(index).filter(|label| !label.is_empty()).cloned().unwrap_or_else(|| (*key).to_owned())
    })
}

/// Whether text needs a right-to-left drawing direction (isRtl).
pub fn is_rtl_text(text: &str) -> bool {
    text.chars().any(|character| {
        let code = u32::from(character);
        (0x0590..=0x08FF).contains(&code)
    })
}

/// Bounding box of the superellipse body.
pub fn body_bounds(rx: f64, ry: f64) -> Value {
    json!({"left": -rx, "right": rx, "top": -ry, "bottom": ry})
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(text_right: f64, mouth: f64, listed: bool) -> Vec<(&'static str, String)> {
    vec![
        ("chips", count_label(chip_count())),
        ("text", format!("{}", text_right as i64)),
        ("body", format!("{:.2}", superellipse_n(mouth))),
        ("sessions", if listed { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry() {
        assert_eq!(TEXT_RIGHT, 614.0);
        assert_eq!(ASK_BUTTON, (114.0, 168.0));
        assert_eq!(CANCEL_BUTTON, (290.0, 120.0));
        assert_eq!(BUTTON_Y, 101.0);
        assert_eq!(BUTTON_H, 44.0);
        assert_eq!(BODY_STEPS, 96);
        assert_eq!(MIN_FONT_SCALE, 0.75);
        assert_eq!(clamp_radius(30.0, 40.0, 20.0), 10.0);
        assert_eq!(clamp_radius(-1.0, 40.0, 20.0), 0.0);
        assert!((superellipse_n(0.0) - 2.15).abs() < 0.001);
        assert!((superellipse_n(1.0) - 5.5).abs() < 0.001);
        assert!((superellipse_radii(0.0, 10.0).0 - 10.4).abs() < 0.001);
        let (x, y) = superellipse_point(10.0, 8.0, 2.15, 0);
        assert!(x > 9.0 && y.abs() < 0.001);
        assert_eq!(body_bounds(10.0, 8.0)["right"], 10.0);
    }

    #[test]
    fn text_fitting() {
        assert_eq!(fit_font_px("abc", 1000.0, 24.0, 18.0), 24.0);
        let fitted = fit_font_px("abcdefgh", 20.0, 24.0, 18.0);
        assert!(fitted >= 18.0 && fitted < 24.0);
        assert!(font_shorthand(600, 24.0).contains("24px"));
        let label = fitted_label("abc", 1000.0, 600, 24.0);
        assert_eq!(label["text"], "abc");
        assert_eq!(ellipsize_px("abc", 1000.0, 24.0), "abc");
        assert_eq!(text_right(false), TEXT_RIGHT);
        assert!(text_right(true) < TEXT_RIGHT);
        assert!(is_rtl_text("مرحبا"));
        assert!(!is_rtl_text("Hello"));
    }

    #[test]
    fn buttons_and_chips() {
        assert_eq!(button_at(120.0, 110.0), Some("ask"));
        assert_eq!(button_at(300.0, 110.0), Some("cancel"));
        assert_eq!(button_at(400.0, 110.0), None);
        assert_eq!(button_at(120.0, 200.0), None);
        assert_eq!(button_bounds(CANCEL_BUTTON)["width"], 120.0);
        assert_eq!(chip_count(), 4);
        assert_eq!(chip_label(0, &[]), "PDF");
        assert_eq!(chip_label(1, &["PDF".into(), "Imágenes".into()]), "Imágenes");
        assert_eq!(chip_label(9, &[]), "");
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(614.0, 0.5, false).len(), 4);
    }
}
