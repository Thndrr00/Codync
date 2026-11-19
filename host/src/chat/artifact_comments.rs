//! Anchored comments on an artifact: the user points at a node (a CSS selector) and says what to change there, and the
//! bot reads them as surgical edits instead of rewriting the whole page. The host only keeps them: the apps post and
//! list them (`addArtifactComment`, `artifactComments`, `commentReplies`, `addCommentReply`), and the bot reads the
//! open ones with `read_artifact_comments`, replies included.

use crate::chat::artifacts;
use crate::hub::Hub;
use crate::store::Store;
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
/// Replies one artifact keeps; the oldest are dropped first.
const MAX_REPLIES: usize = 500;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: String,
    /// The node the user pointed at, as a CSS selector.
    pub selector: String,
    pub text: String,
    /// The ids of the bots `@name` mentioned in the text names.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mentions: Vec<String>,
    /// When it was written (epoch ms).
    pub at: i64,
}

/// A reply to one anchored comment: `@name` mentions resolve to bot ids just as a comment's do.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Reply {
    pub id: String,
    pub comment_id: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mentions: Vec<String>,
    /// When it was written (epoch ms).
    pub at: i64,
}

pub fn tools() -> [Value; 1] {
    [json!({
        "name": "read_artifact_comments",
        "description": "The anchored comments the user left on one of your artifacts, each with the node (a CSS selector) it names and the replies under it. Read them before editing and change only what they ask; publish_artifact the edited copy when done.",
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
    // The bot reads each comment with the replies under it, so a question answered later isn't repeated.
    let mut comments: Vec<Value> = Vec::new();
    for comment in list(hub, bot, artifact)? {
        let mut found = stored_for(hub, bot, artifact, &comment.id);
        found.sort_by_key(|reply| std::cmp::Reverse(reply.at));
        let mut value = serde_json::to_value(comment)?;
        value["replies"] = serde_json::to_value(found)?;
        comments.push(value);
    }
    Ok(json!({"artifact": artifact, "comments": comments}))
}

/// `artifact.<bot>.<id>.comments`: where an artifact's anchored comments live. Not an artifact itself (the id doesn't end
/// in a UUID, so `artifacts::list` skips it).
fn key(bot: &str, id: &str) -> String {
    format!("artifact.{bot}.{id}.comments")
}

/// `artifact.<bot>.<id>.replies`: every reply to any of the artifact's comments.
fn replies_key(bot: &str, id: &str) -> String {
    format!("artifact.{bot}.{id}.replies")
}

/// An artifact's comments, newest first.
pub fn list(hub: &Hub, bot: &str, id: &str) -> Result<Vec<Comment>> {
    artifact(hub, bot, id)?;
    let mut comments: Vec<Comment> =
        hub.store.kv_get(&key(bot, id)).and_then(|saved| serde_json::from_str(&saved).ok()).unwrap_or_default();
    comments.sort_by_key(|comment| std::cmp::Reverse(comment.at));
    Ok(comments)
}

/// The replies under one comment, newest first; the comment itself must be one of the artifact's.
pub fn replies(hub: &Hub, bot: &str, id: &str, comment: &str) -> Result<Vec<Reply>> {
    artifact(hub, bot, id)?;
    ensure!(list(hub, bot, id)?.iter().any(|item| item.id == comment), "unknown comment");
    let mut found = stored_for(hub, bot, id, comment);
    found.sort_by_key(|reply| std::cmp::Reverse(reply.at));
    Ok(found)
}

/// The stored replies to one comment, oldest first, without checking that the comment exists.
fn stored_for(hub: &Hub, bot: &str, id: &str, comment: &str) -> Vec<Reply> {
    stored_replies(hub, bot, id).into_iter().filter(|reply| reply.comment_id == comment).collect()
}

/// Every reply the artifact keeps, oldest first.
fn stored_replies(hub: &Hub, bot: &str, id: &str) -> Vec<Reply> {
    hub.store.kv_get(&replies_key(bot, id)).and_then(|saved| serde_json::from_str(&saved).ok()).unwrap_or_default()
}

/// Stores a comment against a node of a published artifact and returns it.
pub fn add(hub: &Hub, bot: &str, id: &str, selector: &str, text: &str) -> Result<Comment> {
    let artifact = artifact(hub, bot, id)?;
    ensure!(artifact.is_public(), "artifact is not yet published");
    let selector = checked(selector, MAX_SELECTOR, "selector")?;
    let text = checked(text, MAX_TEXT, "text")?;
    let mentions = mentions(&hub.store, &text)?;
    let mut comments: Vec<Comment> =
        hub.store.kv_get(&key(bot, id)).and_then(|saved| serde_json::from_str(&saved).ok()).unwrap_or_default();
    let comment =
        Comment { id: uuid::Uuid::new_v4().to_string(), selector, text, mentions, at: crate::store::now_ms() };
    comments.push(comment.clone());
    // The oldest are dropped first once there are too many.
    if comments.len() > MAX_COMMENTS {
        let excess = comments.len() - MAX_COMMENTS;
        comments.drain(0..excess);
    }
    hub.store.kv_set(&key(bot, id), &serde_json::to_string(&comments)?)?;
    record(hub, crate::design::activity::Kind::Comment, &artifact, "You");
    Ok(comment)
}

/// Stores a reply under one of the artifact's comments and returns it.
pub fn add_reply(hub: &Hub, bot: &str, id: &str, comment: &str, text: &str) -> Result<Reply> {
    let artifact = artifact(hub, bot, id)?;
    ensure!(artifact.is_public(), "artifact is not yet published");
    ensure!(list(hub, bot, id)?.iter().any(|item| item.id == comment), "unknown comment");
    let text = checked(text, MAX_TEXT, "text")?;
    let mentions = mentions(&hub.store, &text)?;
    let mut replies = stored_replies(hub, bot, id);
    let reply = Reply {
        id: uuid::Uuid::new_v4().to_string(),
        comment_id: comment.to_owned(),
        text,
        mentions,
        at: crate::store::now_ms(),
    };
    replies.push(reply.clone());
    if replies.len() > MAX_REPLIES {
        let excess = replies.len() - MAX_REPLIES;
        replies.drain(0..excess);
    }
    hub.store.kv_set(&replies_key(bot, id), &serde_json::to_string(&replies)?)?;
    record(hub, crate::design::activity::Kind::Comment, &artifact, "You");
    Ok(reply)
}

/// `@name` in `text`, resolved to the ids of this computer's bots. A name is matched case-insensitively,
/// longest first, and only at a word start (`@Mika Chen` beats `@Mika`); an email's `a@b` is not a mention.
pub fn mentions(store: &Store, text: &str) -> Result<Vec<String>> {
    let names: Vec<(String, String)> = store
        .bots()?
        .into_iter()
        .filter(|row| !row.deleted)
        .filter_map(|row| {
            let name = row.config.name.trim().to_lowercase();
            (!name.is_empty()).then_some((name, row.config.id))
        })
        .collect();
    let mut found: Vec<String> = Vec::new();
    for (at, character) in text.char_indices() {
        if character != '@' {
            continue;
        }
        if at > 0 && text[..at].chars().next_back().is_some_and(is_name_char) {
            continue;
        }
        let rest = &text[at + 1..];
        let lower = rest.to_lowercase();
        let mut best: Option<(usize, &str)> = None;
        for (name, id) in &names {
            if !lower.starts_with(name) {
                continue;
            }
            let after = lower.chars().nth(name.chars().count());
            let ends = after.is_none_or(|c| !is_name_char(c));
            if ends && best.is_none_or(|(length, _)| name.chars().count() > length) {
                best = Some((name.chars().count(), id));
            }
        }
        if let Some((_, id)) = best
            && !found.iter().any(|found| found.as_str() == id)
        {
            found.push(id.to_owned());
        }
    }
    Ok(found)
}

fn is_name_char(character: char) -> bool {
    character.is_alphanumeric() || character == '_' || character == '-'
}

/// Records a comment or reply in the project's activity ring; a ring that can't be written never refuses the comment.
fn record(hub: &Hub, kind: crate::design::activity::Kind, artifact: &artifacts::Artifact, actor: &str) {
    if let Err(error) = crate::design::activity::record_artifact(
        &hub.store,
        kind,
        actor,
        &artifact.bot_id,
        &artifact.id,
        &artifact.title,
    ) {
        tracing::warn!(artifact = artifact.id.as_str(), error = format!("{error:#}"), "couldn't record the comment");
    }
}

/// Forgets an artifact's comments and replies: the artifact is going (its cards stay, but nothing can open them).
pub fn forget(hub: &Hub, bot: &str, id: &str) -> Result<()> {
    hub.store.kv_delete(&key(bot, id))?;
    hub.store.kv_delete(&replies_key(bot, id))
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
        "commentReplies" => {
            let comment = b["commentId"].as_str().context("`commentId` is required")?;
            Ok(json!({"replies": replies(hub, bot, id, comment)?}))
        }
        "addCommentReply" => {
            let comment = b["commentId"].as_str().context("`commentId` is required")?;
            let text = b["text"].as_str().unwrap_or_default();
            let reply = add_reply(hub, bot, id, comment, text)?;
            Ok(json!({"reply": reply}))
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

    #[test]
    fn mentions_resolve_at_names_to_bot_ids_case_insensitively_and_longest_first() {
        let store = crate::store::tests::temp_store();
        for (id, name) in [("b1", "Mika Chen"), ("b2", "Owen"), ("b3", "Mika")] {
            let cfg: crate::store::BotConfig =
                serde_json::from_value(json!({"id": id, "name": name, "cwd": "/tmp"})).unwrap();
            store.save_bot(&cfg).unwrap();
        }
        assert_eq!(mentions(&store, "Hi @Mika Chen and @Owen").unwrap(), ["b1", "b2"]);
        assert_eq!(mentions(&store, "@mika, take a look").unwrap(), ["b3"], "the shorter name ends at the comma");
        assert_eq!(mentions(&store, "@Mika please").unwrap(), ["b3"], "longest match wins only when it is a prefix");
        assert!(mentions(&store, "mail a@Mika.com").unwrap().is_empty(), "an email address is not a mention");
        assert!(mentions(&store, "@Nobody and @").unwrap().is_empty(), "an unknown name resolves to nothing");
        assert_eq!(mentions(&store, "@Owen @Owen").unwrap(), ["b2"], "one bot is named once");
    }
}
