//! A cheap, deterministic check of an artifact's HTML before it is published.
//!
//! It is not a browser and it does not judge taste: it catches the things that make an artifact unusable or
//! inaccessible in the app's viewer, so the bot can fix them in the same turn. Errors mean the file is not an HTML
//! document; warnings are advice. Publishing is never blocked by a warning.

use super::catalog::System;
use serde::Serialize;

/// The most issues a publish reports; a file that fails more has bigger problems than a list.
pub const MAX_ISSUES: usize = 20;

/// Font families that name a generic family rather than a brand font, or that never reach CSS as a family.
const GENERIC_FONTS: [&str; 18] = [
    "serif",
    "sans-serif",
    "monospace",
    "cursive",
    "fantasy",
    "system-ui",
    "ui-sans-serif",
    "ui-serif",
    "ui-monospace",
    "ui-rounded",
    "math",
    "emoji",
    "fangsong",
    "inherit",
    "initial",
    "unset",
    "revert",
    "revert-layer",
];

/// The colors and font families one brand allows, normalized for comparison.
#[derive(Clone, Debug)]
pub struct Brand {
    /// Lowercase `#rrggbb` values the palette carries.
    colors: Vec<String>,
    /// Lowercase family names, without quotes.
    fonts: Vec<String>,
    /// The system's name, for the message that says what the value isn't part of.
    name: String,
}

impl Brand {
    /// The brand a built-in system carries.
    pub fn of(system: &System) -> Self {
        let colors = system
            .tokens
            .colors
            .iter()
            .map(|(_, value)| *value)
            .chain([system.swatch.background, system.swatch.surface, system.swatch.text, system.swatch.accent])
            .filter_map(|value| hexes(value).into_iter().next())
            .collect();
        Self { colors, fonts: family_names(system), name: system.name.to_owned() }
    }

    /// The brand an imported site carries: its swatch over the default system's type.
    pub fn of_imported(base: &System, name: &str, swatch: &super::custom::Swatch) -> Self {
        let colors = [
            swatch.background.as_str(),
            swatch.surface.as_str(),
            swatch.text.as_str(),
            swatch.accent.as_str(),
            super::tokens::on_accent(&swatch.accent).as_str(),
        ]
        .into_iter()
        .filter_map(|value| hexes(value).into_iter().next())
        .collect();
        Self { colors, fonts: family_names(base), name: name.to_owned() }
    }
}

/// Every font family a system's stacks name, lowercase and without quotes.
fn family_names(system: &System) -> Vec<String> {
    let mut fonts = Vec::new();
    for (name, value) in system.tokens.type_scale {
        if !name.starts_with("font-") {
            continue;
        }
        for family in value.split(',') {
            let family = family.trim().trim_matches(['"', '\'']).trim().to_ascii_lowercase();
            if !family.is_empty() && !fonts.contains(&family) {
                fonts.push(family);
            }
        }
    }
    fonts
}

/// What an artifact uses that its brand doesn't allow: hex colors outside the palette and font
/// families outside the system's stacks. The accessibility checks of [`check`] stay separate.
pub fn check_brand(html: &str, system: &System) -> Vec<Issue> {
    brand_issues(html, &Brand::of(system))
}

/// [`check_brand`] against a brand that may be an imported site.
pub fn brand_issues(html: &str, brand: &Brand) -> Vec<Issue> {
    let mut issues = Vec::new();
    let mut push = |rule, message: String| {
        if issues.len() < MAX_ISSUES {
            issues.push(Issue { level: Level::Warning, rule, message });
        }
    };
    for color in unique(hexes(html)) {
        if !brand.colors.contains(&color) {
            push(
                "off-palette-color",
                format!("{color} isn't in {}'s palette; use a color from tokens.css.", brand.name),
            );
        }
        if issues.len() >= MAX_ISSUES {
            return issues;
        }
    }
    for font in unique(font_families(html)) {
        let generic = GENERIC_FONTS.contains(&font.as_str()) || font.starts_with("var(");
        if !generic && !brand.fonts.contains(&font) {
            push("off-brand-font", format!("{font} isn't in {}'s font stacks; use one of its families.", brand.name));
        }
        if issues.len() >= MAX_ISSUES {
            break;
        }
    }
    issues
}

