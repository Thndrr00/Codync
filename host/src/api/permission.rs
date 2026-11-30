//! Answering an approval card: one card, or many from the attention inbox, take the same path.

use crate::agent::bot::Cmd;
use crate::hub::Hub;
use crate::store::{Entry, EntryKind};
use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};
use std::sync::Arc;

/// `respondPermission`: answers card `entry_id` with `option_id` (and keeps an "always allow" `rule`).
pub(super) async fn respond(
    hub: &Arc<Hub>,
    entry_id: &str,
    option_id: Option<&str>,
    rule: Option<&Value>,
) -> Result<Value> {
    let e = card(hub, entry_id)?;
    // The card is the effect's key: the first decision is the one that happens. The same
    // answer again (another device, a retry) gets the card back; a different one is refused.
    match e.data["status"].as_str() {
        Some("pending") => {}
        Some("answered") if e.data["selected"].as_str() == option_id => return Ok(json!({"entry": e})),
        Some("answered") => bail!("This approval was already answered with another choice"),
        _ => bail!("This approval is closed: its turn ended or was stopped"),
    }
    // "Always allow" with a rule: check it, and keep it for the bot before the answer goes out.
    if let Some(rule) = rule.filter(|rule| rule.is_object()) {
        save_always_rule(hub, &e, option_id, rule)?;
    }
    if e.data["mcpToolCallId"].is_string() {
        crate::market::vault::unlock(hub.clone()).await?;
    }
    if crate::mcp::policy::respond(hub, entry_id, option_id)? {
        return Ok(json!({}));
    }
    // A terminal session's hook is waiting for this, not a bot actor.
    if hub.external.answer(hub, entry_id, option_id) {
        return Ok(json!({}));
    }
    // A card in a group belongs to the bot that asked.
    let bot = e.data["author"].as_str().unwrap_or(&e.bot_id);
    hub.send_cmd(bot, Cmd::Permission { entry_id: entry_id.to_owned(), option_id: option_id.map(str::to_owned) })?;
    Ok(json!({}))
}

/// The approval card `entry_id`, refused when it is some other entry.
pub(super) fn card(hub: &Hub, entry_id: &str) -> Result<Entry> {
    let e = hub.store.entry(entry_id).ok_or_else(|| anyhow!("unknown card"))?;
    if e.kind != EntryKind::Permission.as_str() {
        bail!("That isn't an approval card");
    }
    Ok(e)
}

/// The card's one-time option of `kind` (`allow_once` / `reject_once`), for answering many cards at once.
pub(super) fn once_option(card: &Entry, kind: &str) -> Option<String> {
    card.data["options"]
        .as_array()?
        .iter()
        .find(|option| option["kind"] == kind)
        .and_then(|option| option["optionId"].as_str())
        .map(str::to_owned)
}

/// Adds the rule that goes with an "always allow" answer to the card's bot. Only `allow_always`
/// carries one, and a rule that chains commands or allows what no bot may run is refused.
fn save_always_rule(hub: &Hub, card: &Entry, option_id: Option<&str>, rule: &Value) -> Result<()> {
    let chosen_always = card.data["options"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|option| option["optionId"].as_str() == option_id && option["kind"] == "allow_always");
    if !chosen_always {
        bail!("A rule is saved only with \"always allow\"");
    }
    let rule: crate::agent::approval_rules::ApprovalRule = serde_json::from_value(rule.clone())?;
    crate::agent::always_rule::check(&rule).map_err(|refusal| anyhow!(refusal.reason()))?;
    let row = hub.store.bot(&card.bot_id)?.filter(|row| !row.deleted).ok_or_else(|| anyhow!("unknown bot"))?;
    let rules = crate::agent::always_rule::added(&row.config.approval_rules, rule);
    hub.update_bot(&json!({"id": card.bot_id, "approvalRules": rules}))?;
    Ok(())
}
