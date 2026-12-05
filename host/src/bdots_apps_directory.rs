#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/composioDirectory.ts`
//! (Apache 2.0): hidden toolkits, unavailable reasons, auth kinds, category names and the listed
//! split. Only `botInsights` calls this.

use serde_json::{Map, Value, json};

/// Toolkits never listed (Composio's placeholder and its meta toolkit).
pub const HIDDEN_TOOLKITS: [&str; 2] = ["test_app", "composio"];

/// Reasons an app cannot be connected through the app.
pub const UNAVAILABLE_REASONS: [&str; 3] = ["needs-setup", "not-offered", "retired"];

/// Auth schemes that sign in with a click.
pub const OAUTH_SCHEMES: [&str; 3] = ["oauth", "oauth1", "oauth2"];

/// Auth schemes that take a key.
pub const KEY_SCHEMES: [&str; 2] = ["api_key", "bearer"];

/// Longest toolkit description kept.
pub const MAX_DESCRIPTION: usize = 200;

/// Auth kinds the directory shows.
pub const AUTH_KINDS: [&str; 4] = ["none", "oauth", "api_key", "other"];

/// Words kept in capitals in category names.
pub const ACRONYMS: [&str; 19] = [
    "ai", "api", "apis", "crm", "erp", "hr", "it", "iot", "ml", "seo", "sms", "saas", "ui", "ux", "bi", "cms", "llm",
    "llms", "devops",
];

/// Small words left lowercase inside a category name.
pub const SMALL_WORDS: [&str; 11] = ["and", "or", "of", "the", "for", "in", "on", "to", "a", "an", "with"];

/// Why a Composio answer means an app is unavailable (unavailableReason).
pub fn unavailable_reason(message: &str) -> Option<&'static str> {
    let lower = message.to_ascii_lowercase();
    if lower.contains("does not have managed auth") || lower.contains("set up their own auth config") {
        Some("needs-setup")
    } else if lower.contains("is retired") || lower.contains("can no longer be connected") {
        Some("retired")
    } else if lower.contains("not available in composio for you") {
        Some("not-offered")
    } else {
        None
    }
}

/// Whether a toolkit is hidden from the directory.
pub fn is_hidden(slug: &str) -> bool {
    HIDDEN_TOOLKITS.contains(&slug)
}

/// Whether a scheme is an OAuth one.
pub fn is_oauth_scheme(scheme: &str) -> bool {
    OAUTH_SCHEMES.contains(&scheme)
}

/// Whether a scheme takes a key.
pub fn is_key_scheme(scheme: &str) -> bool {
    KEY_SCHEMES.contains(&scheme)
}

/// How a toolkit signs in (authKindOf).
pub fn auth_kind(auth_schemes: &[String], managed: &[String], no_auth: bool) -> &'static str {
    if no_auth {
        return "none";
    }
    if auth_schemes.iter().any(|scheme| is_oauth_scheme(scheme) && managed.contains(scheme)) {
        return "oauth";
    }
    if auth_schemes.iter().any(|scheme| is_key_scheme(scheme)) {
        return "api_key";
    }
    if auth_schemes.iter().any(|scheme| is_oauth_scheme(scheme)) {
        return "oauth";
    }
    if auth_schemes.is_empty() { "none" } else { "other" }
}

/// A description on one line, capped at MAX_DESCRIPTION with an ellipsis.
pub fn clean_description(text: Option<&str>) -> Option<String> {
    let text = text?;
    let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        None
    } else if collapsed.len() > MAX_DESCRIPTION {
        Some(format!("{}…", collapsed.chars().take(MAX_DESCRIPTION - 1).collect::<String>()))
    } else {
        Some(collapsed)
    }
}

