#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/messageSearch.ts`
//! (Apache 2.0): the FTS5 query a search builds, an excerpt with its match ranges, what text a
//! message is searched by, and the index's limits. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The index's version: another one is dropped and built again.
pub const VERSION: &str = "1";

/// The background pass starts this long after launch.
pub const START_DELAY_MS: u64 = 20_000;

/// New messages go in this long after they are written.
pub const FLUSH_MS: u64 = 1_500;

/// A message's text past this is not searched.
pub const TEXT_MAX: usize = 20_000;

/// Words of a query searched; the rest are dropped.
pub const WORDS_MAX: usize = 12;

/// The mark the engine puts before a match.
pub const MARK_ON: char = '\u{1}';

/// The mark it puts after it.
pub const MARK_OFF: char = '\u{2}';

/// Hits a search returns when nothing else is asked.
pub const DEFAULT_LIMIT: usize = 60;

/// Longest excerpt a hit shows.
pub const SNIPPET_TOKENS: usize = 16;

/// The FTS5 query for what the person typed: every word, prefix-matched; none for no words.
pub fn fts_query(query: &str) -> Option<String> {
    let words: Vec<String> = query
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|word| !word.is_empty())
        .take(WORDS_MAX)
        .map(|word| format!("\"{}\"*", word.replace('"', "")))
        .collect();
    let words: Vec<String> = words.into_iter().filter(|word| word != "\"\"*").collect();
    if words.is_empty() { None } else { Some(words.join(" ")) }
}

/// An excerpt with its match ranges: the text on one line, then where each match sits.
pub fn parse_snippet(marked: &str) -> Value {
    let mut snippet = String::new();
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut open: Option<usize> = None;
    let mut last_space = false;
    for ch in marked.chars() {
        if ch == MARK_ON {
            open = Some(snippet.chars().count());
            continue;
        }
        if ch == MARK_OFF {
            if let Some(start) = open.take() {
                let end = snippet.chars().count();
                if end > start {
                    ranges.push((start, end));
                }
            }
            continue;
        }
        if ch.is_whitespace() {
            if snippet.is_empty() || last_space {
                continue;
            }
            snippet.push(' ');
            last_space = true;
            continue;
        }
        snippet.push(ch);
        last_space = false;
    }
    while snippet.ends_with(' ') {
        snippet.pop();
    }
    json!({
        "snippet": crate::bdots_agent_input::clip(&snippet, 400),
        "ranges": ranges.into_iter().map(|(start, end)| json!({"start": start, "end": end})).collect::<Vec<_>>(),
    })
}

/// Whether a chat's messages are searched: every kind but a group's.
pub fn searchable(source: &str) -> bool {
    source != "group"
}

/// A message's text as it is searched: Markdown's marks gone, whitespace squeezed, cut at the limit.
pub fn body_of(raw: &str) -> String {
    let without = strip_marks(raw);
    let squeezed = without.split_whitespace().collect::<Vec<_>>().join(" ");
    let kept: String = squeezed.chars().take(TEXT_MAX).collect();
    kept.trim().to_owned()
}

/// Text with its Markdown marks gone (`**`, `_`, `#`, backticks, links' brackets).
pub fn strip_marks(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(at) = rest.find('[') {
        // a link keeps its words, drops its address
        if let Some(close) = rest[at..].find("](") {
            let mid = &rest[at + 1..at + close];
            let after = &rest[at + close + 2..];
            if let Some(end) = after.find(')') {
                out.push_str(&rest[..at]);
                out.push_str(mid);
                out.push(' ');
                rest = &after[end + 1..];
                continue;
            }
        }
        out.push_str(&rest[..=at]);
        rest = &rest[at + 1..];
    }
    out.push_str(rest);
    out.chars().filter(|c| !matches!(c, '*' | '`' | '#' | '_' | '~')).collect()
}

/// Whether a message joins the index: a complete one with text.
pub fn indexable(status: &str, body: &str) -> bool {
    status != "streaming" && !body.trim().is_empty()
}

/// The newest chats first for the background pass.
pub fn order_for_index(updated: &[(String, u64)]) -> Vec<String> {
    let mut list: Vec<(String, u64)> = updated.to_vec();
    list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    list.into_iter().map(|(id, _)| id).collect()
}

/// Which chats still need reading: those whose stamp moved, or which were never indexed.
pub fn needs_index(threads: &[(String, u64)], stamps: &[(String, u64)]) -> Vec<String> {
    let pending: Vec<(String, u64)> = threads
        .iter()
        .filter(|(id, updated)| stamps.iter().find(|(seen, _)| seen == id).is_none_or(|(_, stamp)| stamp != updated))
        .cloned()
        .collect();
    order_for_index(&pending)
}

/// Whether a search had to skip some chats because the pass has not finished.
pub fn still_indexing(done: bool, failed: bool) -> bool {
    !done && !failed
}