fn unique(values: Vec<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for value in values {
        if !kept.contains(&value) {
            kept.push(value);
        }
    }
    kept
}

/// Every CSS color in `text`, as lowercase `#rrggbb` (alpha dropped).
pub(crate) fn hexes(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'#' || index > 0 && (bytes[index - 1].is_ascii_alphanumeric() || bytes[index - 1] == b'&') {
            index += 1;
            continue;
        }
        let start = index + 1;
        let mut end = start;
        while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
            end += 1;
        }
        // A CSS color is 3, 4, 6 or 8 digits; a longer run is an id or a hash, not a color.
        if matches!(end - start, 3 | 4 | 6 | 8) {
            found.push(normalize(&text[start..end]));
        }
        index = end.max(index + 1);
    }
    found
}

/// `#abc` → `#aabbcc`, `#abcd` → `#aabbcc`, `#aabbccdd` → `#aabbcc`.
fn normalize(digits: &str) -> String {
    let digits = digits.to_ascii_lowercase();
    match digits.len() {
        3 | 4 => {
            let mut value = String::from("#");
            for character in digits.chars().take(3) {
                value.push(character);
                value.push(character);
            }
            value
        }
        _ => format!("#{}", &digits[..6]),
    }
}

/// The palette a `tokens.css` declares: each `--color-*` property and its `#rrggbb` value.
pub(crate) fn token_colors(css: &str) -> Vec<(String, String)> {
    let mut colors = Vec::new();
    for line in css.lines() {
        let Some(rest) = line.trim().strip_prefix("--") else { continue };
        let Some((name, value)) = rest.split_once(':') else { continue };
        let value = value.trim().trim_end_matches(';').trim();
        if let Some(hex) = hexes(value).into_iter().next() {
            colors.push((format!("--{}", name.trim()), hex));
        }
    }
    colors
}

/// Every `font-family` declaration's families, lowercase and without quotes.
fn font_families(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut families = Vec::new();
    let mut from = 0;
    while let Some(found) = lower[from..].find("font-family") {
        let start = from + found + "font-family".len();
        let Some(colon) = lower[start..].find(':') else { break };
        let value_start = start + colon + 1;
        let end = lower[value_start..].find([';', '}']).map_or(lower.len(), |offset| value_start + offset);
        for family in html[value_start..end].split(',') {
            let family = family.trim().trim_matches(['"', '\'']).trim().to_ascii_lowercase();
            if !family.is_empty() {
                families.push(family);
            }
        }
        from = end.max(value_start);
    }
    families
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Error,
    Warning,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    pub level: Level,
    pub rule: &'static str,
    pub message: String,
}

