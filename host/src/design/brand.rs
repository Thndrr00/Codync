//! A public site's brand as an imported design system (`extract_brand`).
//!
//! The page is fetched under [`Policy::Public`] (https only, no local network, no cloud
//! metadata), then read without a parser: hex colors, CSS variables and `font-family`
//! declarations are enough to write a `DESIGN.md`-style brief and a four-color swatch.
//! A page that hides its brand (an app behind a login, a canvas) still yields the browser's
//! defaults, so the description says where it came from and the brief stays honest.

use super::custom::{Custom, Swatch};
use crate::egress::{self, Policy};
use anyhow::{Result, ensure};
use std::collections::HashMap;
use std::time::Duration;

/// A page larger than this is a bundle, not something to read for colors.
const MAX_HTML: usize = 2 * 1024 * 1024;
/// CSS variables kept in the brief.
const MAX_TOKENS: usize = 24;
/// Font stacks kept.
const MAX_FONTS: usize = 3;

/// Fetches `url` (following redirects, each checked) and turns it into a design system; `id` and
/// `brief` come from what it found.
pub async fn fetch(url: &str) -> Result<Custom> {
    let url = url.trim();
    ensure!(url.starts_with("https://"), "only a public https address can be read");
    let res = egress::get_following(Policy::Public, url, Duration::from_secs(20)).await?;
    ensure!(res.status().is_success(), "the site answered {}", res.status());
    let html = egress::body(res, MAX_HTML).await?;
    Ok(parse(url, &String::from_utf8_lossy(&html)))
}

/// The system a page describes: its title, its most used colors, its type stack and tokens.
pub fn parse(url: &str, html: &str) -> Custom {
    let host =
        reqwest::Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_owned)).unwrap_or_else(|| url.to_owned());
    let colors = color_counts(html);
    let mut used: Vec<String> = Vec::new();
    let background = pick(&colors, &used, |c| luminance(c) > 0.90).unwrap_or_else(|| "#ffffff".into());
    used.push(background.clone());
    let text = pick(&colors, &used, |c| luminance(c) < 0.22).unwrap_or_else(|| "#141414".into());
    used.push(text.clone());
    let accent = pick(&colors, &used, |c| {
        let l = luminance(c);
        saturation(c) > 0.30 && (0.15..0.85).contains(&l)
    })
    .or_else(|| pick(&colors, &used, |c| saturation(c) > 0.30))
    .unwrap_or_else(|| text.clone());
    used.push(accent.clone());
    let surface = pick(&colors, &used, |c| {
        let l = luminance(c);
        (0.80..0.98).contains(&l)
    })
    .unwrap_or_else(|| background.clone());
    let fonts = font_families(html, MAX_FONTS);
    let tokens = css_variables(html);
    let title = page_title(html).unwrap_or_else(|| host.clone());
    let name = title.trim().chars().take(60).collect::<String>();
    let type_line = if fonts.is_empty() {
        "system UI (ui-sans-serif, -apple-system, Segoe UI, Roboto, sans-serif)".to_owned()
    } else {
        fonts.join("; ")
    };
    let token_line: Vec<String> =
        tokens.iter().take(MAX_TOKENS).map(|(name, value)| format!("{name}: {value}")).collect();
    let id = super::custom::new_id(&name);
    let mut brief = String::new();
    brief.push_str(&format!(
        "Design system: {name} ({id}). Follow it for anything visual you make (HTML artifacts, slides, emails, image \
         briefs) unless the user's own brand says otherwise.\nImported from {url}.\n"
    ));
    brief.push_str(&format!(
        "Palette: background {background}; surface {surface}; text {text}; accent {accent}; on accent #ffffff.\n"
    ));
    brief.push_str(&format!("Type: {type_line}; body 15-16px/1.5; headings 600 with tight tracking.\n"));
    if !token_line.is_empty() {
        brief.push_str(&format!("Tokens: {}.\n", token_line.join("; ")));
    }
    brief.push_str(
        "Rules: use this palette and type only; the accent marks actions and emphasis, never decoration; keep body \
         text at 4.5:1 contrast or better; square or lightly rounded corners unless the site's own tokens say \
         otherwise; no invented colors, gradients or fonts.",
    );
    Custom {
        id,
        description: format!("Imported from {host}."),
        name,
        swatch: Swatch { background, surface, text, accent },
        brief,
        source_url: Some(url.to_owned()),
        overrides: super::tokens::Patch::default(),
        dark: super::tokens::Patch::default(),
    }
}

/// The page's colors, most used first.
fn color_counts(html: &str) -> Vec<(String, usize)> {
    let lower = html.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'#' {
            i += 1;
            continue;
        }
        let hex: String = bytes[i + 1..].iter().take(6).map(|b| *b as char).collect();
        if hex.len() == 6
            && hex.chars().all(|c| c.is_ascii_hexdigit())
            && !bytes.get(i + 7).is_some_and(|b| b.is_ascii_alphanumeric())
        {
            *counts.entry(format!("#{hex}")).or_default() += 1;
            i += 7;
            continue;
        }
        let short: String = bytes[i + 1..].iter().take(3).map(|b| *b as char).collect();
        if short.len() == 3
            && short.chars().all(|c| c.is_ascii_hexdigit())
            && !bytes.get(i + 4).is_some_and(|b| b.is_ascii_alphanumeric())
        {
            let full: String = short.chars().flat_map(|c| [c, c]).collect();
            *counts.entry(format!("#{full}")).or_default() += 1;
            i += 4;
            continue;
        }
        i += 1;
    }
    let mut colors: Vec<(String, usize)> = counts.into_iter().collect();
    colors.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    colors
}

