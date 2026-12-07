//! The design review room: one place to compare an artifact's revisions, read the anchored comments left on it,
//! approve it or ask for changes, and close the loop with a new revision. It adds no storage of its own: versions come
//! from `artifact_versions`, comments from `artifact_comments`, the approval from `artifacts`. Asking for changes sends
//! the artifact's bot a message naming the open comments; the revision it publishes goes back to review on its own
//! (`Artifact::republished`).
//!
//! `artifactReviewRoom {botId, artifactId, compareAt?}` → `{artifact, versions, compare, comments, openComments}`;
//! `requestArtifactRevision {botId, artifactId, note?}` → `{artifact, entry}`.

use crate::chat::artifact_comments::{self, Comment};
use crate::chat::artifact_versions;
use crate::chat::artifacts::{self, Approval, Artifact};
use crate::hub::Hub;
use crate::store::Lane;
use anyhow::{Context as _, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;

/// Lines of text one side of a comparison lists; the counts still cover every line.
const MAX_LINES: usize = 40;
/// Longest reviewer note, in characters.
const MAX_NOTE: usize = 2000;
/// Open comments a revision request names; the bot reads the rest with `read_artifact_comments`.
const MAX_NAMED: usize = 20;

/// The review room's methods, from the API's artifact branch.
pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    let bot = b["botId"].as_str().context("`botId` is required")?;
    let id = b["artifactId"].as_str().context("`artifactId` is required")?;
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    let artifact = artifacts::get(&hub.store, bot, id).context("unknown artifact")?;
    ensure!(artifact.is_public(), "artifact is not yet published");
    match method {
        "artifactReviewRoom" => room(hub, &artifact, b["compareAt"].as_i64()).await,
        "requestArtifactRevision" => request_revision(hub, &artifact, b["note"].as_str()),
        _ => bail!("unknown review room method: {method}"),
    }
}

/// Everything the room shows for one artifact.
async fn room(hub: &Arc<Hub>, artifact: &Artifact, compare_at: Option<i64>) -> Result<Value> {
    let (bot, id) = (artifact.bot_id.as_str(), artifact.id.as_str());
    let versions = artifact_versions::list(&hub.store, bot, id);
    // The newest saved version by default: what this revision replaced.
    let at = compare_at.or_else(|| versions.first().and_then(|version| version["at"].as_i64()));
    let compare = match at {
        Some(at) => {
            let hub = Arc::clone(hub);
            let (owner, artifact_id) = (bot.to_owned(), id.to_owned());
            let current_path = artifacts::html_path(bot, id)?;
            let (before, now) = tokio::task::spawn_blocking(move || -> Result<(Vec<u8>, Vec<u8>)> {
                let before = artifact_versions::read(&hub.store, &owner, &artifact_id, at)?;
                let now = std::fs::read(&current_path).context("the artifact is missing or damaged")?;
                Ok((before, now))
            })
            .await??;
            let mut compared = compare(&String::from_utf8_lossy(&before), &String::from_utf8_lossy(&now));
            compared["at"] = at.into();
            compared
        }
        None => Value::Null,
    };
    let comments = artifact_comments::list(hub, bot, id)?;
    let open = comments.iter().filter(|comment| !addressed(comment, artifact)).count();
    let comments: Vec<Value> = comments
        .iter()
        .map(|comment| {
            let mut value = serde_json::to_value(comment).unwrap_or(Value::Null);
            value["addressed"] = addressed(comment, artifact).into();
            value
        })
        .collect();
    Ok(json!({
        "artifact": artifact,
        "versions": versions,
        "compare": compare,
        "comments": comments,
        "openComments": open,
    }))
}

/// A comment written before the current revision was published was answered by it.
fn addressed(comment: &Comment, artifact: &Artifact) -> bool {
    comment.at < artifact.updated_at
}

/// Asks the artifact's bot for a new revision: the artifact goes to Changes requested and the bot gets one message
/// naming the open comments and the reviewer's note.
fn request_revision(hub: &Arc<Hub>, artifact: &Artifact, note: Option<&str>) -> Result<Value> {
    let note = note.map(str::trim).filter(|note| !note.is_empty());
    if let Some(note) = note {
        ensure!(note.chars().count() <= MAX_NOTE, "the note must be at most {MAX_NOTE} characters");
    }
    let row = hub.store.bot(&artifact.bot_id)?.filter(|row| !row.deleted).ok_or_else(|| anyhow!("unknown bot"))?;
    ensure!(
        !crate::external::is_external(&row.config),
        "this bot runs in your terminal: ask it for the revision there"
    );
    let open: Vec<Comment> = artifact_comments::list(hub, &artifact.bot_id, &artifact.id)?
        .into_iter()
        .filter(|comment| !addressed(comment, artifact))
        .collect();
    ensure!(note.is_some() || !open.is_empty(), "say what to change, or leave a comment on the page first");
    // The message first: a bot that can't be reached leaves the review where it was.
    let text = revision_prompt(artifact, &open, note);
    let entry =
        crate::chat::messages::post_in_lane(hub, &row.config, Lane::main(&artifact.bot_id), json!({"text": text}))?;
    let updated = artifacts::set_approval_with_note(
        hub,
        &artifact.bot_id,
        &artifact.id,
        Approval::ChangesRequested,
        "You",
        note,
    )?;
    Ok(json!({"artifact": updated, "entry": entry}))
}