/// The hits to show from the rows a query brought (best first, limited), and whether more wait.
pub fn take_hits(rows: usize, limit: usize) -> (usize, bool) {
    (rows.min(limit), rows > limit)
}

/// The limit a search uses.
pub fn limit_of(asked: Option<usize>) -> usize {
    asked.unwrap_or(DEFAULT_LIMIT).clamp(1, 500)
}

/// A hit row for the card.
pub fn hit_row(thread_id: &str, role: &str, at: u64, snippet: &str) -> Value {
    json!({
        "threadId": thread_id,
        "role": if role == "user" { "user" } else { "agent" },
        "at": at,
        "snippet": crate::bdots_agent_input::clip(snippet, 160),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(hits: usize, words: usize, indexing: bool) -> Vec<(&'static str, String)> {
    vec![
        ("hits", count_label(hits)),
        ("words", count_label(words)),
        ("max", count_label(WORDS_MAX)),
        ("index", if indexing { "building" } else { "ready" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries() {
        assert_eq!(VERSION, "1");
        assert_eq!(START_DELAY_MS, 20_000);
        assert_eq!(FLUSH_MS, 1_500);
        assert_eq!(TEXT_MAX, 20_000);
        assert_eq!(WORDS_MAX, 12);
        assert_eq!(DEFAULT_LIMIT, 60);
        assert_eq!(fts_query("invoice"), Some("\"invoice\"*".to_owned()));
        assert_eq!(fts_query("pay the invoice"), Some("\"pay\"* \"the\"* \"invoice\"*".to_owned()));
        assert_eq!(fts_query("  ...  "), None);
        assert_eq!(fts_query(""), None);
        let many = fts_query(&(0..20).map(|i| format!("w{i}")).collect::<Vec<_>>().join(" ")).unwrap();
        assert_eq!(many.matches('"').count(), WORDS_MAX * 2);
        assert!(searchable("desktop"));
        assert!(searchable("mobile"));
        assert!(!searchable("group"));
    }

    #[test]
    fn snippets() {
        let marked = format!("before {MARK_ON}invoice{MARK_OFF} after");
        let parsed = parse_snippet(&marked);
        assert_eq!(parsed["snippet"], "before invoice after");
        assert_eq!(parsed["ranges"][0]["start"], 7);
        assert_eq!(parsed["ranges"][0]["end"], 14);
        let two = parse_snippet(&format!("{MARK_ON}a{MARK_OFF} x {MARK_ON}b{MARK_OFF}"));
        assert_eq!(two["ranges"].as_array().unwrap().len(), 2);
        let empty = parse_snippet(&format!("{MARK_ON}{MARK_OFF}"));
        assert_eq!(empty["ranges"].as_array().unwrap().len(), 0);
        let spaced = parse_snippet(&format!("  a   {MARK_ON}b{MARK_OFF}   c  "));
        assert_eq!(spaced["snippet"], "a b c");
        assert_eq!(parse_snippet("plain")["snippet"], "plain");
        let long = parse_snippet(&"x".repeat(900));
        assert!(long["snippet"].as_str().unwrap().chars().count() <= 400);
    }

    #[test]
    fn bodies() {
        assert_eq!(body_of("**bold** text"), "bold text");
        assert_eq!(body_of("a [link](https://x) here"), "a link here");
        assert_eq!(body_of("- a\n- b"), "- a - b");
        assert_eq!(body_of("`code` and _it_"), "code and it");
        assert!(body_of(&"x".repeat(30_000)).chars().count() <= TEXT_MAX);
        assert_eq!(body_of("   "), "");
        assert!(indexable("complete", "text"));
        assert!(!indexable("streaming", "text"));
        assert!(!indexable("complete", "   "));
    }

    #[test]
    fn indexing() {
        let threads = vec![("a".to_owned(), 10), ("b".to_owned(), 20), ("c".to_owned(), 5)];
        let stamps = vec![("a".to_owned(), 9), ("b".to_owned(), 20)];
        assert_eq!(needs_index(&threads, &stamps), ["a", "c"]);
        assert_eq!(order_for_index(&threads), ["b", "a", "c"]);
        assert!(needs_index(&threads, &threads).is_empty());
        assert!(still_indexing(false, false));
        assert!(!still_indexing(true, false));
        assert!(!still_indexing(false, true));
        assert_eq!(take_hits(10, 5), (5, true));
        assert_eq!(take_hits(3, 5), (3, false));
        assert_eq!(limit_of(None), 60);
        assert_eq!(limit_of(Some(0)), 1);
        assert_eq!(limit_of(Some(9_000)), 500);
        let row = hit_row("th1", "agent", 50, "an **invoice**");
        assert_eq!(row["role"], "agent");
        assert_eq!(hit_row("th1", "user", 0, "x")["role"], "user");
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(3, 2, true).len(), 4);
    }
}
