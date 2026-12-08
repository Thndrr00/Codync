//! A new bot's defaults, for a client's `createBot` and a bot's `create_bot` (`chat::manage`) alike.

use crate::hub::Hub;
use crate::market;
use crate::store::BotConfig;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::sync::Arc;

/// The bot or group `b` asks for, with the defaults for what the caller left out.
pub async fn with_defaults(hub: &Arc<Hub>, mut b: Value) -> Result<BotConfig> {
    // A ready-made tenant profile is host-owned: its look, brief and kind come from the catalog,
    // not from the caller's copy, and it starts without the access a blank bot would get.
    crate::market::openbot::tenant::apply_to_new_bot(&mut b);
    // A remote profile's endpoint lives in the bot's own agent environment, which is sealed with
    // the credential store. Unlock it here, where a failure can still explain itself.
    if b["catalog"].as_str().and_then(crate::market::openbot::tenant::endpoint).is_some() {
        market::vault::unlock(hub.clone())
            .await
            .context("the credential store is needed to keep a remote agent's endpoint")?;
    }
    b["id"] = "".into();
    // Only the host makes the lead (`chat::lead`).
    b["lead"] = false.into();
    // The person the host put on it (a member's device); a bot with none is the owner's.
    let person = b["person"].as_str().filter(|p| !p.is_empty()).map(str::to_owned);
    // Connectors are on for a new bot unless the client picked them: the shared ones and its person's.
    if b["connectors"].is_null() && b["kind"] != "group" {
        b["connectors"] = default_connectors(hub, person.as_deref()).await?;
    }
    // Skills too: every installed one is on unless the client picked them, but a bot's skill stays with that bot.
    if b["skills"].is_null() && b["kind"] != "group" {
        b["skills"] = json!(market::Installed::Skills.ids(&hub.store)?);
    }
    // And the agent, when the client names none.
    if b["backend"].as_str().is_none_or(str::is_empty) && b["kind"] != "group" {
        let agents = tokio::task::spawn_blocking(super::backends::list).await?;
        b["backend"] = default_backend(&agents).into();
    }
    serde_json::from_value(b).context("invalid bot")
}

/// Every connector a new bot gets. With none saved the credential store stays shut, which is what keeps the
/// lead bot of a new computer from opening it at start-up.
async fn default_connectors(hub: &Arc<Hub>, person: Option<&str>) -> Result<Value> {
    if !market::connectors_saved(&hub.store)? {
        return Ok(json!([]));
    }
    // Without a credential store (headless Linux) no connector can run, so the bot starts with none.
    Ok(match market::vault::unlock(hub.clone()).await {
        Ok(()) => json!(market::connector_ids_for(&hub.store, person)?),
        Err(e) => {
            tracing::warn!(error = format!("{e:#}"), "credential store unavailable; new bot starts without connectors");
            json!([])
        }
    })
}

/// A new bot's agent (`agents` as `backends::list` gives them): Claude when it runs here, else the
/// first one Codync knows that does. A registry agent nobody chose is never the default.
fn default_backend(agents: &[Value]) -> &str {
    let runnable = || agents.iter().filter(|a| a["available"] == true);
    if runnable().any(|a| a["id"] == "claude") {
        return "claude";
    }
    runnable().find(|a| a["curated"] == true).and_then(|a| a["id"].as_str()).unwrap_or("claude")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_agent_is_claude_then_the_first_known_one() {
        assert_eq!(default_backend(&[]), "claude", "nothing installed");
        let mut agents = vec![
            json!({"id": "goose", "available": true, "curated": false}),
            json!({"id": "codex", "available": true, "curated": true}),
            json!({"id": "claude", "available": false, "curated": true}),
        ];
        assert_eq!(default_backend(&agents), "codex");
        agents[2]["available"] = true.into();
        assert_eq!(default_backend(&agents), "claude");
    }
}
