#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/composioDirectory.ts` (Apache 2.0): the apps directory
//! (Composio's toolkits) — how an app signs in, what its description reads like, the category
//! names in title case, and the split between the apps a page lists and those it leaves out.
//!
//! `bdots_apps_directory` already covers the directory's own card; this adds the toolkit side.
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// Composio's own placeholder app and its meta toolkit: never listed.
pub const HIDDEN_TOOLKITS: [&str; 2] = ["test_app", "composio"];

/// Schemes whose value a person types into a form, most common first.
pub const KEY_SCHEMES: [&str; 4] = ["API_KEY", "BEARER_TOKEN", "BASIC", "BASIC_WITH_JWT"];

/// OAuth schemes, including the ones Composio registers the client for.
pub const OAUTH_SCHEMES: [&str; 4] = ["OAUTH2", "OAUTH1", "DCR_OAUTH", "CIMD_OAUTH"];

/// Words a category name keeps in capitals.
pub const ACRONYMS: [&str; 16] =
    ["ai", "api", "apis", "crm", "erp", "hr", "it", "iot", "ml", "seo", "sms", "saas", "ui", "ux", "bi", "cms"];

/// The longest description kept before an ellipsis.
pub const DESCRIPTION_MAX: usize = 200;

/// The most pages of toolkits read.
pub const DIRECTORY_PAGES_MAX: usize = 10;

/// The page size asked for.
pub const DIRECTORY_PAGE_SIZE: usize = 1_000;

/// Small words a title-cased name keeps lowercase.
pub const SMALL_WORDS: [&str; 11] = ["and", "or", "of", "the", "for", "in", "on", "to", "a", "an", "with"];

/// Whether a toolkit is Composio's placeholder or its meta toolkit.
pub fn is_hidden(slug: &str) -> bool {
    HIDDEN_TOOLKITS.contains(&slug)
}

/// Why an app can't be connected through the app's own sign-in, read off Composio's refusal.
pub fn unavailable_reason(message: &str) -> Option<&'static str> {
    let lower = message.to_lowercase();
    if lower.contains("does not have managed auth") || lower.contains("set up their own auth config") {
        return Some("needs-setup");
    }
    if lower.contains("is retired") || lower.contains("can no longer be connected") {
        return Some("retired");
    }
    if lower.contains("not available in composio for you") {
        return Some("not-offered");
    }
    None
}

/// Whether a scheme is OAuth.
pub fn is_oauth(scheme: &str) -> bool {
    OAUTH_SCHEMES.contains(&scheme)
}

/// Whether a scheme is a key typed into a form.
pub fn is_key(scheme: &str) -> bool {
    KEY_SCHEMES.contains(&scheme)
}

/// How a toolkit signs in: none, oauth, api_key, or other.
pub fn auth_kind(no_auth: bool, schemes: &[String], managed: &[String]) -> &'static str {
    if no_auth {
        return "none";
    }
    let managed_oauth = schemes.iter().any(|scheme| is_oauth(scheme) && managed.contains(scheme));
    if managed_oauth {
        return "oauth";
    }
    if schemes.iter().any(|scheme| is_key(scheme)) {
        return "api_key";
    }
    if schemes.iter().any(|scheme| is_oauth(scheme)) {
        return "oauth";
    }
    if schemes.is_empty() { "none" } else { "other" }
}

/// A description on one line, with an ellipsis past the limit.
pub fn clean_description(text: &str) -> Option<String> {
    let squeezed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if squeezed.is_empty() {
        return None;
    }
    if squeezed.chars().count() > DESCRIPTION_MAX {
        let kept: String = squeezed.chars().take(DESCRIPTION_MAX - 1).collect();
        return Some(format!("{}…", kept.trim_end()));
    }
    Some(squeezed)
}

/// Category ids, in order, without repeats.
pub fn category_ids(ids: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in ids {
        if !id.is_empty() && !out.contains(id) {
            out.push(id.clone());
        }
    }
    out
}