/// What is wrong with `html`, most useful first. Empty when the document looks sound.
pub fn check(html: &str) -> Vec<Issue> {
    let lower = html.to_lowercase();
    let mut issues = Vec::new();
    let mut push = |level, rule, message: &str| {
        if issues.len() < MAX_ISSUES {
            issues.push(Issue { level, rule, message: message.to_owned() });
        }
    };

    if html.trim().is_empty() {
        push(Level::Error, "empty", "The artifact is empty.");
        return issues;
    }
    if !lower.contains("<html") {
        push(Level::Error, "no-html", "The file has no <html> element, so the viewer can't render it as a page.");
        return issues;
    }
    if !lower.contains("<!doctype html") {
        push(Level::Warning, "doctype", "Start the file with <!doctype html>.");
    }
    if !lower.contains("<body") {
        push(Level::Warning, "body", "The page has no <body>.");
    }
    if !lower.contains("lang=") {
        push(Level::Warning, "lang", "Set lang on <html> (for example lang=\"en\") so screen readers pronounce it.");
    }
    if !has_viewport(&lower) {
        push(
            Level::Warning,
            "viewport",
            "Add <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">.",
        );
    }
    if !lower.contains("<title") {
        push(Level::Warning, "title", "Give the page a <title>: the viewer and shared links use it.");
    }
    for tag in tags(&lower, "<img") {
        if !tag.contains("alt=") {
            push(Level::Warning, "img-alt", "An <img> has no alt text; write alt=\"\" for decoration.");
            break;
        }
    }
    if ["href=\"#\"", "href='#'", "href=\"\"", "href=''"].iter().any(|dead| lower.contains(dead)) {
        push(
            Level::Warning,
            "dead-link",
            "A link goes nowhere (href=\"#\" or empty); remove it or point it somewhere.",
        );
    }
    let outline_off = lower.contains("outline:none") || lower.contains("outline: none");
    if outline_off && !lower.contains(":focus-visible") && !lower.contains(":focus") {
        push(Level::Warning, "focus", "outline: none hides the keyboard focus ring; keep a :focus-visible style.");
    }
    if (lower.contains("animation") || lower.contains("transition")) && !lower.contains("prefers-reduced-motion") {
        push(Level::Warning, "motion", "Respect prefers-reduced-motion when the page animates.");
    }
    for tag in small_targets(&lower) {
        push(
            Level::Warning,
            "touch-target",
            &format!(
                "A {tag} rule makes a tap target under 44px on one side; every button, link and input needs at least 44px, padding included."
            ),
        );
    }
    if lower.contains("onclick=") || lower.contains("onload=") {
        push(Level::Warning, "inline-handler", "Use addEventListener instead of inline onclick/onload attributes.");
    }
    issues
}

fn has_viewport(lower: &str) -> bool {
    lower.contains("name=\"viewport\"") || lower.contains("name='viewport'") || lower.contains("name=viewport")
}

/// The tappable tags whose CSS box stays under 44px on an axis even after its padding: a fingernail-sized
/// button, link or field is unusable on a phone. Only plain pixel declarations are measured; a size or a
/// padding this check can't read (a percentage, `auto`, a token) is left alone rather than guessed at.
fn small_targets(lower: &str) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = Vec::new();
    for block in style_blocks(lower) {
        for (selector, body) in css_rules(block) {
            let Some(tag) = tapped_tag(selector) else { continue };
            if found.contains(&tag) {
                continue;
            }
            let Some((vertical, horizontal)) = padding(body) else { continue };
            let height = declaration(body, "height").and_then(px);
            let width = declaration(body, "width").and_then(px);
            let short_height = height.is_some_and(|height| height + vertical < 44.0);
            let short_width = width.is_some_and(|width| width + horizontal < 44.0);
            if short_height || short_width {
                found.push(tag);
            }
        }
    }
    found
}

/// The contents of every `<style>` block, lowercased with the rest of the document.
fn style_blocks(lower: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let mut from = 0;
    while let Some(open) = lower[from..].find("<style") {
        let open = from + open;
        let Some(header) = lower[open..].find('>') else { break };
        let start = open + header + 1;
        let Some(end) = lower[start..].find("</style>") else { break };
        blocks.push(&lower[start..start + end]);
        from = start + end + "</style>".len();
    }
    blocks
}

/// The `(selector, declarations)` pairs in one stylesheet, skipping at-rule wrappers such as `@media`.
fn css_rules(css: &str) -> Vec<(&str, &str)> {
    let bytes = css.as_bytes();
    let mut rules = Vec::new();
    let mut open: Vec<(usize, usize)> = Vec::new();
    let mut last = 0;
    for (at, byte) in bytes.iter().copied().enumerate() {
        match byte {
            b'{' => {
                open.push((last, at));
                last = at + 1;
            }
            b'}' => {
                if let Some((selector_start, body_start)) = open.pop() {
                    let selector = css[selector_start..body_start].trim();
                    if !selector.starts_with('@') {
                        rules.push((selector, &css[body_start + 1..at]));
                    }
                }
                last = at + 1;
            }
            _ => {}
        }
    }
    rules
}

