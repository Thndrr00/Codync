//! The two documents a brand kit generates: the compact brief a bot hears and the `DESIGN.md` a
//! person or an agent reads. Both come from the same resolved tokens, so they can't disagree.

use super::MAX_BRIEF;
use super::kits::Kit;
use super::tokens::Resolved;

/// The rules the kit teaches, falling back to its base system's `Rules:` line and then to one
/// sentence about the palette.
pub(super) fn rules(kit: &Kit, base_brief: Option<&str>) -> Vec<String> {
    if !kit.rules.is_empty() {
        return kit.rules.clone();
    }
    if let Some(line) = base_brief
        .and_then(|brief| brief.lines().find(|line| line.starts_with("Rules:")))
        .map(|line| line.trim_start_matches("Rules:").trim())
        .filter(|line| !line.is_empty())
    {
        return vec![line.to_owned()];
    }
    vec!["Use this palette and type only; the accent marks actions and emphasis, never decoration.".into()]
}

/// The compact brief added to a bot's profile.
pub(super) fn brief(kit: &Kit, tokens: &Resolved, rules: &[String]) -> String {
    let color = |name: &str, fallback: &str| tokens.color(name).unwrap_or(fallback).to_owned();
    let value = |group: &[(String, String)], name: &str, fallback: &str| {
        group.iter().find(|(token, _)| token.as_str() == name).map_or(fallback, |(_, value)| value.as_str()).to_owned()
    };
    let mut brief = format!(
        "Brand kit: {} ({}). Follow it for anything visual you make (HTML artifacts, slides, emails, image briefs) unless the user's own brand says otherwise.\n",
        kit.name, kit.id
    );
    if !kit.description.is_empty() {
        brief.push_str(&kit.description);
        brief.push('\n');
    }
    brief.push_str(&format!(
        "Palette: background {}; surface {}; text {}; secondary {}; border {}; accent {}; on accent {}.\n",
        color("color-background", "#ffffff"),
        color("color-surface", "#f4f4f4"),
        color("color-text", "#141414"),
        color("color-text-secondary", "#6b6b6b"),
        color("color-border", "#e6e6e6"),
        color("color-accent", "#000000"),
        color("color-on-accent", "#ffffff"),
    ));
    brief.push_str(&format!(
        "Type: heading {}; body {}; body {}/{}; headings {} with tracking {}.\n",
        value(&tokens.type_scale, "font-heading", "ui-sans-serif, sans-serif"),
        value(&tokens.type_scale, "font-body", "ui-sans-serif, sans-serif"),
        value(&tokens.type_scale, "text-body-size", "15px"),
        value(&tokens.type_scale, "text-body-leading", "1.55"),
        value(&tokens.type_scale, "weight-heading", "600"),
        value(&tokens.type_scale, "tracking-heading", "-0.02em"),
    ));
    brief.push_str(&format!("Shape: {}.\n", pairs(&tokens.shape, "radius-sm", "6px")));
    brief.push_str(&format!("Layout: {}.\n", pairs(&tokens.layout, "space-base", "8px")));
    if !kit.fonts.is_empty() {
        let fonts: Vec<String> = kit
            .fonts
            .iter()
            .map(|font| {
                let status = super::font::status(&font.family);
                if status.available {
                    format!("{} ({}, installed)", font.family, font.role)
                } else {
                    format!("{} ({}, not installed; use {})", font.family, font.role, status.fallback)
                }
            })
            .collect();
        brief.push_str(&format!("Fonts: {}.\n", fonts.join("; ")));
    }
    if !kit.logos.is_empty() {
        let logos: Vec<String> = kit.logos.iter().take(4).map(|logo| format!("{} {}", logo.kind, logo.url)).collect();
        let more = kit.logos.len().saturating_sub(logos.len());
        brief.push_str(&format!(
            "Logos: {}{}. Logos belong to their owners; check their terms before shipping one.\n",
            logos.join("; "),
            if more > 0 { format!("; and {more} more") } else { String::new() }
        ));
    }
    brief.push_str(&format!("Rules: {}.\n", rules.join("; ")));
    if brief.len() > MAX_BRIEF {
        let mut end = MAX_BRIEF;
        while !brief.is_char_boundary(end) {
            end -= 1;
        }
        brief.truncate(end);
    }
    brief
}

/// `DESIGN.md`: the brand as a document a person or an agent reads, with the same values the
/// token sheet carries.
pub(super) fn design_md(kit: &Kit, tokens: &Resolved, rules: &[String]) -> String {
    let logos: Vec<(String, String)> = kit.logos.iter().map(|logo| (logo.kind.clone(), logo.url.clone())).collect();
    let fonts: Vec<String> = kit.fonts.iter().map(font_line).collect();
    render(&kit.name, &kit.description, kit.source_url.as_deref(), tokens, &logos, &fonts, rules)
}

/// `DESIGN.md` for a system that isn't a brand kit, used by `exportBrandKit` too.
pub(super) fn system_md(
    name: &str,
    description: &str,
    tokens: &Resolved,
    logos: &[(String, String)],
    fonts: &[String],
    rules: &[String],
) -> String {
    render(name, description, None, tokens, logos, fonts, rules)
}