/// `devops` keeps its capitals; acronyms go upper case; small words stay lower after the first.
fn word_of(word: &str, first: bool) -> String {
    if word == "devops" {
        return "DevOps".to_owned();
    }
    if ACRONYMS.contains(&word) {
        return word.to_uppercase();
    }
    if !first && SMALL_WORDS.contains(&word) {
        return word.to_owned();
    }
    let mut chars = word.chars();
    match chars.next() {
        Some(head) => format!("{}{}", head.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

/// "developer tools & devops" → "Developer Tools & DevOps"; a name that already has capitals stays.
pub fn category_name(name: &str) -> String {
    let mut spaced = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch == '-' || ch == '_' {
            spaced.push(' ');
        } else {
            spaced.push(ch);
        }
    }
    let squeezed = spaced.split_whitespace().collect::<Vec<_>>().join(" ");
    if squeezed.is_empty() {
        return name.to_owned();
    }
    if squeezed != squeezed.to_lowercase() {
        return squeezed;
    }
    let mut out = String::with_capacity(squeezed.len());
    let mut first = true;
    let mut letters = String::new();
    let flush = |letters: &mut String, out: &mut String, first: &mut bool| {
        if letters.is_empty() {
            return;
        }
        out.push_str(&word_of(letters, *first));
        letters.clear();
        *first = false;
    };
    for ch in squeezed.chars() {
        if ch.is_ascii_alphanumeric() {
            letters.push(ch);
        } else {
            flush(&mut letters, &mut out, &mut first);
            out.push(ch);
        }
    }
    flush(&mut letters, &mut out, &mut first);
    out
}

/// One toolkit as the directory keeps it: slug, name, categories, how it signs in and a short description.
pub fn toolkit_row(
    slug: &str,
    name: &str,
    description: &str,
    categories: &[String],
    no_auth: bool,
    schemes: &[String],
    managed: &[String],
) -> Value {
    let mut out = json!({
        "slug": crate::bdots_agent_input::clip(slug, 80),
        "name": if name.is_empty() { slug } else { name },
        "categories": category_ids(categories),
        "authKind": auth_kind(no_auth, schemes, managed),
    });
    if let Some(description) = clean_description(description) {
        out["description"] = Value::String(description);
    }
    out
}

/// The categories that remain after keeping only the listed apps, biggest first, ties by name.
pub fn counted_categories(categories: &[(String, String)], counts: &[(String, usize)]) -> Vec<Value> {
    let mut rows: Vec<(String, String, usize)> = categories
        .iter()
        .map(|(id, name)| {
            let count = counts.iter().find(|(key, _)| key == id).map_or(0, |(_, count)| *count);
            (id.clone(), category_name(name), count)
        })
        .filter(|(_, _, count)| *count > 0)
        .collect();
    rows.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.cmp(&b.1)));
    rows.into_iter().map(|(id, name, count)| json!({ "id": id, "name": name, "count": count })).collect()
}

/// How many listed apps each category has.
pub fn counts_of(categories: &[(String, Vec<String>)]) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for (_, ids) in categories {
        for id in category_ids(ids) {
            match counts.iter_mut().find(|(key, _)| *key == id) {
                Some((_, count)) => *count += 1,
                None => counts.push((id, 1)),
            }
        }
    }
    counts
}

/// Splits the shipped toolkits into the listed ones and the ones with a named reason, dropping hidden apps.
pub fn split_listed(slugs: &[String], unavailable: &[String]) -> Value {
    let mut listed: Vec<&String> = Vec::new();
    let mut unlisted: Vec<&String> = Vec::new();
    for slug in slugs {
        if is_hidden(slug) {
            continue;
        }
        if unavailable.contains(slug) {
            unlisted.push(slug);
        } else {
            listed.push(slug);
        }
    }
    json!({ "listed": listed, "unlisted": unlisted })
}

/// Whether a search matches a toolkit's slug or name, ignoring case.
pub fn matches_search(slug: &str, name: &str, search: &str) -> bool {
    let needle = search.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    slug.to_lowercase().contains(&needle) || name.to_lowercase().contains(&needle)
}

