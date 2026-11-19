//! Searching a chat's Library (`searchArtifacts`): an artifact's title, and the words its HTML shows, case
//! insensitively. The artifact text is the document with its tags, scripts and styles taken out, so a search for
//! "pricing" finds a page whose heading says it, not one whose CSS class happens to.

use crate::chat::artifacts::{self, Artifact};
use crate::chat::library;
use crate::hub::Hub;
use anyhow::{Result, ensure};
use serde_json::{Value, json};

/// The most artifacts one search looks through, newest first.
const MAX_ARTIFACTS: usize = 200;
/// How much of an artifact's HTML is read for a match: the text of a page is at the start, and a
/// search should stay quick on a machine with several large artifacts.
const MAX_HTML: usize = 512 * 1024;
/// Characters of context on each side of the match in a snippet.
const SNIPPET_CONTEXT: usize = 60;
/// The longest query taken.
const MAX_QUERY: usize = 200;

/// `searchArtifacts {botId, query}` → `{items: [{artifactId, title, snippet, at}]}`, newest first. A group
/// searches the artifacts its members published into it, like its Library. An empty query matches all, which
/// is what the Library shows before the person types.
pub fn search(hub: &Hub, b: &Value) -> Result<Value> {
    let bot = b["botId"].as_str().ok_or_else(|| anyhow::anyhow!("`botId` is required"))?;
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let query = b["query"].as_str().unwrap_or_default().trim();
    ensure!(query.chars().count() <= MAX_QUERY, "the search is at most {MAX_QUERY} characters");
    let wanted = query.to_lowercase();
    let listed = library::list(hub, bot)?;
    let mut seen = std::collections::HashSet::new();
    let mut items = Vec::new();
    for item in listed["items"].as_array().into_iter().flatten() {
        if item["kind"] != "artifact" || items.len() >= MAX_ARTIFACTS {
            continue;
        }
        let Ok(artifact) = serde_json::from_value::<Artifact>(item["artifact"].clone()) else { continue };
        if !seen.insert(artifact.id.clone()) {
            continue;
        }
        let title = artifact.title.to_lowercase();
        let text = read_text(&artifact);
        let title_match = wanted.is_empty() || title.contains(&wanted);
        let text_match = !wanted.is_empty() && text.contains(&wanted);
        if !title_match && !text_match {
            continue;
        }
        items.push(json!({
            "artifactId": artifact.id,
            "botId": artifact.bot_id,
            "title": artifact.title,
            "at": artifact.updated_at,
            "snippet": snippet(&text, &wanted),
        }));
    }
    Ok(json!({"items": items}))
}

/// The words an artifact shows: its tags, scripts and styles removed and its whitespace collapsed. A read failure
/// (a version removed under us) searches the title alone.
fn read_text(artifact: &Artifact) -> String {
    let Ok(path) = artifacts::html_path(&artifact.bot_id, &artifact.id) else { return String::new() };
    let Ok(bytes) = std::fs::read(path) else { return String::new() };
    let html = String::from_utf8_lossy(&bytes[..bytes.len().min(MAX_HTML)]);
    plain(&html).to_lowercase()
}

/// The document's text, with the contents of script and style elements left out.
fn plain(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len() / 2);
    let mut at = 0;
    while let Some(open) = lower[at..].find('<') {
        out.push_str(&html[at..at + open]);
        let start = at + open;
        let tag_end = lower[start..].find('>').map_or(lower.len(), |end| start + end + 1);
        let tag = lower[start..tag_end].trim_start_matches('<').trim_start();
        let skip = ["script", "style", "svg"].iter().find(|name| tag.starts_with(**name));
        at = match skip {
            Some(name) => lower[tag_end..]
                .find(&format!("</{name}"))
                .map_or(lower.len(), |end| tag_end + end),
            None => tag_end,
        };
        out.push(' ');
    }
    out.push_str(&html[at.min(html.len())..]);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `context` characters around the first match in `text` (already lowercase), with an ellipsis where the match is
/// in the middle. Empty without a match.
fn snippet(text: &str, wanted: &str) -> String {
    if wanted.is_empty() {
        return text.chars().take(SNIPPET_CONTEXT * 2).collect();
    }
    let Some(found) = text.find(wanted) else { return String::new() };
    let before: String = text[..found].chars().rev().take(SNIPPET_CONTEXT).collect::<String>().chars().rev().collect();
    let after: String = text[found + wanted.len()..].chars().take(SNIPPET_CONTEXT).collect();
    let prefix = if found > before.len() { "…" } else { "" };
    let suffix = if found + wanted.len() + after.len() < text.len() { "…" } else { "" };
    format!("{prefix}{before}{}{after}{suffix}", &text[found..found + wanted.len()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_document_text_leaves_out_tags_scripts_and_styles() {
        let html = "<style>.card{color:red}</style><h1>Q1 Pricing</h1><script>var secret = 'pricing'</script><p>Plans &amp; prices</p>";
        let text = plain(html);
        assert!(text.contains("Q1 Pricing"), "{text}");
        assert!(text.contains("Plans &amp; prices"), "{text}");
        assert!(!text.contains("color:red"), "{text}");
        assert!(!text.contains("secret"), "{text}");
    }

    #[test]
    fn a_snippet_shows_the_words_around_the_match() {
        let text = "a long introduction followed by the pricing table and more words";
        let found = snippet(text, "pricing");
        assert!(found.contains("pricing"), "{found}");
        assert!(found.starts_with('…'), "{found}");
        assert_eq!(snippet(text, "missing"), "");
    }
}