/// The message a revision request sends: what to change, and how to publish the answer as the same artifact.
fn revision_prompt(artifact: &Artifact, open: &[Comment], note: Option<&str>) -> String {
    let mut text = format!("Changes requested on the artifact \"{}\".", artifact.title);
    if let Some(note) = note {
        text.push_str("\n\n");
        text.push_str(note);
    }
    if !open.is_empty() {
        text.push_str("\n\nOpen comments on the page:");
        for comment in open.iter().take(MAX_NAMED) {
            text.push_str(&format!("\n- {}: {}", comment.selector, comment.text));
        }
        if open.len() > MAX_NAMED {
            text.push_str(&format!("\n- and {} more (read_artifact_comments)", open.len() - MAX_NAMED));
        }
    }
    text.push_str(&format!(
        "\n\nChange only what is asked, then publish_artifact with artifact: \"{}\" so the new revision goes back to review.",
        artifact.id
    ));
    text
}

/// What changed between two revisions' readable text, line by line: counts plus the first lines on each side.
fn compare(before: &str, now: &str) -> Value {
    let (before, now) = (readable_lines(before), readable_lines(now));
    let removed = missing_from(&before, &now);
    let added = missing_from(&now, &before);
    json!({
        "addedCount": added.len(),
        "removedCount": removed.len(),
        "added": added.into_iter().take(MAX_LINES).collect::<Vec<_>>(),
        "removed": removed.into_iter().take(MAX_LINES).collect::<Vec<_>>(),
        "identical": before == now,
    })
}

/// The lines of `from` that `other` doesn't have, counting repeats, in `from`'s order.
fn missing_from(from: &[String], other: &[String]) -> Vec<String> {
    let mut left: HashMap<&str, usize> = HashMap::new();
    for line in other {
        *left.entry(line.as_str()).or_default() += 1;
    }
    from.iter()
        .filter(|line| match left.get_mut(line.as_str()) {
            Some(count) if *count > 0 => {
                *count -= 1;
                false
            }
            _ => true,
        })
        .cloned()
        .collect()
}

/// An HTML page's readable text, one trimmed line per block: scripts and styles dropped, tags as line breaks, the
/// common entities decoded.
fn readable_lines(html: &str) -> Vec<String> {
    let mut text = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        text.push_str(&rest[..open]);
        let tag = &rest[open..];
        let lower = tag.get(..7).unwrap_or(tag).to_ascii_lowercase();
        let skip_until = if lower.starts_with("<script") {
            Some("</script")
        } else if lower.starts_with("<style") {
            Some("</style")
        } else {
            None
        };
        let after = match skip_until {
            Some(end) => tag.to_ascii_lowercase().find(end).map_or(tag.len(), |at| at + end.len()),
            None => 0,
        };
        let close = tag[after..].find('>').map_or(tag.len(), |at| after + at + 1);
        text.push('\n');
        rest = &tag[close..];
    }
    text.push_str(rest);
    text.lines()
        .map(|line| {
            line.replace("&nbsp;", " ")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&#39;", "'")
                .replace("&amp;", "&")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|line| !line.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readable_lines_drop_markup_scripts_and_styles() {
        let html = "<html><head><style>p{color:red}</style><script>let a = '<p>';</script></head>\
                    <body><h1>Pricing</h1><p>Pro &amp; Team&nbsp; plans</p></body></html>";
        assert_eq!(readable_lines(html), ["Pricing", "Pro & Team plans"]);
    }

    #[test]
    fn a_comparison_counts_added_and_removed_lines_with_repeats() {
        let compared = compare("<p>A</p><p>B</p><p>B</p>", "<p>A</p><p>B</p><p>C</p>");
        assert_eq!(compared["addedCount"], 1);
        assert_eq!(compared["removedCount"], 1);
        assert_eq!(compared["added"], json!(["C"]));
        assert_eq!(compared["removed"], json!(["B"]));
        assert_eq!(compared["identical"], false);
        assert_eq!(compare("<b>x</b>", "<i>x</i>")["identical"], true, "markup alone is no visible change");
    }

    #[test]
    fn a_revision_prompt_names_the_open_comments_and_the_artifact_to_republish() {
        let artifact: Artifact = serde_json::from_value(json!({
            "id": "a1", "botId": "bot", "title": "Landing", "size": 1, "sha256": "0".repeat(64),
            "createdAt": 1, "updatedAt": 5
        }))
        .expect("artifact");
        let comment = |id: &str, at: i64| Comment {
            id: id.into(),
            selector: "#hero".into(),
            text: format!("comment {id}"),
            mentions: vec![],
            shot: false,
            at,
        };
        assert!(addressed(&comment("old", 4), &artifact), "written before the revision");
        assert!(!addressed(&comment("new", 6), &artifact));
        let text = revision_prompt(&artifact, &[comment("new", 6)], Some("Make it calmer"));
        assert!(text.contains("Make it calmer"));
        assert!(text.contains("#hero: comment new"));
        assert!(text.contains("artifact: \"a1\""));
    }
}