/// The one-line summary a row shows: its sign-in and its categories.
pub fn row_summary(auth: &str, categories: usize) -> String {
    match (auth, categories) {
        ("none", 0) => "No sign-in".to_owned(),
        ("none", count) => format!("No sign-in · {count}"),
        (auth, 0) => auth.to_owned(),
        (auth, count) => format!("{auth} · {count}"),
    }
}

/// How many pages are read at most for a page size.
pub fn pages_for(size: usize) -> usize {
    if size == 0 { 0 } else { DIRECTORY_PAGES_MAX }
}

/// The apps of several pages, each slug once, in the order it first appeared.
pub fn first_unique(slugs: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for slug in slugs {
        if !slug.is_empty() && !out.contains(slug) {
            out.push(slug.clone());
        }
    }
    out
}

/// Whether another page is worth asking for: this one had apps and named the next.
pub fn next_page(items: usize, cursor: Option<&str>) -> bool {
    items > 0 && cursor.is_some_and(|value| !value.is_empty())
}

/// The words a row shows for how an app signs in.
pub fn auth_badge(kind: &str) -> &'static str {
    match kind {
        "none" => "No sign-in",
        "oauth" => "OAuth",
        "api_key" => "API key",
        _ => "Other",
    }
}

/// Whether a slug is safe to use as an identifier: lowercase letters, digits and single dashes.
pub fn is_slug(text: &str) -> bool {
    !text.is_empty()
        && !text.starts_with('-')
        && !text.ends_with('-')
        && !text.contains("--")
        && text.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Summary rows for the card.
pub fn summary(listed: usize, unlisted: usize, categories: usize) -> Vec<(&'static str, String)> {
    vec![
        ("listed", crate::bdots_desk::compact_count(listed as u64)),
        ("unlisted", crate::bdots_desk::compact_count(unlisted as u64)),
        ("categories", crate::bdots_desk::compact_count(categories as u64)),
        ("pageSize", crate::bdots_desk::compact_count(DIRECTORY_PAGE_SIZE as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn constants() {
        assert_eq!(HIDDEN_TOOLKITS.len(), 2);
        assert_eq!(KEY_SCHEMES[0], "API_KEY");
        assert_eq!(OAUTH_SCHEMES[3], "CIMD_OAUTH");
        assert_eq!(ACRONYMS.len(), 16);
        assert_eq!(SMALL_WORDS.len(), 11);
        assert_eq!(DESCRIPTION_MAX, 200);
        assert_eq!(DIRECTORY_PAGES_MAX, 10);
        assert_eq!(DIRECTORY_PAGE_SIZE, 1_000);
    }

    #[test]
    fn hidden_and_unavailable() {
        assert!(is_hidden("test_app"));
        assert!(is_hidden("composio"));
        assert!(!is_hidden("github"));
        assert_eq!(unavailable_reason("This app does not have managed auth"), Some("needs-setup"));
        assert_eq!(unavailable_reason("Please set up their own auth config"), Some("needs-setup"));
        assert_eq!(unavailable_reason("The app is retired"), Some("retired"));
        assert_eq!(unavailable_reason("It can no longer be connected"), Some("retired"));
        assert_eq!(unavailable_reason("Not available in Composio For You"), Some("not-offered"));
        assert_eq!(unavailable_reason("something else"), None);
    }

    #[test]
    fn sign_in_kinds() {
        assert_eq!(auth_kind(true, &list(&["OAUTH2"]), &list(&["OAUTH2"])), "none");
        assert_eq!(auth_kind(false, &list(&["OAUTH2"]), &list(&["OAUTH2"])), "oauth");
        assert_eq!(auth_kind(false, &list(&["API_KEY"]), &list(&[])), "api_key");
        assert_eq!(auth_kind(false, &list(&["BASIC_WITH_JWT"]), &list(&[])), "api_key");
        assert_eq!(auth_kind(false, &list(&["DCR_OAUTH"]), &list(&[])), "oauth");
        assert_eq!(auth_kind(false, &list(&["SOMETHING"]), &list(&[])), "other");
        assert_eq!(auth_kind(false, &list(&[]), &list(&[])), "none");
        assert!(is_key("BEARER_TOKEN"));
        assert!(!is_key("OAUTH2"));
    }

    #[test]
    fn descriptions() {
        assert_eq!(clean_description("  a   b \n c "), Some("a b c".to_owned()));
        assert_eq!(clean_description("   "), None);
        let long = "x".repeat(300);
        let cleaned = clean_description(&long).unwrap();
        assert_eq!(cleaned.chars().count(), 200);
        assert!(cleaned.ends_with('…'));
    }

    #[test]
    fn names() {
        assert_eq!(category_name("developer tools & devops"), "Developer Tools & DevOps");
        assert_eq!(category_name("ai_ml-tools"), "AI ML Tools");
        assert_eq!(category_name("customer support"), "Customer Support");
        assert_eq!(category_name("and more"), "And More");
        assert_eq!(category_name("API & CRM"), "API & CRM");
        assert_eq!(category_name(""), "");
        assert_eq!(category_name("human resources"), "Human Resources");
    }

    #[test]
    fn rows_and_lists() {
        let row = toolkit_row(
            "github",
            "GitHub",
            "  Code   hosting ",
            &list(&["dev", "dev", "scm"]),
            false,
            &list(&["OAUTH2"]),
            &list(&["OAUTH2"]),
        );
        assert_eq!(row["slug"], "github");
        assert_eq!(row["name"], "GitHub");
        assert_eq!(row["description"], "Code hosting");
        assert_eq!(row["authKind"], "oauth");
        assert_eq!(row["categories"].as_array().unwrap().len(), 2);
        let unnamed = toolkit_row("github", "", "", &list(&[]), true, &list(&[]), &list(&[]));
        assert_eq!(unnamed["name"], "github");
        assert_eq!(unnamed["authKind"], "none");
        assert!(unnamed.get("description").is_none());

        let split = split_listed(&list(&["github", "composio", "slack", "gone"]), &list(&["gone"]));
        assert_eq!(split["listed"], json!(["github", "slack"]));
        assert_eq!(split["unlisted"], json!(["gone"]));

        assert!(matches_search("github", "GitHub", ""));
        assert!(matches_search("github", "GitHub", "hub"));
        assert!(matches_search("github", "GitHub", "GIT"));
        assert!(!matches_search("github", "GitHub", "slack"));
        assert_eq!(row_summary("none", 0), "No sign-in");
        assert_eq!(row_summary("oauth", 2), "oauth · 2");
        assert_eq!(row_summary("api_key", 0), "api_key");
        assert_eq!(pages_for(0), 0);
        assert_eq!(pages_for(10), DIRECTORY_PAGES_MAX);
        assert_eq!(first_unique(&list(&["a", "b", "a", ""])), vec!["a".to_owned(), "b".to_owned()]);
        assert!(next_page(3, Some("c")));
        assert!(!next_page(0, Some("c")));
        assert!(!next_page(3, Some("")));
        assert!(!next_page(3, None));
        assert_eq!(auth_badge("none"), "No sign-in");
        assert_eq!(auth_badge("api_key"), "API key");
        assert_eq!(auth_badge("oauth"), "OAuth");
        assert_eq!(auth_badge("weird"), "Other");
        assert!(is_slug("developer-tools"));
        assert!(!is_slug("Developer-Tools"));
        assert!(!is_slug("-lead"));
        assert!(!is_slug("two--dashes"));
        assert!(!is_slug(""));
    }

    #[test]
    fn category_counts() {
        let categories = vec![
            ("dev".to_owned(), "developer tools".to_owned()),
            ("crm".to_owned(), "crm".to_owned()),
            ("unused".to_owned(), "unused".to_owned()),
        ];
        let counts = counts_of(&[
            ("a".to_owned(), list(&["dev", "crm"])),
            ("b".to_owned(), list(&["dev"])),
            ("c".to_owned(), list(&["dev", "dev"])),
        ]);
        let rows = counted_categories(&categories, &counts);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["id"], "dev");
        assert_eq!(rows[0]["count"], 3);
        assert_eq!(rows[0]["name"], "Developer Tools");
        assert_eq!(rows[1]["name"], "CRM");
        assert_eq!(summary(3, 1, 2).len(), 4);
    }
}
