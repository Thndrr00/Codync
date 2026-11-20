//! A design system's tokens as CSS custom properties: what `designTokens` answers and `write_design_tokens`
//! puts in a bot's workspace.
//!
//! A built-in system carries its palette, type, shape and layout next to its brief (`catalog`), so the sheet
//! and the brief can't disagree (`design::tests::every_system_writes_the_palette_its_brief_teaches`). An imported
//! brand (`design::custom`) knows only its swatch: its sheet takes that palette and the default system's type,
//! shape and layout, and says so.
//!
//! The same values are also resolved at runtime ([`Resolved`]): imported systems carry `overrides` (colors,
//! type and shape) and a `dark` palette, and every system can answer either theme. The dark theme of a built-in
//! system is derived from its own palette, so a catalog that ships one sheet still has a usable dark sheet.

use super::catalog::System;
use super::custom::{Custom, Swatch as ImportedSwatch};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// The values a built-in system's `tokens.css` carries, named as the CSS custom properties they become.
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

/// A sheet's color scheme, as a client names it (`light` or `dark`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// A change to a system's colors, type or shape, as `mergeDesignSystem` takes it.
///
/// Layout stays out on purpose: spacing is a document decision, not a brand one, and a merged
/// system keeps the base's grid.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Patch {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub colors: BTreeMap<String, String>,
    #[serde(rename = "typeScale", alias = "type", skip_serializing_if = "BTreeMap::is_empty")]
    pub type_scale: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub shape: BTreeMap<String, String>,
}

impl Patch {
    pub fn is_empty(&self) -> bool {
        self.colors.is_empty() && self.type_scale.is_empty() && self.shape.is_empty()
    }

    pub fn len(&self) -> usize {
        self.colors.len() + self.type_scale.len() + self.shape.len()
    }
}

/// One system's tokens with every group owned, ready for a theme or a patch.
#[derive(Clone, Debug)]
pub struct Resolved {
    pub scheme: String,
    pub colors: Vec<(String, String)>,
    pub type_scale: Vec<(String, String)>,
    pub shape: Vec<(String, String)>,
    pub layout: Vec<(String, String)>,
    /// The imported system's dark palette, empty for a built-in.
    pub dark: Patch,
    /// One sentence about where the values came from, for a sheet that isn't all the system's own.
    pub note: Option<&'static str>,
}

impl Resolved {
    /// The tokens a built-in system carries in `catalog.rs`.
    pub fn of(system: &System) -> Self {
        Self {
            scheme: system.tokens.scheme.to_owned(),
            colors: pairs(system.tokens.colors),
            type_scale: pairs(system.tokens.type_scale),
            shape: pairs(system.tokens.shape),
            layout: pairs(system.tokens.layout),
            dark: Patch::default(),
            note: None,
        }
    }

    /// An imported brand's swatch over the default system's type, shape and layout, then its own
    /// overrides (colors, type, shape) and, when it has one, its dark palette.
    pub fn of_imported(system: &Custom, base: &System) -> Self {
        let mut resolved = Self::of(base);
        let swatch = &system.swatch;
        for (name, value) in [
            ("color-background", &swatch.background),
            ("color-surface", &swatch.surface),
            ("color-text", &swatch.text),
            ("color-accent", &swatch.accent),
        ] {
            upsert(&mut resolved.colors, name, value);
        }
        let on_accent = on_accent(&swatch.accent);
        upsert(&mut resolved.colors, "color-on-accent", &on_accent);
        resolved.apply(&system.overrides);
        resolved.dark = system.dark.clone();
        resolved.note = system
            .overrides
            .is_empty()
            .then_some("its palette is the site's; type, shape and layout are Codync's defaults");
        resolved
    }

    /// The same tokens in `theme`: explicit dark overrides win over the derived palette.
    pub fn themed(&self, theme: Theme) -> Self {
        if self.scheme == theme.name() {
            let mut same = self.clone();
            if theme == Theme::Dark {
                same.apply(&self.dark);
            }
            return same;
        }
        let mut flipped = self.clone();
        flipped.scheme = theme.name().to_owned();
        flipped.colors = if theme == Theme::Dark { darken(&self.colors) } else { lighten(&self.colors) };
        flipped.note = self.note;
        if theme == Theme::Dark {
            flipped.apply(&self.dark);
        }
        flipped
    }

    /// The value of one token.
    pub fn color(&self, name: &str) -> Option<&str> {
        self.colors.iter().find(|(token, _)| token.as_str() == name).map(|(_, value)| value.as_str())
    }

    /// Puts every value of `patch` over this system's groups.
    pub fn apply(&mut self, patch: &Patch) {
        for (name, value) in &patch.colors {
            upsert(&mut self.colors, name, value);
        }
        if patch.colors.contains_key("color-accent") && !patch.colors.contains_key("color-on-accent") {
            if let Some(accent) = self.color("color-accent").map(str::to_owned) {
                upsert(&mut self.colors, "color-on-accent", &on_accent(&accent));
            }
        }
        for (name, value) in &patch.type_scale {
            upsert(&mut self.type_scale, name, value);
        }
        for (name, value) in &patch.shape {
            upsert(&mut self.shape, name, value);
        }
    }

