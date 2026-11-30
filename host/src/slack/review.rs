//! An artifact waiting for review, posted into the Slack channel its bot is bound to, with
//! **Approve** and **Request changes** buttons. A press arrives as a `block_actions` payload (over
//! Socket Mode or the interactivity URL) and becomes `setArtifactApproval`; the card then says what
//! was chosen. This is the Slack twin of `discord::review`.

use super::{Config, Hub, Result, Value, json};
use crate::egress::{self, Policy};
use crate::store::now_ms;
use std::sync::Arc;
use std::time::Duration;

const API: &str = "https://slack.com/api";
const TIMEOUT: Duration = Duration::from_secs(20);

/// Where a posted card is, so a press can update it and a new publish doesn't post twice.
fn key(artifact: &str) -> String {
    format!("channel.review.slack.{artifact}")
}

fn card_text(artifact: &Value) -> String {
    format!("Artifact: {}\nApprove it, or ask for changes.", artifact["title"].as_str().unwrap_or("Artifact"))
}

/// Calls one Slack Web API method with the channel's bot token.
async fn api(c: &Config, method: &str, body: Value) -> Result<Value> {
    let url = format!("{API}/{method}");
    let client = egress::client(Policy::Only(&["slack.com"]), &url).await?;
    let response = client.post(&url).bearer_auth(&c.bot_token).json(&body).timeout(TIMEOUT).send().await?;
    let answer = egress::json(response, 64 * 1024).await.unwrap_or_default();
    if answer["ok"] != true {
        anyhow::bail!("Slack refused {method}: {}", answer["error"].as_str().unwrap_or("unknown"));
    }
    Ok(answer)
}

/// The blocks a review card shows: the artifact, then the two choices.
fn blocks(artifact: &Value, bot: &str, id: &str, version: i64) -> Value {
    let value = format!("{bot}|{id}|{version}");
    json!([
        {"type": "section", "text": {"type": "mrkdwn", "text": format!("*Artifact:* {}\nApprove it, or ask for changes.", artifact["title"].as_str().unwrap_or("Untitled"))}},
        {"type": "actions", "elements": [
            {"type": "button", "text": {"type": "plain_text", "text": "Approve"}, "style": "primary",
             "action_id": "codync_artifact_approve", "value": value},
            {"type": "button", "text": {"type": "plain_text", "text": "Request changes"},
             "action_id": "codync_artifact_changes", "value": value}
        ]}
    ])
}

/// Posts the card for one artifact event, once per version, in the bot's bound channel.
pub(super) async fn card(hub: &Arc<Hub>, artifact: &Value) -> Result<()> {
    let Some(id) = artifact["id"].as_str() else { return Ok(()) };
    let Some(bot) = artifact["botId"].as_str() else { return Ok(()) };
    let Some(version) = artifact["updatedAt"].as_i64() else { return Ok(()) };
    if artifact["approval"].as_str() == Some("approved") {
        return Ok(());
    }
    let Some(c) = super::load(&hub.store)? else { return Ok(()) };
    let Some(binding) = c.bindings.iter().find(|binding| binding.bot_id == bot) else { return Ok(()) };
    let shown = hub
        .store
        .kv_get(&key(id))
        .and_then(|saved| serde_json::from_str::<Value>(&saved).ok())
        .and_then(|saved| saved["version"].as_i64());
    if shown == Some(version) {
        return Ok(());
    }
    let answer = api(
        &c,
        "chat.postMessage",
        json!({
            "channel": binding.channel_id.as_str(),
            "text": card_text(artifact),
            "blocks": blocks(artifact, bot, id, version),
            "unfurl_links": false,
            "unfurl_media": false,
        }),
    )
    .await?;
    let ts = answer["ts"].as_str().unwrap_or_default();
    hub.store.kv_set(
        &key(id),
        &json!({"channel": binding.channel_id.as_str(), "ts": ts, "version": version, "at": now_ms()}).to_string(),
    )?;
    Ok(())
}

/// A `block_actions` payload from one of the cards: the artifact's approval changes and the card
/// shows the choice. A press from someone not allowed in that channel changes nothing.
pub(super) async fn action(hub: &Arc<Hub>, c: &Config, payload: &Value) -> Result<()> {
    if payload["type"] != "block_actions" {
        return Ok(());
    }
    let Some(action) = payload["actions"].as_array().and_then(|actions| actions.first()).cloned() else {
        return Ok(());
    };
    let (Some(action_id), Some(value)) = (action["action_id"].as_str(), action["value"].as_str()) else {
        return Ok(());
    };
    let choice = match action_id {
        "codync_artifact_approve" => "approve",
        "codync_artifact_changes" => "changes",
        _ => return Ok(()),
    };
    let mut parts = value.split('|');
    let (Some(bot), Some(id), Some(version)) = (parts.next(), parts.next(), parts.next()) else { return Ok(()) };
    let (Some(user), Some(channel)) = (payload["user"]["id"].as_str(), payload["channel"]["id"].as_str()) else {
        return Ok(());
    };
    if !c.bindings.iter().any(|binding| {
        binding.bot_id == bot && binding.channel_id == channel && binding.allowed_users.iter().any(|u| u == user)
    }) {
        return Ok(());
    }
    let Some(artifact) = crate::chat::artifacts::get(&hub.store, bot, id) else { return Ok(()) };
    if artifact.updated_at.to_string() != version {
        return Ok(());
    }
    let approval = if choice == "approve" {
        crate::chat::artifacts::Approval::Approved
    } else {
        crate::chat::artifacts::Approval::ChangesRequested
    };
    crate::api::dispatch(
        hub,
        &crate::api::devices::Caller::Local,
        "setArtifactApproval",
        json!({"botId": bot, "artifactId": id, "approval": approval}),
    )
    .await?;
    if let Some(saved) = hub.store.kv_get(&key(id)).and_then(|saved| serde_json::from_str::<Value>(&saved).ok())
        && saved["version"].as_i64() == version.parse().ok()
        && let Some(ts) = saved["ts"].as_str().filter(|ts| !ts.is_empty())
    {
        let said = if choice == "approve" { "Approved" } else { "Changes requested" };
        let _ = api(
            c,
            "chat.update",
            json!({
                "channel": saved["channel"].as_str().unwrap_or(channel),
                "ts": ts,
                "text": format!("Artifact: {}\n✓ {said} by <@{user}>", artifact.title),
                "blocks": [],
            }),
        )
        .await;
    }
    Ok(())
}

/// Every artifact event while the host runs: a card for each version waiting for review.
pub(super) async fn watching(hub: Arc<Hub>) {
    let mut events = hub.events.subscribe();
    loop {
        let event = match events.recv().await {
            Ok(event) => event,
            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
            Err(tokio::sync::broadcast::error::RecvError::Closed) => return,
        };
        if event["type"] != "artifact" {
            continue;
        }
        if let Err(error) = card(&hub, &event["artifact"]).await {
            tracing::warn!(error = format!("{error:#}"), "Slack artifact review card was not shown");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_names_the_version_and_the_two_choices() {
        let artifact =
            json!({"id": "0f0e6c4e-6b1f-4b6a-9a11-2a3b4c5d6e7f", "botId": "b1", "title": "Landing", "updatedAt": 7});
        let value = blocks(&artifact, "b1", artifact["id"].as_str().unwrap(), 7);
        assert_eq!(value[1]["elements"][0]["value"], "b1|0f0e6c4e-6b1f-4b6a-9a11-2a3b4c5d6e7f|7");
        assert_eq!(value[1]["elements"].as_array().map(Vec::len), Some(2));
        assert!(card_text(&artifact).contains("Landing"));
    }
}
