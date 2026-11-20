//! N80: an issue on GitHub read as a design brief.
//!
//! The token is the one `github` already keeps (`setGitHubToken`), never a second copy, and the
//! issue is only read: no comment, label or state is written back.

use super::{Brief, bot_id, get, links};
use crate::hub::Hub;
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::sync::Arc;

pub(super) async fn call(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    bot_id(hub, b)?;
    let issue = links::github_issue(b["issueUrl"].as_str().unwrap_or_default())
        .context("Use a GitHub issue link, like https://github.com/owner/repo/issues/12.")?;
    let connection = crate::github::connection(&hub.store)?
        .context("Connect GitHub on this computer first, so its issues can be read.")?;
    let url = format!("https://api.github.com/repos/{}/{}/issues/{}", issue.owner, issue.repo, issue.number);
    let authorization = format!("Bearer {}", connection.token);
    let answer = get(
        &hub.store,
        "GitHub",
        &url,
        &[
            ("authorization", authorization.as_str()),
            ("accept", "application/vnd.github+json"),
            ("x-github-api-version", "2022-11-28"),
            ("user-agent", "codync"),
        ],
    )
    .await?;
    ensure!(answer["pull_request"].is_null(), "That link is a pull request, not an issue.");
    let title = answer["title"].as_str().unwrap_or_default().trim().to_owned();
    ensure!(!title.is_empty(), "GitHub sent no title for {}/{}.", issue.owner, issue.repo);
    let body = answer["body"].as_str().unwrap_or_default().to_owned();
    Ok(Brief::new(title, body, issue.url()).answer("github"))
}