    /// The compact swatch a picker shows, from this system's colors.
    pub fn swatch(&self) -> ImportedSwatch {
        let color = |name: &str, fallback: &str| self.color(name).unwrap_or(fallback).to_owned();
        let background = color("color-background", "#ffffff");
        ImportedSwatch {
            surface: color("color-surface", &background),
            text: color("color-text", "#141414"),
            accent: color("color-accent", "#000000"),
            background,
        }
    }
}

/// The `tokens.css` a repository keeps for the built-in `system`.
pub fn css(system: &System) -> String {
    css_resolved(system.name, system.id, &Resolved::of(system))
}

/// The sheet for resolved tokens, under the system's name and id.
pub fn css_resolved(name: &str, id: &str, tokens: &Resolved) -> String {
    let mut css = format!("/* Codync design tokens: {name} ({id}).");
    if let Some(note) = tokens.note {
        css.push_str(&format!(" {note}."));
    }
    css.push_str(" */\n\n:root {\n");
    css.push_str(&format!("  color-scheme: {};\n", tokens.scheme));
    for (comment, group) in [
        ("Palette", &tokens.colors),
        ("Type", &tokens.type_scale),
        ("Shape", &tokens.shape),
        ("Layout", &tokens.layout),
    ] {
        css.push_str(&format!("\n  /* {comment} */\n"));
        for (token, value) in group {
            css.push_str(&format!("  --{token}: {value};\n"));
        }
    }
    css.push_str("}\n");
    css
}

/// `designTokens {format: "style-dictionary"}`: DTCG-shaped tokens, grouped by the first word of
/// each custom property and with its tail in camel case (`color-text-secondary` â†’
/// `color.textSecondary`).
pub fn style_dictionary(tokens: &Resolved) -> Value {
    let mut root = Map::new();
    let groups: [(&Vec<(String, String)>); 4] = [&tokens.colors, &tokens.type_scale, &tokens.shape, &tokens.layout];
    for group in groups {
        for (token, value) in group {
            let (category, key) = split_token(token);
            let entry = json!({"value": typed_value(token, value), "type": dtype(token)});
            let group = root.entry(category.to_owned()).or_insert_with(|| Value::Object(Map::new()));
            if let Some(map) = group.as_object_mut() {
                map.insert(camel(&key), entry);
            }
        }
    }
    Value::Object(root)
}

/// `color-text-secondary` â†’ (`color`, `text-secondary`); a bare token lands under `layout`.
pub(super) fn split_token(token: &str) -> (&str, &str) {
    match token.find('-') {
        Some(at) if !token.starts_with("content-") => (&token[..at], &token[at + 1..]),
        Some(at) if token.starts_with("content-") => ("layout", &token[at + 1..]),
        _ => ("layout", token),
    }
}

/// `text-secondary` â†’ `textSecondary`; keeps a leading number (`2xl`) as it is.
pub(super) fn camel(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut upper = false;
    for ch in value.chars() {
        if ch == '-' || ch == '_' {
            upper = true;
        } else if upper {
            out.extend(ch.to_uppercase());
            upper = false;
        } else {
            out.push(ch);
        }
    }
    out
}

pub(super) fn dtype(token: &str) -> &'static str {
    if token.starts_with("color-") {
        "color"
    } else if token.starts_with("font-") {
        "fontFamily"
    } else if token.starts_with("shadow-") {
        "shadow"
    } else if matches!(
        token,
        "text-body-size"
            | "text-display-size"
            | "tracking-heading"
            | "space-base"
            | "space-inset"
            | "space-section"
            | "content-max"
            | "measure"
            | "border-width"
    ) || token.starts_with("radius-")
    {
        "dimension"
    } else if matches!(token, "weight-heading" | "text-body-leading" | "columns") {
        "number"
    } else {
        "string"
    }
}

fn typed_value(token: &str, value: &str) -> Value {
    if dtype(token) == "number" {
        if let Ok(number) = value.parse::<f64>() {
            if number.fract() == 0.0 {
                return json!(number as i64);
            }
            return json!(number);
        }
        if let Some(number) = value.strip_suffix("px").and_then(|text| text.parse::<f64>().ok()) {
            return json!(number);
        }
    }
    json!(value)
}

/// `#ffffff` or `#000000`, whichever contrasts more on the accent.
pub(super) fn on_accent(hex: &str) -> String {
    let Some(luminance) = relative_luminance(hex) else { return "#ffffff".into() };
    // 0.179 is where white and black text contrast the same; above it, dark text reads better.
    if luminance > 0.179 { "#000000".into() } else { "#ffffff".into() }
}

