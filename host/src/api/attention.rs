//! `attentionInbox` and `attentionAction`: the unified inbox (`chat::attention`), with snoozes kept per device.

use super::devices::Caller;
use crate::chat::attention::{self, Action, Filter};
use crate::hub::Hub;
use crate::store::now_ms;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

pub(super) const METHODS: &[&str] = &["attentionInbox", "attentionAction"];

pub(super) async fn call(hub: &Arc<Hub>, caller: &Caller, method: &str, body: &Value) -> Result<Value> {
    let device = caller.device_key().to_owned();
    if method == "attentionAction" {
        return act(hub, &device, body).await;
    }
    let filter: Filter = if body.is_null() {
        Filter::default()
    } else {
        serde_json::from_value(body.clone()).context("invalid inbox filter")?
    };
    let hub = hub.clone();
    tokio::task::spawn_blocking(move || {
        let now = now_ms();
        let items = attention::gather(&hub, now)?;
        let snoozed = hub.store.attention_snoozed(&device, now)?;
        let counts = attention::counts(&items, &snoozed);
        let total: usize = counts.values().sum();
        let asleep = items.iter().filter(|item| snoozed.contains_key(&item.key)).count();
        Ok(json!({
            "items": attention::shown(items, &snoozed, &filter, now),
            "counts": counts,
            "total": total,
            "snoozed": asleep,
        }))
    })
    .await?
}

/// Runs one action on every item in `keys`; each item succeeds or fails on its own.
async fn act(hub: &Arc<Hub>, device: &str, body: &Value) -> Result<Value> {
    let action: Action = serde_json::from_value(body["action"].clone()).context("unknown inbox action")?;
    let keys: Vec<String> = serde_json::from_value(body["keys"].clone()).context("keys is required")?;
    attention::checked_keys(&keys)?;
    let now = now_ms();
    match action {
        Action::Snooze => {
            let until = body["until"].as_i64().context("until is required")?;
            ensure!(until > now, "pick a time in the future");
            hub.store.snooze_attention(device, &keys, Some(until), now)?;
            return Ok(json!({"results": keys.iter().map(|key| json!({"key": key, "ok": true})).collect::<Vec<_>>()}));
        }
        Action::Wake => {
            hub.store.snooze_attention(device, &keys, None, now)?;
            return Ok(json!({"results": keys.iter().map(|key| json!({"key": key, "ok": true})).collect::<Vec<_>>()}));
        }
        Action::Approve | Action::Reject | Action::Retry => {}
    }
    let mut results = Vec::with_capacity(keys.len());
    for key in &keys {
        let outcome = match action {
            Action::Retry => retry(hub, key),
            _ => answer(hub, key, action).await,
        };
        results.push(match outcome {
            Ok(()) => json!({"key": key, "ok": true}),
            Err(error) => json!({"key": key, "ok": false, "error": format!("{error:#}")}),
        });
    }
    Ok(json!({"results": results}))
}

/// Answers one approval card with its one-time allow or reject choice, or one artifact's review.
async fn answer(hub: &Arc<Hub>, key: &str, action: Action) -> Result<()> {
    if let Some(rest) = key.strip_prefix("review:") {
        let (bot, artifact) = rest.split_once(':').context("unknown review item")?;
        crate::chat::artifacts::set_approval(hub, bot, artifact, review_approval(action), "You")?;
        return Ok(());
    }
    let entry = key.strip_prefix("approval:").ok_or_else(|| anyhow!("only approvals can be approved or rejected"))?;
    let card = super::permission::card(hub, entry)?;
    let kind = if action == Action::Approve { "allow_once" } else { "reject_once" };
    let Some(option) = super::permission::once_option(&card, kind) else {
        bail!("This approval has no one-time choice: open it to answer");
    };
    super::permission::respond(hub, entry, Some(&option), None).await?;
    Ok(())
}

/// An artifact review's answer: approving accepts it; rejecting sends it back to draft, out of the inbox.
fn review_approval(action: Action) -> crate::chat::artifacts::Approval {
    if action == Action::Approve {
        crate::chat::artifacts::Approval::Approved
    } else {
        crate::chat::artifacts::Approval::Draft
    }
}

/// Retries one failed routine run that waits on the user.
fn retry(hub: &Hub, key: &str) -> Result<()> {
    let run = key.strip_prefix("routine:").ok_or_else(|| anyhow!("only routine runs can be retried"))?;
    let owner = hub
        .store
        .bots()?
        .into_iter()
        .filter(|row| !row.deleted)
        .map(|row| row.config.id)
        .find(|bot| hub.routines.runs_for(bot).iter().any(|r| r.id == run))
        .context("this run can't be retried anymore")?;
    hub.routines.retry(hub, &owner, run)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chat::artifacts::Approval;

    #[test]
    fn a_batch_review_approves_or_sends_the_artifact_back_to_draft() {
        assert_eq!(review_approval(Action::Approve), Approval::Approved);
        assert_eq!(review_approval(Action::Reject), Approval::Draft);
    }
}
