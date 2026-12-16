#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/views/diff.ts`: the diff card's header counts,
//! symbols and rows. File names and diff building come from `bdots_diff`. Only `botInsights` calls
//! this.

use serde_json::{Value, json};

/// Card strings, by key (STRINGS).
pub const DIFF_STRINGS: [(&str, &str); 4] =
    [("back", "Back"), ("open", "Open in VS Code"), ("tooLarge", "Diff too large"), ("noChanges", "No changes")];

/// Symbol shown before a line (SYMBOLS).
pub const DIFF_SYMBOLS: [(&str, &str); 3] = [("context", " "), ("added", "+"), ("removed", "-")];

/// Note shown when the diff has no changes.
pub const NO_CHANGES: &str = "No changes";

/// Symbol of a diff line kind.
pub fn diff_symbol(kind: &str) -> &'static str {
    DIFF_SYMBOLS.iter().find(|(name, _)| *name == kind).map_or(" ", |(_, symbol)| *symbol)
}

/// Whether a kind is one of context, added or removed.
pub fn is_diff_kind(kind: &str) -> bool {
    crate::bdots_diff::DIFF_KINDS.contains(&kind)
}

/// A card string by key.
pub fn diff_string(key: &str) -> &'static str {
    DIFF_STRINGS.iter().find(|(name, _)| *name == key).map_or("", |(_, text)| *text)
}

/// Number of lines across every hunk (buildDiffCard's flatMap).
pub fn line_count(diff: &Value) -> usize {
    diff["hunks"]
        .as_array()
        .map(|hunks| hunks.iter().map(|hunk| hunk["lines"].as_array().map_or(0, Vec::len)).sum())
        .unwrap_or(0)
}

/// Whether the diff is marked too large.
pub fn is_too_large(diff: &Value) -> bool {
    diff["tooLarge"].as_bool() == Some(true)
}

/// Whether the card has lines to show.
pub fn has_lines(diff: &Value) -> bool {
    !is_too_large(diff) && line_count(diff) > 0
}

/// Note the card shows instead of lines, if any.
pub fn card_note(diff: &Value) -> Option<&'static str> {
    if is_too_large(diff) {
        Some(diff_string("tooLarge"))
    } else if line_count(diff) == 0 {
        Some(NO_CHANGES)
    } else {
        None
    }
}

/// Title of the card: the file's short name.
pub fn card_title(diff: &Value) -> &str {
    crate::bdots_diff::file_name(diff["path"].as_str().unwrap_or(""))
}

/// Added count as a `+N` label, when positive.
pub fn added_label(diff: &Value) -> Option<String> {
    let added = diff["added"].as_u64().unwrap_or(0);
    (added > 0).then(|| format!("+{added}"))
}

/// Removed count as a `-N` label, when positive.
pub fn removed_label(diff: &Value) -> Option<String> {
    let removed = diff["removed"].as_u64().unwrap_or(0);
    (removed > 0).then(|| format!("-{removed}"))
}

/// Added and removed counts.
pub fn counts_pair(diff: &Value) -> (u64, u64) {
    (diff["added"].as_u64().unwrap_or(0), diff["removed"].as_u64().unwrap_or(0))
}

/// One line with both counts.
pub fn counts_line(diff: &Value) -> String {
    let (added, removed) = counts_pair(diff);
    format!("+{added} -{removed}")
}

/// Rows of the diff body.
pub fn diff_rows(diff: &Value) -> Vec<Value> {
    diff["hunks"]
        .as_array()
        .map(|hunks| {
            hunks
                .iter()
                .flat_map(|hunk| hunk["lines"].as_array().cloned().unwrap_or_default())
                .map(|line| {
                    let kind = line["kind"].as_str().unwrap_or("context");
                    json!({
                        "kind": kind,
                        "symbol": diff_symbol(kind),
                        "text": line["text"].as_str().unwrap_or(""),
                        "class": row_class(kind),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// CSS class of a diff row.
pub fn row_class(kind: &str) -> String {
    format!("diff-line {kind}")
}

/// One line describing a diff row.
pub fn row_line(row: &Value) -> String {
    format!("{}{}", row["symbol"].as_str().unwrap_or(""), row["text"].as_str().unwrap_or(""))
}

/// Whether the Open action can run.
pub fn can_open(diff: &Value) -> bool {
    !diff["path"].as_str().unwrap_or("").is_empty()
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(diff: &Value) -> Vec<(&'static str, String)> {
    let (added, removed) = counts_pair(diff);
    vec![
        ("file", card_title(diff).to_owned()),
        ("added", count_label(added as usize)),
        ("removed", count_label(removed as usize)),
        ("lines", count_label(line_count(diff))),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diff() -> Value {
        json!({
            "path": "host/src/main.rs",
            "added": 12,
            "removed": 3,
            "tooLarge": false,
            "hunks": [
                {"lines": [
                    {"kind": "context", "text": "fn main() {"},
                    {"kind": "added", "text": "    println!();"},
                    {"kind": "removed", "text": "    old();"}
                ]}
            ]
        })
    }

    #[test]
    fn symbols_and_strings() {
        assert_eq!(DIFF_STRINGS.len(), 4);
        assert_eq!(DIFF_SYMBOLS.len(), 3);
        assert_eq!(diff_symbol("added"), "+");
        assert_eq!(diff_symbol("removed"), "-");
        assert_eq!(diff_symbol("context"), " ");
        assert_eq!(diff_symbol("other"), " ");
        assert!(is_diff_kind("added"));
        assert!(!is_diff_kind("other"));
        assert_eq!(diff_string("back"), "Back");
        assert_eq!(diff_string("open"), "Open in VS Code");
        assert_eq!(diff_string("other"), "");
        assert_eq!(row_class("added"), "diff-line added");
    }

    #[test]
    fn counts_and_notes() {
        let diff = diff();
        assert_eq!(line_count(&diff), 3);
        assert!(!is_too_large(&diff));
        assert!(has_lines(&diff));
        assert_eq!(card_note(&diff), None);
        assert_eq!(added_label(&diff), Some("+12".to_owned()));
        assert_eq!(removed_label(&diff), Some("-3".to_owned()));
        assert_eq!(counts_pair(&diff), (12, 3));
        assert_eq!(counts_line(&diff), "+12 -3");
        assert_eq!(card_title(&diff), "main.rs");
        assert!(can_open(&diff));
        let empty = json!({"path":"a.rs","added":0,"removed":0,"hunks":[]});
        assert_eq!(card_note(&empty), Some(NO_CHANGES));
        assert_eq!(added_label(&empty), None);
        let large = json!({"path":"a.rs","tooLarge":true,"hunks":[]});
        assert_eq!(card_note(&large), Some("Diff too large"));
        assert!(!has_lines(&large));
    }

    #[test]
    fn rows_and_presentation() {
        let rows = diff_rows(&diff());
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1]["symbol"], "+");
        assert!(row_line(&rows[1]).contains("println"));
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(&diff()).len(), 4);
        assert_eq!(summary(&diff())[0].1, "main.rs");
    }
}
