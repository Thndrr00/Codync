//! Anchored comments on an artifact: the user points at a node (a CSS selector) and says what to change there, and the
//! bot reads them as surgical edits instead of rewriting the whole page. The host only keeps them: the apps post and
//! list them (`addArtifactComment`, `artifactComments`), and the bot reads the open ones with `read_artifact_comments`.

use crate::chat::artifacts;
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The `chat` server tool a bot reads them with.
pub const TOOLS: [&str; 1] = ["read_artifact_comments"];
/// Longest comment, in characters.
const MAX_TEXT: usize = 4000;
/// Longest selector, in characters.
const MAX_SELECTOR: usize = 500;
/// Comments one artifact keeps; the oldest are dropped first.
const MAX_COMMENTS: usize = 200;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: String,
    /// The node the user pointed at, as a CSS selector.
    pub selector: String,
    pub text: String,
    /// When it was written (epoch ms).
    pub at: i64,
}

pub fn tools() -> [Value; 1] {
    [json!({
        "name": "read_artifact_comments",
        "description": "The anchored comments the user left on one of your artifacts: each names the node (a CSS selector) and what to change there. Read them before editing and change only what they ask; publish_artifact the edited copy when done.",
        "inputSchema": {
            "type": "object",
            "properties": {"artifact": {"type": "string", "description": "The artifact's id, from list_artifacts or its card."}},
            "required": ["artifact"],
        },
        "annotations": {"readOnlyHint": true},
    })]
}

pub async fn call(hub: &Hub, bot: &str, name: &str, args: &Value) -> Result<Value> {
    if name != "read_artifact_comments" {
        bail!("unknown artifact comment tool: {name}");
    }
    let artifact = args["artifact"].as_str().filter(|id| !id.is_empty()).context("artifact is required")?;
    let comments = list(hub, bot, artifact)?;
    Ok(json!({"artifact": artifact, "comments": comments}))
}

/// `artifact.<bot>.<id>.comments`: where an artifact's anchored comments live. Not an artifact itself (the id doesn't end
/// in a UUID, so `artifacts::list` skips it).
fn key(bot: &str, id: &str) -> String {
    format!("artifact.{bot}.{id}.comments")
}

/// An artifact's comments, newest first.
pub fn list(hub: &Hub, bot: &str, id: &str) -> Result<Vec<Comment>> {
    artifact(hub, bot, id)?;
    let mut comments: Vec<Comment> = hub
        .store
        .kv_get(&key(bot, id))
        .and_then(|saved| serde_json::from_str(&saved).ok())
        .unwrap_or_default();
    comments.sort_by_key(|comment| std::cmp::Reverse(comment.at));
    Ok(comments)
}

/// Stores a comment against a node of a published artifact and returns it.
pub fn add(hub: &Hub, bot: &str, id: &str, selector: &str, text: &str) -> Result<Comment> {
    let artifact = artifact(hub, bot, id)?;
    ensure!(artifact.is_public(), "artifact is not yet published");
    let selector = checked(selector, MAX_SELECTOR, "selector")?;
    let text = checked(text, MAX_TEXT, "text")?;
    let mut comments: Vec<Comment> = hub
        .store
        .kv_get(&key(bot, id))
        .and_then(|saved| serde_json::from_str(&saved).ok())
        .unwrap_or_default();
    let comment = Comment { id: uuid::Uuid::new_v4().to_string(), selector, text, at: crate::store::now_ms() };
    comments.push(comment.clone());
    // The oldest are dropped first once there are too many.
    if comments.len() > MAX_COMMENTS {
        let excess = comments.len() - MAX_COMMENTS;
        comments.drain(0..excess);
    }
    hub.store.kv_set(&key(bot, id), &serde_json::to_string(&comments)?)?;
    Ok(comment)
}

/// Forgets an artifact's comments: the artifact is going (its cards stay, but nothing can open them).
pub fn forget(hub: &Hub, bot: &str, id: &str) -> Result<()> {
    hub.store.kv_delete(&key(bot, id))
}

/// The apps' artifact comment methods, called from the API's `botId`/`artifactId` branch.
pub fn api(hub: &Hub, method: &str, b: &Value) -> Result<Value> {
    let bot = b["botId"].as_str().context("`botId` is required")?;
    let id = b["artifactId"].as_str().context("`artifactId` is required")?;
    match method {
        "artifactComments" => Ok(json!({"comments": list(hub, bot, id)?})),
        "addArtifactComment" => {
            let selector = b["selector"].as_str().unwrap_or_default();
            let text = b["text"].as_str().unwrap_or_default();
            let comment = add(hub, bot, id, selector, text)?;
            Ok(json!({"comment": comment}))
        }
        _ => bail!("unknown artifact comment method: {method}"),
    }
}

fn artifact(hub: &Hub, bot: &str, id: &str) -> Result<artifacts::Artifact> {
    ensure!(hub.store.bot(bot)?.is_some_and(|row| !row.deleted), "unknown bot");
    artifacts::get(&hub.store, bot, id).context("unknown artifact")
}

/// A trimmed field with no control characters, at most `max` characters.
fn checked(value: &str, max: usize, field: &str) -> Result<String> {
    let value = value.trim();
    ensure!(!value.is_empty(), "{field} is required");
    ensure!(value.chars().count() <= max, "{field} must be at most {max} characters");
    ensure!(!value.chars().any(char::is_control), "{field} can't hold control characters");
    Ok(value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comment_needs_a_selector_and_text_without_control_characters() {
        assert_eq!(checked(" #pricing .card ", MAX_SELECTOR, "selector").unwrap(), "#pricing .card");
        assert!(checked("   ", MAX_SELECTOR, "selector").is_err(), "no selector");
        assert!(checked("#a\nb", MAX_SELECTOR, "selector").is_err(), "a line break in a selector");
        assert!(checked(&"x".repeat(MAX_SELECTOR + 1), MAX_SELECTOR, "selector").is_err(), "too long");
        assert!(checked("Change the price", MAX_TEXT, "text").is_ok());
        assert!(checked(&"x".repeat(MAX_TEXT + 1), MAX_TEXT, "text").is_err());
    }
}
