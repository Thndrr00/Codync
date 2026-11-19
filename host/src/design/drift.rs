//! Token drift: what a bot's newest artifact uses that its design system doesn't offer, and which
//! palette tokens the artifact never uses.
//!
//! The check is deliberately textual: it reads the artifact's HTML as the host stores it and
//! compares the hex colors in its CSS with the palette `tokens.css` declares. A color written in
//! the copy (an example code sample) counts like one in a rule; the report is advice, not a gate.

use super::{bot_id, bot_row, lint, palette, read_html};
use crate::chat::artifacts;
use crate::hub::Hub;
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::sync::Arc;

/// The most hex colors a report lists; a page past this has a palette problem of its own.
const MAX_EXTRA: usize = 40;

/// `designDrift {botId}`: `missing` names the palette tokens the newest artifact never uses,
/// `extra` lists the hex colors outside the palette, and `ok` says both are empty.
pub fn call(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let row = bot_row(hub, bot)?;
    let system_id = row
        .config
        .design_system
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .context("this bot follows no design system yet; the user picks one first")?;
    let (system, tokens) = palette(&hub.store, system_id)?;
    let Some(artifact) = artifacts::list(&hub.store, bot).into_iter().find(|artifact| artifact.is_public()) else {
        return Ok(json!({
            "missing": [],
            "extra": [],
            "ok": true,
            "systemId": system_id,
            "system": system,
            "artifactId": Value::Null,
        }));
    };
    let used = unique(lint::hexes(&read_html(&artifact)?));
    let allowed: Vec<&str> = tokens.iter().map(|(_, color)| color.as_str()).collect();
    let missing: Vec<&str> =
        tokens.iter().filter(|(_, color)| !used.contains(color)).map(|(name, _)| name.as_str()).collect();
    let mut extra: Vec<String> =
        used.into_iter().filter(|color| !allowed.iter().any(|allowed| *allowed == color.as_str())).collect();
    extra.truncate(MAX_EXTRA);
    Ok(json!({
        "missing": missing,
        "extra": extra,
        "ok": missing.is_empty() && extra.is_empty(),
        "systemId": system_id,
        "system": system,
        "artifactId": artifact.id,
    }))
}

fn unique(values: Vec<String>) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for value in values {
        if !kept.contains(&value) {
            kept.push(value);
        }
    }
    kept
}