/// The element tag a selector styles, when it is one of the tappable ones. The subject of each
/// comma-separated selector is the last compound (`button svg` styles the svg, not the button), and
/// `.button` or `#a` are classes and ids, not tags.
fn tapped_tag(selector: &str) -> Option<&'static str> {
    selector.split(',').find_map(|part| {
        let subject = part.rsplit(|c: char| c.is_whitespace() || matches!(c, '>' | '+' | '~')).next().unwrap_or(part);
        tagged(subject)
    })
}

/// The tappable tag in one compound selector, if any.
fn tagged(subject: &str) -> Option<&'static str> {
    let lower = subject.to_ascii_lowercase();
    for tag in ["button", "input", "a"] {
        let mut from = 0;
        while let Some(found) = lower[from..].find(tag) {
            let at = from + found;
            let end = at + tag.len();
            let before = lower[..at].chars().next_back();
            let after = lower[end..].chars().next();
            let starts = before.is_none_or(|c| !(c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | '#')));
            let ends = after.is_none_or(|c| !(c.is_alphanumeric() || matches!(c, '-' | '_')));
            if starts && ends {
                return Some(tag);
            }
            from = end;
        }
    }
    None
}

/// A hex-free name/value pair from a declaration block.
fn declaration<'a>(body: &'a str, name: &str) -> Option<&'a str> {
    body.split(';').find_map(|declaration| {
        let (property, value) = declaration.split_once(':')?;
        (property.trim() == name).then(|| value.trim().trim_end_matches("!important").trim())
    })
}

/// A pixel length; `0` without a unit counts, anything the check can't measure is `None`.
fn px(value: &str) -> Option<f32> {
    let value = value.trim();
    if value == "0" {
        return Some(0.0);
    }
    value.strip_suffix("px")?.trim().parse().ok()
}

/// The vertical and horizontal padding a block gives its box, `None` when any part isn't a pixel value.
fn padding(body: &str) -> Option<(f32, f32)> {
    if let Some(value) = declaration(body, "padding") {
        let parts: Vec<f32> = value.split_whitespace().map(px).collect::<Option<_>>()?;
        return match parts.as_slice() {
            [] => Some((0.0, 0.0)),
            [all] => Some((all * 2.0, all * 2.0)),
            [block, inline] => Some((block * 2.0, inline * 2.0)),
            [top, inline, bottom] => Some((top + bottom, inline * 2.0)),
            [top, right, bottom, left, ..] => Some((top + bottom, right + left)),
        };
    }
    let side = |name: &str| -> Option<f32> {
        match declaration(body, name) {
            Some(value) => px(value),
            None => Some(0.0),
        }
    };
    Some((side("padding-top")? + side("padding-bottom")?, side("padding-left")? + side("padding-right")?))
}

