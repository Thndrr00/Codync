#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/skills.ts`
//! (Apache 2.0): a skill's slug, its SKILL.md frontmatter, how a body is rendered and where the
//! taught marker lives. Only `botInsights` calls this.

use serde_json::{Value, json};

/// A skill's folder, under a bot's workspace.
pub const SKILLS_DIR: &str = ".claude/skills";

/// The file that holds a skill.
pub const SKILL_FILE: &str = "SKILL.md";

/// Marks a skill the bot was taught.
pub const TAUGHT_MARKER: &str = ".appubot-taught";

/// Longest skill slug.
pub const SLUG_MAX: usize = 64;

/// Longest skill description kept as is.
pub const DESCRIPTION_MAX: usize = 1_024;

/// A URL-safe slug of a name: lowercase words joined by `-`.
pub fn slugify(name: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !out.is_empty() && !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

/// A skill's folder name, or why the name is invalid.
pub fn skill_slug(name: &str) -> Result<String, String> {
    let mut slug: String = slugify(name).chars().take(SLUG_MAX).collect();
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        return Err(format!("Invalid skill name: {name}"));
    }
    if !slug.starts_with(|c: char| c.is_ascii_alphanumeric()) {
        return Err(format!("Invalid skill name: {name}"));
    }
    Ok(slug)
}

/// A frontmatter value as one line, safely quoted.
pub fn yaml_string(text: &str) -> String {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    json!(clean).to_string()
}

/// SKILL.md split into its frontmatter and body.
pub struct SkillMd {
    pub name: Option<String>,
    pub description: String,
    pub body: String,
}

/// Parse a SKILL.md's YAML frontmatter (name, description) and body.
pub fn parse_skill_md(raw: &str) -> SkillMd {
    let stripped = raw.strip_prefix("\u{feff}").unwrap_or(raw);
    let mut lines = stripped.lines();
    if lines.next().map(str::trim) != Some("---") {
        return SkillMd { name: None, description: String::new(), body: raw.to_owned() };
    }
    let mut front = Vec::new();
    let mut body = None;
    for line in lines {
        if line.trim() == "---" && body.is_none() {
            body = Some(String::new());
            continue;
        }
        match &mut body {
            Some(text) => {
                text.push_str(line);
                text.push('\n');
            }
            None => front.push(line.to_owned()),
        }
    }
    let Some(body) = body else {
        return SkillMd { name: None, description: String::new(), body: raw.to_owned() };
    };
    let mut name = None;
    let mut description = String::new();
    for line in &front {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim();
        if !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') || key.is_empty() {
            continue;
        }
        let value = unquote(value.trim());
        match key {
            "name" => name = Some(value),
            "description" => description = value,
            _ => {}
        }
    }
    SkillMd { name, description, body: body.trim_start_matches('\n').to_owned() }
}

/// A frontmatter value without its quotes.
fn unquote(value: &str) -> String {
    if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
        if let Ok(parsed) = serde_json::from_str::<String>(value) {
            return parsed;
        }
        return value[1..value.len() - 1].to_owned();
    }
    if value.len() >= 2 && value.starts_with('\'') && value.ends_with('\'') {
        return value[1..value.len() - 1].replace("''", "'");
    }
    value.to_owned()
}

/// A SKILL.md as written: frontmatter with the name and description, then the body.
pub fn render_skill_md(name: &str, description: &str, body: &str) -> String {
    let clean = parse_skill_md(body);
    let description = if description.trim().is_empty() {
        if clean.description.is_empty() { name } else { clean.description.as_str() }
    } else {
        description
    };
    format!("---\nname: {name}\ndescription: {}\n---\n\n{}\n", yaml_string(description), clean.body.trim())
}

/// Where a skill's folder lives.
pub fn skill_dir(workspace: &str, name: &str) -> String {
    format!("{workspace}/{SKILLS_DIR}/{name}")
}

/// Where a skill's file lives.
pub fn skill_path(workspace: &str, name: &str) -> String {
    format!("{}/{SKILL_FILE}", skill_dir(workspace, name))
}

/// Where a taught skill's marker lives.
pub fn taught_marker(workspace: &str, name: &str) -> String {
    format!("{}/{TAUGHT_MARKER}", skill_dir(workspace, name))
}

