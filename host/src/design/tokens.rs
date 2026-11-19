//! A design system's tokens as CSS custom properties: what `designTokens` answers and `write_design_tokens`
//! puts in a bot's workspace.
//!
//! A built-in system carries its palette, type, shape and layout next to its brief (`catalog`), so the sheet
//! and the brief can't disagree (`design::tests::every_system_writes_the_palette_its_brief_teaches`). An imported
//! brand (`design::custom`) knows only its swatch: its sheet takes that palette and the default system's type,
//! shape and layout, and says so.

use super::catalog::{System, Swatch};
use super::custom::Custom;

/// The values a system's `tokens.css` carries, named as the CSS custom properties they become.
#[derive(Clone, Copy, Debug)]
pub struct Tokens {
    /// `light` or `dark`: the sheet's `color-scheme`.
    pub scheme: &'static str,
    /// `--color-*`: the palette.
    pub colors: &'static [(&'static str, &'static str)],
    /// `--font-*`, `--text-*`, `--weight-heading` and `--tracking-heading`: families and type scale.
    pub type_scale: &'static [(&'static str, &'static str)],
    /// `--radius-*`, `--shadow-*` and `--border-width`: corners and elevation.
    pub shape: &'static [(&'static str, &'static str)],
    /// `--space-*`, `--content-max`, `--columns` and `--measure`: spacing and widths.
    pub layout: &'static [(&'static str, &'static str)],
}

/// The groups a sheet writes, in order: what its comment says, then the properties.
struct Sheet {
    name: String,
    id: String,
    scheme: &'static str,
    groups: [(&'static str, Vec<(String, String)>); 4],
    /// One sentence about where the values came from, for a sheet that isn't all the system's own.
    note: Option<&'static str>,
}

/// The `tokens.css` a repository keeps for the built-in `system`.
pub fn css(system: &System) -> String {
    sheet(system.name, system.id, &system.tokens, None)
}

/// The same for an imported brand: its swatch, with the default system's type, shape and layout.
pub fn css_imported(system: &Custom, base: &System) -> String {
    let swatch = &system.swatch;
    let colors = vec![
        ("color-background".to_owned(), swatch.background.clone()),
        ("color-surface".to_owned(), swatch.surface.clone()),
        ("color-text".to_owned(), swatch.text.clone()),
        ("color-accent".to_owned(), swatch.accent.clone()),
        ("color-on-accent".to_owned(), on_accent(&swatch.accent)),
    ];
    let sheet = Sheet {
        name: system.name.clone(),
        id: system.id.clone(),
        scheme: base.tokens.scheme,
        groups: [
            ("Palette", colors),
            ("Type", pairs(base.tokens.type_scale)),
            ("Shape", pairs(base.tokens.shape)),
            ("Layout", pairs(base.tokens.layout)),
        ],
        note: Some("its palette is the site's; type, shape and layout are Codync's defaults"),
    };
    sheet.write()
}

/// `#ffffff` or `#000000`, whichever contrasts more on the accent.
pub(super) fn on_accent(hex: &str) -> String {
    let Some(luminance) = relative_luminance(hex) else { return "#ffffff".into() };
    // 0.179 is where white and black text contrast the same; above it, dark text reads better.
    if luminance > 0.179 { "#000000".into() } else { "#ffffff".into() }
}

/// The relative luminance of a `#rrggbb` color, 0 (black) to 1 (white).
fn relative_luminance(hex: &str) -> Option<f32> {
    let hex = hex.trim_start_matches('#');
    let linear = |at: usize| {
        let value = f32::from(u8::from_str_radix(hex.get(at..at + 2)?, 16).ok()?) / 255.0;
        Some(if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) })
    };
    Some(0.2126 * linear(0)? + 0.7152 * linear(2)? + 0.0722 * linear(4)?)
}

fn pairs(group: &'static [(&'static str, &'static str)]) -> Vec<(String, String)> {
    group.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect()
}

fn sheet(name: &str, id: &str, tokens: &Tokens, note: Option<&'static str>) -> String {
    Sheet {
        name: name.to_owned(),
        id: id.to_owned(),
        scheme: tokens.scheme,
        groups: [
            ("Palette", pairs(tokens.colors)),
            ("Type", pairs(tokens.type_scale)),
            ("Shape", pairs(tokens.shape)),
            ("Layout", pairs(tokens.layout)),
        ],
        note,
    }
    .write()
}

impl Sheet {
    /// The sheet as CSS: one `:root` block, each group under its comment.
    fn write(&self) -> String {
        let mut css = format!("/* Codync design tokens: {} ({}).", self.name, self.id);
        if let Some(note) = self.note {
            css.push_str(&format!(" {note}."));
        }
        css.push_str(" */\n\n:root {\n");
        css.push_str(&format!("  color-scheme: {};\n", self.scheme));
        for (comment, group) in &self.groups {
            css.push_str(&format!("\n  /* {comment} */\n"));
            for (name, value) in group {
                css.push_str(&format!("  --{name}: {value};\n"));
            }
        }
        css.push_str("}\n");
        css
    }
}

#[cfg(test)]
mod tests {
    use super::super::catalog::{SYSTEMS, get};
    use super::*;

    #[test]
    fn every_system_writes_a_root_block_with_its_palette() {
        for system in SYSTEMS {
            let css = css(system);
            assert!(css.starts_with(&format!("/* Codync design tokens: {} ({})", system.name, system.id)), "{css}");
            assert!(css.contains(":root {"), "{} has no root block", system.id);
            assert!(css.contains(&format!("color-scheme: {};", system.tokens.scheme)), "{}", system.id);
            assert!(css.contains(&format!("--color-accent: {};", system.swatch.accent)), "{}", system.id);
            assert!(css.contains(&format!("--color-background: {};", system.swatch.background)), "{}", system.id);
            assert!(css.contains(&format!("--color-text: {};", system.swatch.text)), "{}", system.id);
            assert!(css.ends_with("}\n"), "{} isn't closed", system.id);
        }
    }

    #[test]
    fn token_names_are_lowercase_hyphenated_and_appear_once() {
        for system in SYSTEMS {
            let css = css(system);
            let mut names = std::collections::HashSet::new();
            for line in css.lines().filter(|line| line.trim_start().starts_with("--")) {
                let name = line.trim().split(':').next().unwrap_or_default();
                assert!(name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{name}");
                assert!(names.insert(name.to_owned()), "{name} is written twice in {}", system.id);
            }
        }
    }

    #[test]
    fn an_imported_brand_writes_its_swatch_and_says_where_the_rest_came_from() {
        let base = get("neutral").expect("the default system");
        let brand = Custom {
            id: "brand-acme".into(),
            name: "Acme".into(),
            description: "Imported from acme.example.".into(),
            swatch: crate::design::custom::Swatch {
                background: "#faf7f2".into(),
                surface: "#f1ece3".into(),
                text: "#1d1a16".into(),
                accent: "#ff4d00".into(),
            },
            brief: String::new(),
            source_url: None,
        };
        let css = css_imported(&brand, base);
        assert!(css.contains("Acme (brand-acme)"), "{css}");
        assert!(css.contains("--color-background: #faf7f2;"), "{css}");
        assert!(css.contains("--color-accent: #ff4d00;"), "{css}");
        assert!(css.contains("--color-on-accent: #000000;"), "a light accent takes dark text: {css}");
        assert!(css.contains("Codync's defaults"), "{css}");
        assert!(css.contains("--radius-sm: 6px;"), "the default system's shape: {css}");
    }
}
