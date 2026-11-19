//! A bot's token file follows its design system: `watchDesignTokens` records the file, and every
//! publish of that bot rewrites it when the system's sheet changed since the last publish.
//!
//! The rewrite is exactly `write_design_tokens`, so the file the watch keeps current is the file
//! the agent itself would write. The notice that follows is one line in the bot's chat: the person
//! sees the tokens move with the design, not behind their back.

use super::{bot_id, bot_row};
use crate::design::tokens_css;
use crate::hub::Hub;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::sync::Arc;

const PREFIX: &str = "design.tokens.watch.";

/// One watched token file: where it is and the sheet it was last written from.
#[derive(Clone, Debug, Deserialize, Serialize)]
struct Watch {
    /// Relative to the bot's workspace, as `write_design_tokens` takes it.
    path: String,
    /// The SHA-256 of the CSS last written, so an unchanged system writes nothing.
    sha256: String,
}

fn key(bot: &str) -> String {
    format!("{PREFIX}{bot}")
}

/// `watchDesignTokens {botId, path, on}`: keeps `path` current on every publish of that bot, or
/// takes the watch off. The path is checked now, so a later publish only writes.
pub fn call(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let on = b["on"].as_bool().context("`on` must be true or false")?;
    if !on {
        hub.store.kv_delete(&key(bot))?;
        return Ok(json!({"watching": false, "botId": bot}));
    }
    let row = bot_row(hub, bot)?;
    if row.config.is_group() {
        anyhow::bail!("a group has no workspace to write tokens in");
    }
    let path = b["path"].as_str().map(str::trim).filter(|path| !path.is_empty()).context("`path` is required")?;
    let target = crate::chat::design::tokens_path(&row.config.cwd, Some(path))?;
    let system = row
        .config
        .design_system
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .context("this bot follows no design system yet; the user picks one first")?;
    let (name, css) = tokens_css(&hub.store, system)?;
    // A file that already holds this sheet is the state the watch starts from; a missing or stale
    // one makes the next publish write it, so the watch never starts by doing nothing.
    let matches = std::fs::read_to_string(&target).is_ok_and(|text| text == css);
    let watch = Watch { path: path.to_owned(), sha256: if matches { digest(&css) } else { String::new() } };
    hub.store.kv_set(&key(bot), &serde_json::to_string(&watch)?)?;
    Ok(json!({
        "watching": true,
        "botId": bot,
        "path": watch.path,
        "systemId": system,
        "system": name,
        "sha256": watch.sha256,
    }))
}

/// After a publish: rewrite the watched file when the bot's design system sheet changed, and
/// answer the one-line notice to post. `None` when the bot watches nothing or nothing changed.
pub async fn after_publish(hub: &Arc<Hub>, bot: &str) -> Option<String> {
    let watch: Watch = serde_json::from_str(&hub.store.kv_get(&key(bot))?).ok()?;
    let row = hub.store.bot(bot).ok().flatten().filter(|row| !row.deleted)?;
    let system = row.config.design_system.as_deref().map(str::trim).filter(|id| !id.is_empty())?;
    let (name, css) = tokens_css(&hub.store, system).ok()?;
    let sha256 = digest(&css);
    if sha256 == watch.sha256 {
        return None;
    }
    let rewrite =
        crate::chat::design::call(hub, bot, "write_design_tokens", &json!({"path": watch.path, "overwrite": true}))
            .await;
    match rewrite {
        Ok(_) => {
            let next = Watch { path: watch.path.clone(), sha256 };
            match serde_json::to_string(&next) {
                Ok(text) => {
                    if let Err(error) = hub.store.kv_set(&key(bot), &text) {
                        tracing::warn!(error = format!("{error:#}"), "saving the token watch");
                    }
                }
                Err(error) => tracing::warn!(%error, "saving the token watch"),
            }
            Some(format!("Design tokens in {} now follow {name}.", watch.path))
        }
        Err(error) => {
            tracing::warn!(error = format!("{error:#}"), "rewriting the watched design tokens");
            None
        }
    }
}

fn digest(css: &str) -> String {
    crate::chat::files::digest_hex(&Sha256::digest(css.as_bytes()))
}
