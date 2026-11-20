//! N83: the comments on a Figma file, read only.
//!
//! The key at `figma.key` is a personal access token with the `file_comments:read` scope. This
//! module only lists: every author, message and date the file's comments carry, narrowed to one
//! node when the caller names it. Posting a comment is not part of it.

use super::{bot_id, get, keys, links};
use crate::hub::Hub;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::sync::Arc;

pub(super) async fn call(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    bot_id(hub, b)?;
    let file = links::figma_file(b["fileUrl"].as_str().unwrap_or_default())
        .context("Use a Figma file link, like https://www.figma.com/file/<key>/Name.")?;
    let wanted = match b["nodeId"].as_str().map(str::trim).filter(|node| !node.is_empty()) {
        Some(node) => Some(links::figma_node(node).with_context(|| format!("`nodeId` isn't a Figma node: {node}"))?),
        None => file.node.clone(),
    };
    let key = keys::required(&hub.store, "figma")?;
    let answer = get(
        &hub.store,
        "Figma",
        &format!("https://api.figma.com/v1/files/{}/comments", file.key),
        &[("x-figma-token", key.as_str())],
    )
    .await?;
    let mut comments: Vec<Value> = Vec::new();
    for comment in answer["comments"].as_array().into_iter().flatten() {
        let node = comment_node(comment);
        if wanted.as_deref().is_some_and(|wanted| node.as_deref() != Some(wanted)) {
            continue;
        }
        comments.push(json!({
            "id": comment["id"].as_str().unwrap_or_default(),
            "author": comment["user"]["handle"].as_str().or_else(|| comment["user"]["name"].as_str()).unwrap_or_default(),
            "message": comment["message"].as_str().unwrap_or_default(),
            "created": comment["created_at"].as_str().unwrap_or_default(),
            "resolved": !comment["resolved_at"].is_null(),
            "nodeId": node,
        }));
    }
    Ok(json!({
        "fileKey": file.key,
        "url": file.url,
        "nodeId": wanted,
        "comments": comments,
        "count": comments.len(),
    }))
}

/// The node a comment is pinned to: Figma reports one string, or a list of them for a range.
fn comment_node(comment: &Value) -> Option<String> {
    let meta = &comment["client_meta"];
    if let Some(id) = meta["node_id"].as_str() {
        return links::figma_node(id);
    }
    meta["node_id"].as_array()?.iter().filter_map(Value::as_str).find_map(links::figma_node)
}