/// Each occurrence of `name` up to its closing `>`, lowercased.
fn tags<'a>(html: &'a str, name: &'a str) -> impl Iterator<Item = &'a str> {
    html.match_indices(name).map(move |(at, _)| {
        let rest = &html[at..];
        let end = rest.find('>').map_or(rest.len(), |i| i + 1);
        &rest[..end]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"<!doctype html>
<html lang="en"><head><meta name="viewport" content="width=device-width, initial-scale=1"><title>Q3</title></head>
<body><img src="a.png" alt="A chart"><a href="/more">More</a></body></html>"#;

    fn rules(html: &str) -> Vec<&'static str> {
        check(html).into_iter().map(|issue| issue.rule).collect()
    }

    #[test]
    fn a_sound_document_has_nothing_to_say() {
        assert!(check(GOOD).is_empty(), "{:?}", check(GOOD));
    }

    #[test]
    fn a_fragment_is_an_error_not_a_page() {
        let issues = check("<div>hello</div>");
        assert_eq!(issues.len(), 1);
        assert_eq!((issues[0].level, issues[0].rule), (Level::Error, "no-html"));
        assert_eq!(check("  ")[0].rule, "empty");
    }

    #[test]
    fn the_head_and_the_language_are_advice() {
        let found = rules("<html><body>hi</body></html>");
        for rule in ["doctype", "lang", "viewport", "title"] {
            assert!(found.contains(&rule), "{rule} missing from {found:?}");
        }
    }

    #[test]
    fn images_links_focus_and_motion_are_advice() {
        let html = r##"<!doctype html><html lang="en"><head><title>t</title>
            <meta name="viewport" content="width=device-width"><style>
            a { outline: none; animation: fade 1s }
            </style></head><body><img src="x"><a href="#">x</a></body></html>"##;
        let found = rules(html);
        for rule in ["img-alt", "dead-link", "focus", "motion"] {
            assert!(found.contains(&rule), "{rule} missing from {found:?}");
        }
        let reduced = html.replace(
            "animation: fade 1s",
            "animation: fade 1s}\n@media (prefers-reduced-motion: reduce) { a { animation: none }",
        );
        assert!(!rules(&reduced).contains(&"motion"), "reduced motion is accepted");
    }

    #[test]
    fn the_list_stops_at_the_cap() {
        let many = format!("<html><body>{}</body></html>", "<img>".repeat(MAX_ISSUES + 5));
        assert!(check(&many).len() <= MAX_ISSUES);
    }

    #[test]
    fn a_tap_target_under_44px_is_flagged_unless_its_padding_reaches_it() {
        let html = r##"<!doctype html><html lang="en"><head><title>t</title>
            <meta name="viewport" content="width=device-width"><style>
            button { height: 24px; padding: 0 }
            button svg { width: 20px; height: 20px }
            input { height: 32px; padding: 8px 12px }
            .pill { height: 20px }
            </style></head><body><button>Go</button><a href="/more">More</a><input></body></html>"##;
        let found = rules(html);
        let targets: Vec<&str> = found.into_iter().filter(|rule| *rule == "touch-target").collect();
        assert_eq!(targets.len(), 1, "the button is short; the padded input is fine: {targets:?}");

        let roomy = html.replace("button { height: 24px; padding: 0 }", "button { height: 44px }");
        assert!(!rules(&roomy).contains(&"touch-target"), "44px is enough");

        let token_padded =
            html.replace("button { height: 24px; padding: 0 }", "button { height: 24px; padding: var(--space-base) }");
        assert!(
            !rules(&token_padded).contains(&"touch-target"),
            "a padding this check can't measure is not a reason to flag"
        );
    }

    #[test]
    fn the_palette_and_the_system_fonts_are_accepted() {
        let system = crate::design::get("neutral").expect("the default system");
        let html = r#"<html><head><style>body { color: #141414; background: #ffffff;
            font-family: ui-sans-serif, -apple-system, "Segoe UI", Roboto, Helvetica, Arial; }</style></head>
            <body><strong style="color:#000">Hi</strong></body></html>"#;
        assert!(check_brand(html, system).is_empty(), "{:?}", check_brand(html, system));
    }

    #[test]
    fn a_color_outside_the_palette_and_a_foreign_font_are_flagged() {
        let system = crate::design::get("neutral").expect("the default system");
        let html = r#"<html><head><style>h1 { color: #ff4d00; font-family: "Comic Sans MS", sans-serif; }
            p { color: #ABC; }</style></head><body></body></html>"#;
        let issues = check_brand(html, system);
        let palette = issues.iter().find(|issue| issue.rule == "off-palette-color").expect("a color issue");
        assert!(palette.message.contains("#ff4d00"), "{}", palette.message);
        assert!(issues.iter().any(|issue| issue.rule == "off-palette-color" && issue.message.contains("#aabbcc")));
        let font = issues.iter().find(|issue| issue.rule == "off-brand-font").expect("a font issue");
        assert!(font.message.contains("comic sans ms"), "{}", font.message);
        assert!(!issues.iter().any(|issue| issue.message.contains("sans-serif")), "a generic family is fine");
    }

    #[test]
    fn token_colors_are_read_from_the_sheet() {
        let system = crate::design::get("neutral").expect("the default system");
        let colors = token_colors(&crate::design::tokens::css(system));
        assert!(colors.iter().any(|(name, value)| name == "--color-accent" && value == "#000000"), "{colors:?}");
        assert!(colors.iter().all(|(_, value)| value.starts_with('#') && value.len() == 7), "{colors:?}");
    }
}
