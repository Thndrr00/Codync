//! A cheap, deterministic check of an artifact's HTML before it is published.
//!
//! It is not a browser and it does not judge taste: it catches the things that make an artifact unusable or
//! inaccessible in the app's viewer, so the bot can fix them in the same turn. Errors mean the file is not an HTML
//! document; warnings are advice. Publishing is never blocked by a warning.

use serde::Serialize;

/// The most issues a publish reports; a file that fails more has bigger problems than a list.
pub const MAX_ISSUES: usize = 20;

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
    if lower.contains("onclick=") || lower.contains("onload=") {
        push(Level::Warning, "inline-handler", "Use addEventListener instead of inline onclick/onload attributes.");
    }
    issues
}

fn has_viewport(lower: &str) -> bool {
    lower.contains("name=\"viewport\"") || lower.contains("name='viewport'") || lower.contains("name=viewport")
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
}
