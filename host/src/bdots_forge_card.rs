#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/views/github.ts`: forge card sections, row
//! highlighting and safe opening. GitHub data helpers come from `bdots_github`. Only `botInsights`
//! calls this.

use serde_json::{Value, json};

/// Accent colour of the GitHub card (GITHUB_RED).
pub const GITHUB_RED: &str = "#F4505E";

/// Forge providers the card can open.
pub const FORGE_PROVIDERS: [&str; 3] = ["github", "gitlab", "gitea"];

/// Sections a forge card can show (GitHubSection).
pub const FORGE_SECTIONS: [&str; 4] = ["myPRs", "toReview", "mainCI", "activity"];

/// Default card title.
pub const DEFAULT_TITLE: &str = "GitHub";

/// Bridge command used to open a link for a provider.
pub fn open_command(provider: &str) -> &'static str {
    match provider {
        "gitlab" => "open_gitlab_url",
        "gitea" => "open_gitea_url",
        _ => "open_url",
    }
}

/// Whether a provider is known.
pub fn is_forge_provider(provider: &str) -> bool {
    FORGE_PROVIDERS.contains(&provider)
}

/// URL safe to open, or `None` (open uses safeGitHubUrl for GitHub).
pub fn safe_open_url(provider: &str, url: &str) -> Option<&str> {
    if provider == "github" {
        crate::bdots_github::safe_github_url(url)
    } else if is_forge_provider(provider) && !url.is_empty() {
        Some(url)
    } else {
        None
    }
}

/// Number of rows in a list root (listRows).
pub fn list_rows(root: &Value) -> usize {
    let list = root.get(".gh-list").or_else(|| root.get("list")).or_else(|| root.as_array())?;
    if let Some(array) = list.as_array() {
        array.len()
    } else if let Some(object) = list.as_object() {
        object.len()
    } else {
        0
    }
}

/// Selected rows after a highlight (highlightRow).
pub fn highlight_rows(count: usize, selection: Option<usize>, reveal: bool) -> Value {
    let mut rows = vec![false; count];
    if let Some(index) = selection {
        if index < count {
            rows[index] = true;
        }
    }
    let scroll = if reveal { selection.filter(|index| *index < count) } else { None };
    json!({"rows": rows, "scroll": scroll})
}

/// Class of a row in a list.
pub fn row_class(selected: bool) -> &'static str {
    if selected { "row selected" } else { "row" }
}

/// Class of the list container, based on its length.
pub fn list_class(rows: usize) -> &'static str {
    if rows > 3 { "gh-list fade" } else { "gh-list" }
}

/// Whether a row can be opened (openRow).
pub fn can_open_row(rows: usize, index: Option<usize>) -> bool {
    index.is_some_and(|index| index < rows)
}

/// Selected section for a provider, defaulting to `myPRs` (openSections).
pub fn open_section(sections: &Value, provider: &str) -> &'static str {
    sections[provider].as_str().filter(|section| FORGE_SECTIONS.contains(section)).unwrap_or("myPRs")
}

/// Sections after a provider changes selection.
pub fn set_section(sections: &Value, provider: &str, section: &str) -> Value {
    let mut out = sections.clone();
    if let Some(object) = out.as_object_mut() {
        object.insert(provider.to_owned(), Value::String(section.to_owned()));
    }
    out
}

/// Refresh argument sent when a section is shown.
pub fn refresh_kind(section: &str) -> &'static str {
    if section == "activity" { "activity" } else { "pulse" }
}

/// Title of a forge card.
pub fn card_title(options: &Value) -> &str {
    options["title"].as_str().filter(|title| !title.is_empty()).unwrap_or(DEFAULT_TITLE)
}

/// Accent colour of a forge card.
pub fn card_color(options: &Value) -> &str {
    options["color"].as_str().filter(|color| !color.is_empty()).unwrap_or(GITHUB_RED)
}

/// Number of mini contribution squares shown (miniRow).
pub fn mini_row_days() -> usize {
    7
}

/// A stat button's text values.
pub fn stat_button(label: &str, value: &str) -> Value {
    json!({"label": label, "value": value, "class": "int-stat gh-stat"})
}

/// Short repository name, reusing the shared formatter.
pub fn short_repo(repo: &str) -> &str {
    crate::bdots_github::short_repo(repo)
}

/// Profile URL, reusing the shared formatter.
pub fn profile_url(login: &str) -> String {
    crate::bdots_github::profile_url(login)
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(provider: &str, rows: usize, section: &str) -> Vec<(&'static str, String)> {
    vec![
        ("provider", provider.to_owned()),
        ("rows", count_label(rows)),
        ("section", section.to_owned()),
        ("refresh", refresh_kind(section).to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn providers_and_urls() {
        assert_eq!(GITHUB_RED, "#F4505E");
        assert_eq!(FORGE_PROVIDERS.len(), 3);
        assert_eq!(FORGE_SECTIONS.len(), 4);
        assert_eq!(DEFAULT_TITLE, "GitHub");
        assert_eq!(open_command("gitlab"), "open_gitlab_url");
        assert_eq!(open_command("gitea"), "open_gitea_url");
        assert_eq!(open_command("github"), "open_url");
        assert!(is_forge_provider("gitea"));
        assert!(!is_forge_provider("bitbucket"));
        assert_eq!(safe_open_url("github", "https://github.com/codync"), Some("https://github.com/codync"));
        assert_eq!(safe_open_url("github", "https://evil.test"), None);
        assert_eq!(safe_open_url("gitlab", "https://gitlab.test/x"), Some("https://gitlab.test/x"));
        assert_eq!(safe_open_url("github", ""), None);
    }

    #[test]
    fn rows_and_sections() {
        let root = json!({".gh-list":[{"id":1},{"id":2},{"id":3},{"id":4}]});
        assert_eq!(list_rows(&root), 4);
        assert_eq!(list_rows(&json!({})), 0);
        let selected = highlight_rows(4, Some(2), true);
        assert_eq!(selected["rows"], json!([false, false, true, false]));
        assert_eq!(selected["scroll"], 2);
        assert!(highlight_rows(4, Some(2), false)["scroll"].is_null());
        assert_eq!(row_class(true), "row selected");
        assert_eq!(list_class(4), "gh-list fade");
        assert_eq!(list_class(2), "gh-list");
        assert!(can_open_row(4, Some(3)));
        assert!(!can_open_row(4, Some(4)));
        assert!(!can_open_row(4, None));
        assert_eq!(open_section(&json!({}), "github"), "myPRs");
        assert_eq!(open_section(&json!({"github":"activity"}), "github"), "activity");
        assert_eq!(open_section(&json!({"github":"bogus"}), "github"), "myPRs");
        let sections = set_section(&json!({}), "github", "mainCI");
        assert_eq!(open_section(&sections, "github"), "mainCI");
        assert_eq!(refresh_kind("activity"), "activity");
        assert_eq!(refresh_kind("myPRs"), "pulse");
    }

    #[test]
    fn presentation() {
        let options = json!({"title":"GitLab","color":"#FC6D26"});
        assert_eq!(card_title(&options), "GitLab");
        assert_eq!(card_color(&options), "#FC6D26");
        assert_eq!(card_title(&json!({})), "GitHub");
        assert_eq!(card_color(&json!({})), GITHUB_RED);
        assert_eq!(mini_row_days(), 7);
        assert_eq!(stat_button("PRs", "3")["value"], "3");
        assert_eq!(short_repo("codync/host"), "host");
        assert!(profile_url("octocat").contains("octocat"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary("github", 4, "activity").len(), 4);
    }
}
