//! The other shapes `designTokens` answers with, all read from the same [`Resolved`] tokens:
//! a `tailwind.config.js` (N91), a Swift `enum DesignTokens` and a Kotlin `object DesignTokens`
//! (N92), and the JSON the Figma variables API imports (N93).
//!
//! Every format reads the values the CSS sheet would carry, so a client that downloads one gets
//! the system's active theme and no second source to keep in step. A token a format has no place
//! for (a shadow in Swift, a color in the spacing scale) is left out rather than guessed.

use super::tokens::{Resolved, camel, dtype, normalize_color, rgb, split_token};
use serde_json::{Map, Value, json};

/// The `tailwind.config.js` a project's `theme.extend` starts from.
pub fn tailwind(tokens: &Resolved, name: &str, id: &str) -> String {
    let colors = tokens
        .colors
        .iter()
        .map(|(token, value)| {
            let key = token.strip_prefix("color-").unwrap_or(token);
            (key.to_owned(), js_string(value))
        })
        .collect::<Vec<_>>();
    let fonts = tokens
        .type_scale
        .iter()
        .filter_map(|(token, value)| {
            let key = token.strip_prefix("font-")?;
            Some((key.to_owned(), font_array(value)))
        })
        .collect::<Vec<_>>();
    let radii = group(&tokens.shape, "radius-");
    let shadows = group(&tokens.shape, "shadow-");
    let spacing = group(&tokens.layout, "space-");

    let mut out = format!("/* Codync design tokens: {name} ({id}). */\n");
    out.push_str("/** @type {import('tailwindcss').Config} */\nmodule.exports = {\n");
    out.push_str("  theme: {\n    extend: {\n");
    for (comment, entries) in [
        ("Palette", &colors),
        ("Fonts", &fonts),
        ("Radii", &radii),
        ("Shadows", &shadows),
        ("Spacing", &spacing),
    ] {
        out.push_str(&format!("      /* {comment} */\n"));
        let key = match comment {
            "Palette" => "colors",
            "Fonts" => "fontFamily",
            "Radii" => "borderRadius",
            "Shadows" => "boxShadow",
            _ => "spacing",
        };
        out.push_str(&format!("      {key}: {{\n"));
        for (entry, value) in entries {
            let entry = js_key(entry);
            out.push_str(&format!("        {entry}: {value},\n"));
        }
        out.push_str("      },\n");
    }
    out.push_str("    },\n  },\n};\n");
    out
}

/// Strips `prefix` from every token in `group`, keeping the value as a JS string.
fn group(group: &[(String, String)], prefix: &str) -> Vec<(String, String)> {
    group
        .iter()
        .filter_map(|(token, value)| Some((token.strip_prefix(prefix)?.to_owned(), js_string(value))))
        .collect()
}

/// A key quoted when JavaScript can't take it bare (`text-secondary`, `2xl`).
fn js_key(key: &str) -> String {
    let bare = key.chars().next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && key.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
    if bare { key.to_owned() } else { format!("'{}'", key.replace('\\', "\\\\").replace('\'', "\\'")) }
}

fn js_string(value: &str) -> String {
    format!("'{}'", value.replace('\\', "\\\\").replace('\'', "\\'").replace('\n', "\\n"))
}

/// A CSS family list as Tailwind's array of names: quotes dropped, each name its own string.
fn font_array(value: &str) -> String {
    let families = families(value);
    let names = families.iter().map(|family| js_string(family)).collect::<Vec<_>>();
    format!("[{}]", names.join(", "))
}

/// A CSS font-family list split on the commas outside quotes, without the quotes.
fn families(value: &str) -> Vec<String> {
    let mut families: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut quoted: Option<char> = None;
    for ch in value.chars() {
        match quoted {
            Some(quote) if ch == quote => quoted = None,
            Some(_) => current.push(ch),
            None if ch == '"' || ch == '\'' => quoted = Some(ch),
            None if ch == ',' => {
                let family = current.trim();
                if !family.is_empty() {
                    families.push(family.to_owned());
                }
                current.clear();
            }
            None => current.push(ch),
        }
    }
    let family = current.trim();
    if !family.is_empty() {
        families.push(family.to_owned());
    }
    families
}

