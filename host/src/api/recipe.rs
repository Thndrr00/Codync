//! Turning a recipe into bots: a marketplace agent, or a plugin's `scenario` or `bundle`.
//!
//! Every bot goes through the same defaults as one the user makes (`agent::new_bot`), so a recipe
//! never turns on more access than a blank bot gets. An install is all or nothing: a routine that
//! can't be saved removes the bot just created, and a team that can't be completed removes every
//! bot the call made.

use crate::hub::Hub;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::sync::Arc;

/// One bot a recipe installs: its `createBot` draft and the routines that run when it wakes.
pub(super) struct Bot {
    pub body: Value,
    pub routines: Vec<Value>,
}

/// Creates one bot and its routines.
pub(super) async fn install(hub: &Arc<Hub>, bot: Bot) -> Result<Value> {
    let created = create(hub, &bot.body).await?;
    let id = created["id"].as_str().context("created bot has an id")?.to_owned();
    if let Err(e) = add_routines(hub, &id, &bot.routines) {
        remove(hub, &id).await;
        return Err(e);
    }
    Ok(created)
}

/// Creates the bots and the group led by the first one.
pub(super) async fn install_team(hub: &Arc<Hub>, name: &str, purpose: &str, bots: Vec<Bot>) -> Result<Value> {
    let mut created = Vec::new();
    let result = create_team(hub, name, purpose, bots, &mut created).await;
    if result.is_err() {
        for id in created {
            remove(hub, &id).await;
        }
    }
    result.map(|group| json!({"bot": group}))
}

async fn create_team(
    hub: &Arc<Hub>,
    name: &str,
    purpose: &str,
    bots: Vec<Bot>,
    created: &mut Vec<String>,
) -> Result<Value> {
    for bot in bots {
        let installed = install(hub, bot).await?;
        created.push(installed["id"].as_str().context("created bot has an id")?.to_owned());
    }
    let group = json!({
        "kind": "group",
        "name": name,
        "description": purpose,
        "members": created.clone(),
        "chiefBotId": created.first(),
    });
    create(hub, &group).await
}

async fn create(hub: &Arc<Hub>, body: &Value) -> Result<Value> {
    let cfg = crate::agent::new_bot::with_defaults(hub, body.clone()).await?;
    let hub = hub.clone();
    tokio::task::spawn_blocking(move || hub.create_bot(cfg)).await?
}

fn add_routines(hub: &Hub, id: &str, routines: &[Value]) -> Result<()> {
    for routine in routines {
        hub.routines.save(hub, id, routine)?;
    }
    Ok(())
}

/// Removes a bot a failed install created; one that can't be removed is logged, never hidden.
async fn remove(hub: &Arc<Hub>, id: &str) {
    let hub = hub.clone();
    let target = id.to_owned();
    let removed = tokio::task::spawn_blocking(move || hub.delete_bot(&target)).await;
    if let Err(e) = removed.map_err(anyhow::Error::from).and_then(|r| r) {
        tracing::warn!(bot = %id, error = format!("{e:#}"), "couldn't remove a bot from a failed install");
    }
}