/// A category name with capitals ("developer tools & devops" → "Developer Tools & DevOps").
pub fn category_name(name: &str) -> String {
    let cleaned = name.replace(['-', '_'], " ").split_whitespace().collect::<Vec<_>>().join(" ");
    if cleaned.is_empty() || cleaned != cleaned.to_lowercase() {
        return if cleaned.is_empty() { name.to_owned() } else { cleaned };
    }
    let mut first = true;
    let mut out: Vec<String> = Vec::new();
    for word in cleaned.split(' ') {
        let lower = word.to_ascii_lowercase();
        let rendered = if lower == "devops" {
            "DevOps".to_owned()
        } else if ACRONYMS.contains(&lower.as_str()) {
            lower.to_ascii_uppercase()
        } else if !first && SMALL_WORDS.contains(&lower.as_str()) {
            lower
        } else {
            let mut chars = lower.chars();
            match chars.next() {
                Some(head) => format!("{}{}", head.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        };
        first = false;
        out.push(rendered);
    }
    out.join(" ")
}

/// Category ids without duplicates, in order.
pub fn unique_categories(categories: &[Value]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for category in categories {
        if let Some(id) = category["id"].as_str() {
            if !out.iter().any(|candidate| candidate == id) {
                out.push(id.to_owned());
            }
        }
    }
    out
}

/// A toolkit as the directory keeps it (toToolkit).
pub fn toolkit_entry(toolkit: &Value) -> Value {
    let slug = toolkit["slug"].as_str().unwrap_or("");
    let name = toolkit["name"].as_str().filter(|name| !name.is_empty()).unwrap_or(slug);
    let description = clean_description(toolkit["description"].as_str());
    let categories = unique_categories(toolkit["categories"].as_array().map_or(&[][..], Vec::as_slice));
    let auth = auth_kind(
        &toolkit["authSchemes"]
            .as_array()
            .map_or_else(Vec::new, |list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect()),
        &toolkit["managedSchemes"]
            .as_array()
            .map_or_else(Vec::new, |list| list.iter().filter_map(Value::as_str).map(str::to_owned).collect()),
        toolkit["noAuth"].as_bool() == Some(true),
    );
    let mut out = Map::new();
    out.insert("slug".to_owned(), Value::String(slug.to_owned()));
    out.insert("name".to_owned(), Value::String(name.to_owned()));
    out.insert("categories".to_owned(), Value::from(categories));
    out.insert("authKind".to_owned(), Value::String(auth.to_owned()));
    if let Some(description) = description {
        out.insert("description".to_owned(), Value::String(description));
    }
    Value::Object(out)
}

/// Category counts from listed toolkits, largest first then by name (listedDirectory).
pub fn category_counts(toolkits: &[Value]) -> Vec<Value> {
    let mut counts: Vec<(String, u64)> = Vec::new();
    for toolkit in toolkits {
        for category in toolkit["categories"].as_array().map_or(&[][..], Vec::as_slice) {
            let Some(id) = category.as_str() else {
                continue;
            };
            if let Some(entry) = counts.iter_mut().find(|(candidate, _)| candidate == id) {
                entry.1 += 1;
            } else {
                counts.push((id.to_owned(), 1));
            }
        }
    }
    let mut out: Vec<Value> =
        counts.into_iter().map(|(id, count)| json!({"id": id, "name": category_name(&id), "count": count})).collect();
    out.sort_by(|left, right| {
        let count = right["count"].as_u64().cmp(&left["count"].as_u64());
        count.then_with(|| left["name"].as_str().cmp(&right["name"].as_str()))
    });
    out
}

/// Whether an app is listed as unavailable.
pub fn is_unavailable(slug: &str, unavailable: &Value) -> bool {
    unavailable.get(slug).is_some()
}

/// Splits toolkits into listed and unlisted (listedDirectory).
pub fn listed_split(toolkits: &[Value], unavailable: &Value) -> Value {
    let all: Vec<Value> =
        toolkits.iter().filter(|toolkit| !is_hidden(toolkit["slug"].as_str().unwrap_or(""))).cloned().collect();
    let listed: Vec<Value> = all
        .iter()
        .filter(|toolkit| !is_unavailable(toolkit["slug"].as_str().unwrap_or(""), unavailable))
        .cloned()
        .collect();
    let unlisted: Vec<Value> = all
        .iter()
        .filter(|toolkit| is_unavailable(toolkit["slug"].as_str().unwrap_or(""), unavailable))
        .cloned()
        .collect();
    json!({"toolkits": listed, "unlisted": unlisted})
}

/// Categories with their counts taken from listed toolkits, zeroes dropped.
pub fn listed_categories(categories: &[Value], toolkits: &[Value]) -> Vec<Value> {
    let counts = category_counts(toolkits);
    categories
        .iter()
        .filter_map(|category| {
            let id = category["id"].as_str()?;
            let count = counts
                .iter()
                .find(|counted| counted["id"].as_str() == Some(id))
                .and_then(|counted| counted["count"].as_u64())
                .unwrap_or(0);
            (count > 0).then(|| json!({"id": id, "name": category_name(id), "count": count}))
        })
        .collect()
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(toolkits: &[Value], unavailable: &Value) -> Vec<(&'static str, String)> {
    let split = listed_split(toolkits, unavailable);
    vec![
        ("listed", count_label(split["toolkits"].as_array().map_or(0, Vec::len))),
        ("unlisted", count_label(split["unlisted"].as_array().map_or(0, Vec::len))),
        ("hidden", count_label(HIDDEN_TOOLKITS.len())),
        ("kinds", count_label(AUTH_KINDS.len())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reasons_and_auth() {
        assert_eq!(UNAVAILABLE_REASONS.len(), 3);
        assert_eq!(HIDDEN_TOOLKITS.len(), 2);
        assert_eq!(AUTH_KINDS.len(), 4);
        assert!(is_hidden("composio"));
        assert!(!is_hidden("gmail"));
        assert_eq!(unavailable_reason("This app does not have managed auth"), Some("needs-setup"));
        assert_eq!(unavailable_reason("The app is retired"), Some("retired"));
        assert_eq!(unavailable_reason("Not available in Composio For You"), Some("not-offered"));
        assert_eq!(unavailable_reason("fine"), None);
        let oauth = vec!["oauth2".to_owned()];
        let managed = vec!["oauth2".to_owned()];
        assert_eq!(auth_kind(&oauth, &managed, false), "oauth");
        assert_eq!(auth_kind(&oauth, &[], false), "oauth");
        assert_eq!(auth_kind(&["api_key".to_owned()], &[], false), "api_key");
        assert_eq!(auth_kind(&[], &[], true), "none");
        assert_eq!(auth_kind(&[], &[], false), "none");
        assert_eq!(auth_kind(&["other".to_owned()], &[], false), "other");
    }

    #[test]
    fn descriptions_and_names() {
        assert_eq!(clean_description(Some("  a   b  ")), Some("a b".to_owned()));
        assert_eq!(clean_description(Some("   ")), None);
        assert_eq!(clean_description(None), None);
        let long = "x".repeat(MAX_DESCRIPTION + 10);
        let cleaned = clean_description(Some(&long)).unwrap_or_default();
        assert_eq!(cleaned.chars().count(), MAX_DESCRIPTION);
        assert!(cleaned.ends_with('…'));
        assert_eq!(category_name("developer tools & devops"), "Developer Tools & DevOps");
        assert_eq!(category_name("crm and sales"), "CRM and Sales");
        assert_eq!(category_name("AI"), "AI");
        assert_eq!(category_name("a_b-c"), "A B C");
        assert_eq!(category_name(""), "");
    }

    #[test]
    fn toolkits_and_lists() {
        let toolkit = json!({
            "slug":"gmail","name":"Gmail","description":"Email",
            "categories":[{"id":"email"},{"id":"email"},{"id":"productivity"}],
            "authSchemes":["oauth2"],"managedSchemes":["oauth2"]
        });
        let entry = toolkit_entry(&toolkit);
        assert_eq!(entry["name"], "Gmail");
        assert_eq!(entry["authKind"], "oauth");
        assert_eq!(entry["categories"].as_array().map_or(0, Vec::len), 2);
        let toolkits = vec![
            toolkit,
            json!({"slug":"hidden","name":"Hidden","categories":[],"authSchemes":[],"managedSchemes":[]}),
            json!({"slug":"composio","name":"Meta","categories":[],"authSchemes":[],"managedSchemes":[]}),
            json!({"slug":"retired","name":"Retired","categories":[{"id":"email"}],"authSchemes":[],"managedSchemes":[]}),
        ];
        let unavailable = json!({"retired":"retired"});
        let split = listed_split(&toolkits, &unavailable);
        assert_eq!(split["toolkits"].as_array().map_or(0, Vec::len), 2);
        assert_eq!(split["unlisted"].as_array().map_or(0, Vec::len), 1);
        let counts = category_counts(split["toolkits"].as_array().unwrap_or(&vec![]));
        assert_eq!(counts[0]["id"], "email");
        assert_eq!(counts[0]["count"], 1);
        let categories = vec![json!({"id":"email"}), json!({"id":"empty"})];
        let listed = listed_categories(&categories, split["toolkits"].as_array().unwrap_or(&vec![]));
        assert_eq!(listed.len(), 1);
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&toolkits, &unavailable).len(), 4);
    }
}