fn font_line(font: &super::kits::Font) -> String {
    let status = super::font::status(&font.family);
    if status.available {
        format!("**{}** ({}, installed)", font.family, font.role)
    } else {
        format!("**{}** ({}, not installed; use {})", font.family, font.role, status.fallback)
    }
}

fn render(
    name: &str,
    description: &str,
    source: Option<&str>,
    tokens: &Resolved,
    logos: &[(String, String)],
    fonts: &[String],
    rules: &[String],
) -> String {
    let mut md = format!("# {name}\n\n");
    if !description.is_empty() {
        md.push_str(description);
        md.push_str("\n\n");
    }
    if let Some(source) = source {
        md.push_str(&format!("Source: <{source}>.\n\n"));
    }
    md.push_str("Generated by Codync. `tokens.css` carries the same values as CSS custom properties.\n\n");
    table(&mut md, "Colors", &tokens.colors);
    table(&mut md, "Typography", &tokens.type_scale);
    table(&mut md, "Shape", &tokens.shape);
    table(&mut md, "Layout", &tokens.layout);
    md.push_str("## Logos\n\n");
    if logos.is_empty() {
        md.push_str("No logo is listed; add the mark by hand.\n\n");
    } else {
        for (kind, url) in logos {
            md.push_str(&format!("- **{kind}**: {url}\n"));
        }
        md.push('\n');
    }
    md.push_str("## Fonts\n\n");
    if fonts.is_empty() {
        md.push_str("No font is listed; the design system's type is used.\n\n");
    } else {
        for font in fonts {
            md.push_str(&format!("- {font}\n"));
        }
        md.push('\n');
    }
    md.push_str("## Rules\n\n");
    for rule in rules {
        md.push_str(&format!("- {rule}\n"));
    }
    md.push_str(
        "\n## Using this kit\n\nApply it to a bot in Codync so its artifacts, slides and emails follow it. \
         The bot is told the palette, type, shape, layout and rules as part of its profile.\n\n",
    );
    md.push_str(super::assets::WARNING);
    md.push('\n');
    md
}

fn table(md: &mut String, title: &str, group: &[(String, String)]) {
    md.push_str(&format!("## {title}\n\n| Token | Value |\n| --- | --- |\n"));
    for (token, value) in group {
        md.push_str(&format!("| `--{token}` | `{}` |\n", cell(value)));
    }
    md.push('\n');
}

fn cell(value: &str) -> String {
    value.replace('|', "\\|").replace('\n', " ")
}

/// A group as `token value; token value`, its first eight values.
fn pairs(group: &[(String, String)], fallback: &str, value: &str) -> String {
    if group.is_empty() {
        return format!("{fallback} {value}");
    }
    group.iter().take(8).map(|(token, value)| format!("{token} {value}")).collect::<Vec<_>>().join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::SYSTEMS;
    use crate::design::kits::{Font, Logo};
    use crate::design::tokens::Patch;

    fn kit() -> Kit {
        Kit {
            id: "kit-acme-1a2b".into(),
            name: "Acme".into(),
            description: "The site and the deck".into(),
            source_url: Some("https://acme.example".into()),
            base: "neutral".into(),
            overrides: Patch::default(),
            dark: Patch::default(),
            rules: vec!["Use the accent for actions only.".into()],
            logos: vec![Logo { kind: "icon".into(), url: "https://acme.example/favicon.ico".into() }],
            fonts: vec![Font { family: "Inter".into(), role: "heading".into() }],
            created_at: 1,
            updated_at: 1,
        }
    }

    fn tokens() -> Resolved {
        tokens::Resolved::of(&SYSTEMS[0])
    }

    #[test]
    fn the_document_names_the_palette_logos_fonts_rules_and_license() {
        let md = design_md(&kit(), &tokens(), &rules(&kit(), None));
        assert!(md.starts_with("# Acme\n"));
        assert!(md.contains("| `--color-background` |"));
        assert!(md.contains("https://acme.example/favicon.ico"));
        assert!(md.contains("**Inter** (heading"));
        assert!(md.contains("- Use the accent for actions only."));
        assert!(md.contains("trademark"));
    }

    #[test]
    fn a_kit_without_rules_inherits_its_bases_rule_line() {
        let mut kit = kit();
        kit.rules.clear();
        let base = "Design system: Neutral\nRules: keep body text at 4.5:1 or better.";
        assert_eq!(rules(&kit, Some(base)), ["keep body text at 4.5:1 or better."]);
        assert!(rules(&kit, None)[0].contains("accent marks actions"));
    }

    #[test]
    fn the_brief_stays_under_the_host_cap_and_names_the_fonts_and_logos() {
        let mut kit = kit();
        kit.rules = (0..20).map(|n| format!("Rule {n} with enough words to take space in the brief")).collect();
        let brief = brief(&kit, &tokens(), &rules(&kit, None));
        assert!(brief.len() <= MAX_BRIEF);
        assert!(brief.contains("Fonts: Inter"));
        assert!(brief.contains("https://acme.example/favicon.ico"));
        assert!(brief.contains("Rules: Rule 0"));
    }
}