/// The `DesignTokens.swift` an iPhone or macOS screen starts from: `enum DesignTokens` with the
/// palette as SwiftUI `Color`, the families as names and the radii as `CGFloat`.
pub fn swift(tokens: &Resolved, name: &str, id: &str) -> String {
    let mut out = format!("// Codync design tokens: {name} ({id}).\nimport SwiftUI\n\n");
    out.push_str("/// The design system's palette, type and shape as usable values.\nenum DesignTokens {\n");
    out.push_str("    // Palette\n");
    for (token, value) in &tokens.colors {
        let Some(color) = normalize_color(value) else { continue };
        let Some((r, g, b)) = rgb(&color) else { continue };
        let name = camel(token);
        out.push_str(&format!("    static let {name} = Color(red: {r:.3}, green: {g:.3}, blue: {b:.3})\n"));
    }
    out.push_str("\n    // Fonts\n");
    for (token, value) in &tokens.type_scale {
        if token.starts_with("font-")
            && let Some(family) = families(value).first()
        {
            let name = camel(token);
            let family = swift_string(family);
            out.push_str(&format!("    static let {name} = \"{family}\"\n"));
        }
    }
    out.push_str("\n    // Radii\n");
    for (token, value) in &tokens.shape {
        if token.starts_with("radius-")
            && let Some(number) = dimension(value)
        {
            let name = camel(token);
            let number = number_text(number);
            out.push_str(&format!("    static let {name}: CGFloat = {number}\n"));
        }
    }
    out.push_str("}\n");
    out
}

fn swift_string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

/// The `DesignTokens.kt` a Compose screen starts from: `object DesignTokens` with the palette as
/// `Color(0xAARRGGBB)`, the families as names and the radii as `Dp`.
pub fn kotlin(tokens: &Resolved, name: &str, id: &str) -> String {
    let mut out = format!(
        "// Codync design tokens: {name} ({id}).\nimport androidx.compose.ui.graphics.Color\nimport androidx.compose.ui.unit.dp\n\n"
    );
    out.push_str("/// The design system's palette, type and shape as usable values.\nobject DesignTokens {\n");
    out.push_str("    // Palette\n");
    for (token, value) in &tokens.colors {
        let Some(color) = normalize_color(value) else { continue };
        let name = camel(token);
        let hex = color.trim_start_matches('#').to_ascii_uppercase();
        out.push_str(&format!("    val {name} = Color(0xFF{hex})\n"));
    }
    out.push_str("\n    // Fonts\n");
    for (token, value) in &tokens.type_scale {
        if token.starts_with("font-")
            && let Some(family) = families(value).first()
        {
            let name = camel(token);
            let family = kotlin_string(family);
            out.push_str(&format!("    const val {name} = \"{family}\"\n"));
        }
    }
    out.push_str("\n    // Radii\n");
    for (token, value) in &tokens.shape {
        if token.starts_with("radius-")
            && let Some(number) = dimension(value)
        {
            let name = camel(token);
            let number = number_text(number);
            out.push_str(&format!("    val {name} = {number}.dp\n"));
        }
    }
    out.push_str("}\n");
    out
}

fn kotlin_string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "\\$").replace('\n', "\\n")
}

/// The JSON the Figma variables API imports: one collection for the system and its active theme,
/// and one variable per token with the type Figma knows it by.
pub fn figma_variables(tokens: &Resolved, name: &str, id: &str) -> Value {
    let collection = format!("{id}:{}", tokens.scheme);
    let mut variables: Vec<Value> = Vec::new();
    for (token, value) in tokens.colors.iter().chain(&tokens.type_scale).chain(&tokens.shape).chain(&tokens.layout) {
        let (category, key) = split_token(token);
        let kind = figma_type(token);
        let value = match kind {
            "COLOR" => match normalize_color(value).and_then(|hex| rgb(&hex)) {
                Some((r, g, b)) => json!({"r": r, "g": g, "b": b, "a": 1.0}),
                None => continue,
            },
            "FLOAT" => match dimension(value).or_else(|| value.parse::<f64>().ok()) {
                Some(number) => json!(number),
                None => continue,
            },
            _ => json!(value),
        };
        let mut variable = Map::new();
        variable.insert("name".into(), json!(format!("{category}/{key}")));
        variable.insert("type".into(), json!(kind));
        variable.insert("resolvedType".into(), json!(kind));
        variable.insert("valuesByMode".into(), json!({collection.clone(): value.clone()}));
        variable.insert("value".into(), value);
        variables.push(Value::Object(variable));
    }
    json!({
        "collections": [{
            "name": name,
            "modes": [{"modeId": collection, "name": title_case(&tokens.scheme)}],
            "defaultModeId": collection,
        }],
        "variables": variables,
    })
}

/// Figma's type for a token: colors, numbers and everything else as text.
fn figma_type(token: &str) -> &'static str {
    match dtype(token) {
        "color" => "COLOR",
        "dimension" | "number" => "FLOAT",
        _ => "STRING",
    }
}

fn title_case(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A CSS dimension as a number of pixels (`"6px"` and `"0"` both parse); units a format would have
/// to convert are left out.
fn dimension(value: &str) -> Option<f64> {
    let text = value.trim();
    let text = text.strip_suffix("px").unwrap_or(text).trim();
    text.parse::<f64>().ok()
}

/// `6`, not `6.0`; `1.55` keeps its decimals.
fn number_text(number: f64) -> String {
    if number.fract() == 0.0 { (number as i64).to_string() } else { format!("{number}") }
}
