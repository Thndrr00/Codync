#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/hub/search.ts`: accent-insensitive settings search,
//! word matching and hit ranking. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Maximum number of search hits shown (slice(0, 30)).
pub const MAX_HITS: usize = 30;

/// Kinds of a match result (MatchResult).
pub const MATCH_KINDS: [&str; 2] = ["box", "label"];

/// Pages of the settings index.
pub const SETTINGS_PAGES: [&str; 12] = [
    "general",
    "pills",
    "agents",
    "chat",
    "integrations",
    "phone",
    "voice",
    "shortcuts",
    "mailOverview",
    "mailRules",
    "mailBanned",
    "mailVIP",
];

/// Normalizes a string: case- and accent-insensitive, trimmed (normalize).
pub fn normalize(text: &str) -> String {
    text.chars()
        .filter(|c| !('\u{0300}'..='\u{036f}').contains(c))
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The normalized words of a query (words).
pub fn words(query: &str) -> Vec<String> {
    query.split_whitespace().map(normalize).filter(|word| !word.is_empty()).collect()
}

/// Whether a word list is empty.
pub fn has_words(words: &[String]) -> bool {
    !words.is_empty()
}

/// Whether a text contains every query word.
pub fn contains_all(haystack: &str, words: &[String]) -> bool {
    words.iter().all(|word| haystack.contains(word))
}

/// Match query words against a box's title, page and labels (match).
pub fn matched(words: &[String], title: &str, page: &str, labels: &[String]) -> Option<Value> {
    if words.is_empty() {
        return None;
    }
    let head = normalize(&format!("{title} {page}"));
    let texts: Vec<String> = labels.iter().map(|label| normalize(label)).collect();
    let all = format!("{} {}", head, texts.join(" "));
    if !contains_all(&all, words) {
        return None;
    }
    if contains_all(&head, words) {
        return Some(json!({"kind":"box"}));
    }
    texts.into_iter().find(|text| contains_all(text, words)).map(|label| json!({"kind":"label","label":label}))
}

/// Search a settings index and return at most MAX_HITS hits (searchSettings).
pub fn search(query: &str, entries: &[Value]) -> Vec<Value> {
    let query_words = words(query);
    if query_words.is_empty() {
        return Vec::new();
    }
    let mut boxes = Vec::new();
    let mut labels = Vec::new();
    for entry in entries {
        let title = entry["title"].as_str().unwrap_or("");
        let page = entry["page"].as_str().unwrap_or("");
        let terms: Vec<String> = entry["terms"]
            .as_array()
            .map_or_else(Vec::new, |values| values.iter().filter_map(Value::as_str).map(normalize).collect());
        let Some(result) = matched(&query_words, title, page, &terms) else {
            continue;
        };
        let id = entry["id"].as_str().unwrap_or("");
        if result["kind"] == "box" {
            boxes.push(json!({"entry":entry,"id":id}));
        } else {
            let label = result["label"].as_str().unwrap_or("");
            labels.push(json!({"entry":entry,"label":label,"id":format!("{id}|{label}")}));
        }
    }
    boxes.extend(labels);
    boxes.truncate(MAX_HITS);
    boxes
}

/// A minimal settings index for the demo card.
pub fn default_entries() -> Vec<Value> {
    vec![
        json!({"id":"general.sound","page":"general","title":"Sound","terms":["Enable sounds","Volume"]}),
        json!({"id":"general.language","page":"general","title":"Language","terms":["Restart Coucou"]}),
        json!({"id":"chat.local","page":"chat","title":"Local models","terms":["Ollama","LM Studio"]}),
    ]
}

/// Number of words in a query.
pub fn word_count(query: &str) -> usize {
    words(query).len()
}

/// Whether a settings page is one of the indexed ones.
pub fn is_indexed_page(page: &str) -> bool {
    SETTINGS_PAGES.contains(&page)
}

/// Id of an entry, defaulting to empty.
pub fn entry_id(entry: &Value) -> &str {
    entry["id"].as_str().unwrap_or("")
}

/// Terms of an entry, normalized.
pub fn entry_terms(entry: &Value) -> Vec<String> {
    entry["terms"]
        .as_array()
        .map_or_else(Vec::new, |values| values.iter().filter_map(Value::as_str).map(normalize).collect())
}

/// Label of a hit, or its id when it is a box (hitLabel).
pub fn hit_label(hit: &Value) -> &str {
    hit["label"].as_str().or_else(|| hit["id"].as_str()).unwrap_or("")
}

/// Whether two queries produce the same words (sameQuery).
pub fn same_query(a: &str, b: &str) -> bool {
    words(a) == words(b)
}

/// First word of a query, or an empty string.
pub fn first_word(query: &str) -> String {
    words(query).into_iter().next().unwrap_or_default()
}

/// Truncate a text to a maximum number of characters (preview).
pub fn preview(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Whether a hit is a box rather than a label.
pub fn is_box(hit: &Value) -> bool {
    hit["label"].is_null()
}

/// Hit id with its kind (hitLine).
pub fn hit_line(hit: &Value) -> String {
    let id = hit["id"].as_str().unwrap_or("");
    if is_box(hit) { format!("{id} · box") } else { format!("{id} · label") }
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(pages: usize, kinds: usize, hits: usize, empty: bool) -> Vec<(&'static str, String)> {
    vec![
        ("pages", count_label(pages)),
        ("kinds", count_label(kinds)),
        ("hits", count_label(hits)),
        ("empty", if empty { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalization() {
        assert_eq!(MAX_HITS, 30);
        assert_eq!(MATCH_KINDS.len(), 2);
        assert_eq!(SETTINGS_PAGES.len(), 12);
        assert_eq!(normalize("  Café  "), "cafe");
        assert_eq!(normalize("ÜBER"), "uber");
        assert_eq!(words("Sound  Volume"), vec!["sound", "volume"]);
        assert!(words("   ").is_empty());
        assert!(has_words(&["a".to_owned()]));
        assert!(!has_words(&[]));
        assert_eq!(word_count("Sound Volume"), 2);
        assert!(is_indexed_page("general"));
        assert!(!is_indexed_page("other"));
        assert_eq!(entry_id(&default_entries()[0]), "general.sound");
        assert_eq!(entry_terms(&default_entries()[0]), vec!["enable sounds", "volume"]);
        assert_eq!(first_word(" Sound Volume"), "sound");
        assert!(same_query("Sound", "sound"));
        assert!(!same_query("Sound", "volume"));
        assert_eq!(preview("abcdef", 4), "abc…");
    }

    #[test]
    fn matching() {
        let words = words("sound volume");
        let labels = vec!["Enable sounds".to_owned(), "Volume".to_owned()];
        assert_eq!(matched(&words, "Sound", "General", &labels)["kind"], "box");
        assert_eq!(matched(&words, "Other", "General", &labels)["kind"], "label");
        assert_eq!(matched(&[], "Sound", "General", &labels), None);
        assert_eq!(matched(&words, "Other", "General", &["nothing".to_owned()]), None);
        assert!(contains_all("sound and volume", &words));
        assert!(!contains_all("sound only", &words));
    }

    #[test]
    fn searching() {
        let entries = default_entries();
        assert!(search("", &entries).is_empty());
        let hits = search("sound", &entries);
        assert_eq!(hits.len(), 1);
        assert!(is_box(&hits[0]));
        assert_eq!(hits[0]["id"], "general.sound");
        let hits = search("volume", &entries);
        assert_eq!(hits.len(), 1);
        assert!(!is_box(&hits[0]));
        assert!(hits[0]["id"].as_str().is_some_and(|id| id.contains("volume")));
        assert!(search("missing", &entries).is_empty());
        assert_eq!(hit_label(&hits[0]), hits[0]["id"].as_str().unwrap_or(""));
        assert_eq!(hit_line(&hits[0]), format!("{} · label", hits[0]["id"].as_str().unwrap_or("")));
    }

    #[test]
    fn presentation() {
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(12, 2, 3, false).len(), 4);
    }
}