/// A skill's source: taught by the bot, or the user's own.
pub fn skill_source(has_marker: bool) -> &'static str {
    if has_marker { "taught" } else { "user" }
}

/// A skill row for the card.
pub fn skill_row(name: &str, description: &str, taught: bool, updated_at: u64) -> Value {
    json!({
        "name": name,
        "description": crate::bdots_agent_input::clip(description, DESCRIPTION_MAX),
        "source": skill_source(taught),
        "updatedAt": updated_at,
    })
}

/// Skills ordered newest first.
pub fn sort_newest(rows: &mut [Value]) {
    rows.sort_by_key(|row| std::cmp::Reverse(row["updatedAt"].as_u64().unwrap_or(0)));
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(skills: usize, taught: usize, slug: &str) -> Vec<(&'static str, String)> {
    vec![
        ("skills", count_label(skills)),
        ("taught", count_label(taught)),
        ("slug", slug.to_owned()),
        ("max", count_label(SLUG_MAX)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs() {
        assert_eq!(SKILLS_DIR, ".claude/skills");
        assert_eq!(SKILL_FILE, "SKILL.md");
        assert_eq!(TAUGHT_MARKER, ".appubot-taught");
        assert_eq!(SLUG_MAX, 64);
        assert_eq!(slugify("PDF Tools!"), "pdf-tools");
        assert_eq!(slugify("  Hello   World  "), "hello-world");
        assert_eq!(slugify("a--b"), "a-b");
        assert_eq!(slugify("???"), "");
        assert_eq!(skill_slug("PDF Tools").as_deref(), Ok("pdf-tools"));
        assert_eq!(skill_slug("Útil"), Ok("til".to_owned()));
        assert!(skill_slug("").is_err());
        assert!(skill_slug(&"x".repeat(100)).unwrap().len() <= SLUG_MAX);
        assert_eq!(yaml_string("  two   words "), "\"two words\"");
    }

    #[test]
    fn frontmatter() {
        let raw = "---\nname: pdf-tools\ndescription: \"Fill PDF forms\"\n---\n\nBody here\n";
        let parsed = parse_skill_md(raw);
        assert_eq!(parsed.name.as_deref(), Some("pdf-tools"));
        assert_eq!(parsed.description, "Fill PDF forms");
        assert_eq!(parsed.body.trim(), "Body here");
        let single = parse_skill_md("---\nname: a\ndescription: 'it''s fine'\n---\nbody");
        assert_eq!(single.description, "it's fine");
        let none = parse_skill_md("Just a body");
        assert!(none.name.is_none());
        assert_eq!(none.body, "Just a body");
        let unclosed = parse_skill_md("---\nname: a\nbody");
        assert!(unclosed.name.is_none());
        let bad = parse_skill_md("---\nnot a key: value\nname: ok\n---\nb");
        assert_eq!(bad.name.as_deref(), Some("ok"));
    }

    #[test]
    fn rendering() {
        assert_eq!(
            render_skill_md("pdf-tools", "Fill PDFs", "Do it"),
            "---\nname: pdf-tools\ndescription: \"Fill PDFs\"\n---\n\nDo it\n"
        );
        assert_eq!(render_skill_md("a", "", "b"), "---\nname: a\ndescription: \"a\"\n---\n\nb\n");
        assert_eq!(
            render_skill_md("a", "d", "---\ndescription: from body\n---\nkept"),
            "---\nname: a\ndescription: \"d\"\n---\n\nkept\n"
        );
        assert_eq!(skill_dir("/w", "a"), "/w/.claude/skills/a");
        assert_eq!(skill_path("/w", "a"), "/w/.claude/skills/a/SKILL.md");
        assert_eq!(taught_marker("/w", "a"), "/w/.claude/skills/a/.appubot-taught");
        assert_eq!(skill_source(true), "taught");
        assert_eq!(skill_source(false), "user");
    }

    #[test]
    fn rows() {
        let row = skill_row("pdf-tools", "Fill PDFs", true, 10);
        assert_eq!(row["name"], "pdf-tools");
        assert_eq!(row["source"], "taught");
        let mut rows = vec![skill_row("a", "", false, 1), skill_row("b", "", false, 3)];
        sort_newest(&mut rows);
        assert_eq!(rows[0]["name"], "b");
        assert_eq!(sort_newest(&mut []), ());
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1, "pdf-tools").len(), 4);
    }
}