/// The most used color matching `wanted` that isn't in `used`.
fn pick(colors: &[(String, usize)], used: &[String], wanted: impl Fn(&str) -> bool) -> Option<String> {
    colors.iter().find(|(color, _)| !used.iter().any(|u| u == color) && wanted(color)).map(|(color, _)| color.clone())
}

fn rgb(hex: &str) -> Option<(f32, f32, f32)> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).ok().map(|v| f32::from(v) / 255.0);
    Some((channel(0)?, channel(2)?, channel(4)?))
}

/// How light a color is, 0 (black) to 1 (white).
fn luminance(hex: &str) -> f32 {
    let Some((r, g, b)) = rgb(hex) else { return 0.5 };
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// How far a color is from gray, 0 to 1.
fn saturation(hex: &str) -> f32 {
    let Some((r, g, b)) = rgb(hex) else { return 0.0 };
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    if max <= 0.0 { 0.0 } else { (max - min) / max }
}

/// The page's `<title>`, cleaned enough for a name.
fn page_title(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let start = lower.find("<title")?;
    let open = start + lower[start..].find('>')? + 1;
    let end = open + lower[open..].find("</title")?;
    let title = html.get(open..end)?.split_whitespace().collect::<Vec<_>>().join(" ");
    (!title.is_empty()).then_some(title)
}

/// `font-family` declarations, first family of each, deduplicated; at most `limit` of them.
pub(crate) fn font_families(html: &str, limit: usize) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut fonts: Vec<String> = Vec::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find("font-family") {
        let mut i = from + at + "font-family".len();
        while lower.as_bytes().get(i).is_some_and(|b| b.is_ascii_whitespace()) {
            i += 1;
        }
        if lower.as_bytes().get(i) != Some(&b':') {
            from = i;
            continue;
        }
        i += 1;
        let rest = &html[i..];
        let end = rest.find([';', '}', '\n']).unwrap_or(rest.len()).min(200);
        for family in rest[..end].split(',') {
            let family = family.trim().trim_matches(['"', '\''].as_slice()).trim();
            if !family.is_empty() && !fonts.iter().any(|f| f.eq_ignore_ascii_case(family)) {
                fonts.push(family.to_owned());
            }
            if fonts.len() >= limit {
                break;
            }
        }
        if fonts.len() >= limit {
            break;
        }
        from = i + end;
    }
    fonts
}

/// CSS variables with a color or a font value, in the order the page declares them.
fn css_variables(html: &str) -> Vec<(String, String)> {
    let lower = html.to_ascii_lowercase();
    let mut tokens: Vec<(String, String)> = Vec::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find("--") {
        let start = from + at;
        let mut i = start + 2;
        while lower.as_bytes().get(i).is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_') {
            i += 1;
        }
        let name = &html[start..i];
        while lower.as_bytes().get(i).is_some_and(|b| b.is_ascii_whitespace()) {
            i += 1;
        }
        if lower.as_bytes().get(i) != Some(&b':') || name.len() <= 2 {
            from = i.max(start + 2);
            continue;
        }
        i += 1;
        let rest = &html[i..];
        let end = rest.find([';', '}', '\n']).unwrap_or(rest.len()).min(80);
        let value = rest[..end].trim();
        let looks_like_value = value.starts_with('#')
            || value.to_ascii_lowercase().starts_with("rgb")
            || value.to_ascii_lowercase().starts_with("hsl")
            || name.to_ascii_lowercase().contains("font");
        if looks_like_value && !value.is_empty() && !tokens.iter().any(|(n, _)| n == name) {
            tokens.push((name.trim().to_owned(), value.to_owned()));
            if tokens.len() >= MAX_TOKENS {
                break;
            }
        }
        from = i + end;
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<html><head><title>Acme — Tools</title><style>
        :root { --ink: #141414; --paper: #faf7f2; --brand: #8a3b2a; --accent: rgb(138, 59, 42); }
        body { font-family: "Iowan Old Style", Georgia, serif; color: #141414; background: #faf7f2; }
        a { color: #8a3b2a; } p { color: #6b6257; }
    </style></head><body><h1 style="color:#8a3b2a">Hi</h1></body></html>"#;

    #[test]
    fn a_page_yields_its_palette_type_and_tokens() {
        let brand = parse("https://acme.example", PAGE);
        assert_eq!(brand.name, "Acme — Tools");
        assert_eq!(brand.swatch.background, "#faf7f2");
        assert_eq!(brand.swatch.text, "#141414");
        assert_eq!(brand.swatch.accent, "#8a3b2a");
        assert!(brand.brief.contains("--brand: #8a3b2a"), "{}", brand.brief);
        assert!(brand.brief.contains("Iowan Old Style"), "{}", brand.brief);
        assert_eq!(brand.source_url.as_deref(), Some("https://acme.example"));
    }

    #[test]
    fn short_hex_values_are_read_and_words_are_not() {
        let colors = color_counts("#fff and #abc def and #a1b2c3");
        let names: Vec<&str> = colors.iter().map(|(c, _)| c.as_str()).collect();
        assert!(names.contains(&"#ffffff"), "{names:?}");
        assert!(names.contains(&"#aabbcc"), "{names:?}");
        assert!(names.contains(&"#a1b2c3"), "{names:?}");
        assert!(luminance("#ffffff") > 0.99);
        assert!(saturation("#808080") < 0.01);
    }

    #[test]
    fn a_page_without_colors_still_makes_a_system() {
        let brand = parse("https://plain.example", "<html><body>Hello</body></html>");
        assert_eq!(brand.swatch.background, "#ffffff");
        assert_eq!(brand.swatch.text, "#141414");
        assert!(brand.brief.contains("Import:") || brand.brief.contains("Imported from"), "{}", brand.brief);
    }
}