/// The relative luminance of a `#rgb`, `#rrggbb` or `rgb()` color, 0 (black) to 1 (white).
pub(crate) fn relative_luminance(hex: &str) -> Option<f32> {
    let (r, g, b) = rgb(hex)?;
    let linear = |value: f32| {
        if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    Some(0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b))
}

/// A color as normalized `#rrggbb`, for the tokens and overrides that carry one.
pub fn normalize_color(value: &str) -> Option<String> {
    let (r, g, b) = rgb(value)?;
    Some(format!(
        "#{:02x}{:02x}{:02x}",
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8
    ))
}

/// The parts of a color, 0 to 1 per channel.
pub(super) fn rgb(value: &str) -> Option<(f32, f32, f32)> {
    let value = value.trim();
    if let Some(inner) = value.strip_prefix("rgb(").and_then(|text| text.strip_suffix(')')) {
        let parts: Vec<f32> = inner
            .split([',', ' '])
            .filter(|part| !part.trim().is_empty())
            .filter_map(|part| part.trim().parse().ok())
            .collect();
        return (parts.len() >= 3).then(|| (parts[0] / 255.0, parts[1] / 255.0, parts[2] / 255.0));
    }
    let hex = value.strip_prefix('#').unwrap_or(value);
    let hex = match hex.len() {
        3 => hex.chars().flat_map(|ch| [ch, ch]).collect::<String>(),
        6 => hex.to_owned(),
        _ => return None,
    };
    if !hex.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok().map(|value| f32::from(value) / 255.0);
    Some((channel(0)?, channel(2)?, channel(4)?))
}

/// `a` mixed toward `b` by `t` (0 keeps `a`, 1 gives `b`).
pub(super) fn mix(a: &str, b: &str, t: f32) -> Option<String> {
    let (ar, ag, ab) = rgb(a)?;
    let (br, bg, bb) = rgb(b)?;
    let channel = |from: f32, to: f32| ((from * (1.0 - t) + to * t) * 255.0).round() as u8;
    Some(format!("#{:02x}{:02x}{:02x}", channel(ar, br), channel(ag, bg), channel(ab, bb)))
}

/// The palette a light system shows in dark mode: ground and surface fall near black, text
/// rises near white, and the accent and status colors keep their meaning.
fn darken(colors: &[(String, String)]) -> Vec<(String, String)> {
    let mut out = colors.to_vec();
    for (name, value) in &mut out {
        let next = match name.as_str() {
            "color-background" => mix("#000000", value, 0.08),
            "color-surface" => mix("#000000", value, 0.12),
            "color-text" => mix(value, "#ffffff", 0.92),
            "color-text-secondary" => mix(value, "#ffffff", 0.80),
            "color-border" => mix("#000000", value, 0.14),
            "color-on-surface" => mix(value, "#ffffff", 0.92),
            "color-on-accent" => None,
            _ => None,
        };
        if let Some(next) = next {
            *value = next;
        }
    }
    recompute_on_accent(&mut out);
    out
}

/// The palette a dark system shows in light mode, for `designTokens {theme: "light"}`.
fn lighten(colors: &[(String, String)]) -> Vec<(String, String)> {
    let mut out = colors.to_vec();
    for (name, value) in &mut out {
        let next = match name.as_str() {
            "color-background" => mix(value, "#ffffff", 0.96),
            "color-surface" => mix(value, "#ffffff", 0.92),
            "color-text" => mix(value, "#000000", 0.90),
            "color-text-secondary" => mix(value, "#000000", 0.70),
            "color-border" => mix(value, "#ffffff", 0.82),
            "color-on-surface" => mix(value, "#000000", 0.90),
            "color-on-accent" => None,
            _ => None,
        };
        if let Some(next) = next {
            *value = next;
        }
    }
    recompute_on_accent(&mut out);
    out
}

fn recompute_on_accent(colors: &mut [(String, String)]) {
    let accent = colors.iter().find(|(name, _)| name.as_str() == "color-accent").map(|(_, value)| value.clone());
    if let Some(accent) = accent {
        upsert_slice(colors, "color-on-accent", &on_accent(&accent));
    }
}

fn upsert(list: &mut Vec<(String, String)>, name: &str, value: &str) {
    if let Some((_, current)) = list.iter_mut().find(|(token, _)| token.as_str() == name) {
        *current = value.to_owned();
    } else {
        list.push((name.to_owned(), value.to_owned()));
    }
}

fn upsert_slice(list: &mut [(String, String)], name: &str, value: &str) {
    if let Some((_, current)) = list.iter_mut().find(|(token, _)| token.as_str() == name) {
        *current = value.to_owned();
    }
}

fn pairs(group: &'static [(&'static str, &'static str)]) -> Vec<(String, String)> {
    group.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect()
}

#[cfg(test)]
#[path = "tokens_tests.rs"]
mod tests;
