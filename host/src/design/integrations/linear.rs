//! N81: a Linear ticket read as a design brief.
//!
//! The API key is the one Settings saved at `linear.key`; the ticket is read through Linear's
//! GraphQL endpoint by its identifier, so a link with any slug still names the same ticket. Nothing
//! is written back to Linear.

use super::{Brief, bot_id, keys, links, post};
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

/// The one query this module makes: the fields a brief is built from.
const QUERY: &str = "query Ticket($id: String!) { issue(id: $id) { identifier title description url } }";

pub(super) async fn call(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    bot_id(hub, b)?;
    let issue = links::linear_issue(b["url"].as_str().unwrap_or_default())
        .context("Use a Linear ticket link, like https://linear.app/team/issue/ENG-123.")?;
    let key = keys::required(&hub.store, "linear")?;
    let query = json!({"query": QUERY, "variables": {"id": issue.identifier}});
    let answer =
        post(&hub.store, "Linear", "https://api.linear.app/graphql", &[("authorization", key.as_str())], &query)
            .await?;
    if let Some(message) = answer["errors"][0]["message"].as_str().map(str::trim).filter(|message| !message.is_empty())
    {
        bail!("Linear refused the request: {}", message.trim_end_matches('.'));
    }
    let ticket = &answer["data"]["issue"];
    let title = ticket["title"].as_str().unwrap_or_default().trim().to_owned();
    ensure!(!title.is_empty(), "Linear has no ticket {}.", issue.identifier);
    let body = ticket["description"].as_str().unwrap_or_default().to_owned();
    let url = ticket["url"].as_str().filter(|url| url.starts_with("https://")).map(str::to_owned).unwrap_or(issue.url);
    Ok(Brief::new(title, body, url).answer("linear"))
}
