//! An artifact waiting for review, posted into the Discord channel its bot is bound to, with
//! **Approve** and **Request changes** buttons. The buttons carry the artifact's bot, its id and the
//! version they were made for; a press turns into `setArtifactApproval`, and the card settles with
//! the choice, whichever client answered first.

use super::{Arc, Hub, Result, Value, client, json, load};
use crate::store::now_ms;

/// Where a posted card is, so a press can settle it and a new publish doesn't post twice.
fn key(artifact: &str) -> String {
    format!("channel.review.discord.{artifact}")
}

/// The buttons a card shows, in order.
const OPTIONS: &[(&str, &str)] = &[("Approve", "approve"), ("Request changes", "changes")];

fn card_text(artifact: &Value) -> String {
    let title = artifact["title"].as_str().unwrap_or("Artifact");
    format!("Artifact: {title}\nApprove it, or ask for changes.")
}

/// Posts the card for one artifact event, once per version. A bot bound to several channels gets one
/// in the first: the card is a review prompt, not a broadcast.
pub(super) async fn card(hub: &Arc<Hub>, artifact: &Value) -> Result<()> {
    let Some(id) = artifact["id"].as_str() else { return Ok(()) };
    let Some(bot) = artifact["botId"].as_str() else { return Ok(()) };
    let Some(version) = artifact["updatedAt"].as_i64() else { return Ok(()) };
    if artifact["approval"].as_str() == Some("approved") {
        return Ok(());
    }
    let Some(c) = load(&hub.store)? else { return Ok(()) };
    let Some(binding) = c.bindings.iter().find(|binding| binding.bot_id == bot) else { return Ok(()) };
    let shown = hub
        .store
        .kv_get(&key(id))
        .and_then(|saved| serde_json::from_str::<Value>(&saved).ok())
        .and_then(|saved| saved["version"].as_i64());
    if shown == Some(version) {
        return Ok(());
    }
    let buttons: Vec<(String, String)> = OPTIONS
        .iter()
        .map(|(label, action)| ((*label).to_owned(), format!("a|{bot}|{id}|{version}|{action}")))
        .collect();
    let message =
        client::card(&super::Endpoint::discord(), &c.bot_token, &binding.channel_id, &card_text(artifact), &buttons)
            .await?;
    hub.store.kv_set(
        &key(id),
        &json!({"channel": binding.channel_id.as_str(), "message": message, "version": version, "at": now_ms()})
            .to_string(),
    )?;
    Ok(())
}

/// A press on one of a card's buttons: the artifact's approval changes and the card says who chose.
pub(super) async fn pressed(
    hub: &Arc<Hub>,
    c: &super::Config,
    user: &str,
    channel: &str,
    custom_id: &str,
) -> Result<Option<String>> {
    let mut parts = custom_id.split('|');
    let (Some("a"), Some(bot), Some(id), Some(version), Some(action)) =
        (parts.next(), parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Ok(None);
    };
    if !c.bindings.iter().any(|binding| {
        binding.bot_id == bot && binding.channel_id == channel && binding.allowed_users.iter().any(|u| u == user)
    }) {
        return Ok(Some("You are not allowed to answer this.".into()));
    }
    let Some(artifact) = crate::chat::artifacts::get(&hub.store, bot, id) else {
        return Ok(Some("That artifact is gone.".into()));
    };
    if artifact.updated_at.to_string() != version {
        return Ok(Some("That artifact changed since this card was posted.".into()));
    }
    let approval = match action {
        "approve" => crate::chat::artifacts::Approval::Approved,
        "changes" => crate::chat::artifacts::Approval::ChangesRequested,
        _ => return Ok(Some("That button is not for this.".into())),
    };
    crate::api::dispatch(
        hub,
        &crate::api::devices::Caller::Local,
        "setArtifactApproval",
        json!({"botId": bot, "artifactId": id, "approval": approval}),
    )
    .await?;
    let said = if action == "approve" { "Approved" } else { "Changes requested" };
    if let Some(saved) = hub.store.kv_get(&key(id)).and_then(|saved| serde_json::from_str::<Value>(&saved).ok())
        && saved["version"].as_i64() == version.parse().ok()
    {
        let channel = saved["channel"].as_str().unwrap_or(channel);
        let message = saved["message"].as_str().unwrap_or_default();
        let text = format!("Artifact: {}\n✓ {said} by <@{user}>", artifact.title);
        client::settle(&super::Endpoint::discord(), &c.bot_token, channel, message, &text).await?;
    }
    Ok(Some(said.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_button_names_the_version_it_was_posted_for() {
        let artifact = json!({"id": "0f0e6c4e-6b1f-4b6a-9a11-2a3b4c5d6e7f", "botId": "b1", "title": "Landing", "updatedAt": 7, "approval": "draft"});
        let id = format!("a|b1|{}|7|approve", artifact["id"].as_str().unwrap());
        let mut parts = id.split('|');
        assert_eq!(
            (parts.next(), parts.next(), parts.next(), parts.next(), parts.next()),
            (Some("a"), Some("b1"), artifact["id"].as_str(), Some("7"), Some("approve"))
        );
        assert!(card_text(&artifact).contains("Landing"));
        assert_eq!(OPTIONS.len(), 2);
    }
}
