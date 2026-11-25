//! What happens to a design once it is in the Library: a handoff pull request, visual baselines,
//! token drift and brand lint, retention, and a backup that restores whole.
//!
//! Every method reads the artifact the host already stores (`chat::artifacts`) and the design
//! system the bot follows (`design::catalog`); nothing here calls a git host or a remote service.
//! `open_handoff_pr` asks the bot's own agent to do the work, and `visual_test` and
//! `visualTestAll` use the same hidden renderer a video's stills use (`chat::video`).
//! The `audit` submodule adds what the desktop's page measured: axe-core's violations merged with
//! this lint (`artifactAudit`) and the viewer's Lighthouse-lite numbers with their deltas
//! (`artifactMetrics`).

use crate::chat::artifacts::{self, Artifact};
use crate::design::{lint, tokens_css};
use crate::hub::Hub;
use crate::store::BotRow;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::sync::Arc;

#[path = "audit.rs"]
mod audit;
#[path = "backup.rs"]
mod backup;
#[path = "drift.rs"]
mod drift;
#[path = "handoff_pr.rs"]
mod handoff_pr;
#[path = "tokens_watch.rs"]
pub(crate) mod tokens_watch;
#[path = "visual.rs"]
mod visual;

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &[
    "open_handoff_pr",
    "visual_test",
    "visualTestAll",
    "artifactAudit",
    "artifactMetrics",
    "designLint",
    "designDrift",
    "setArtifactRetention",
    "watchDesignTokens",
    "backupLibrary",
    "restoreLibrary",
];

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "open_handoff_pr" => handoff_pr::call(hub, b).await,
        "visual_test" => visual::call(hub, b).await,
        "visualTestAll" => visual::all(hub, b).await,
        "designLint" => design_lint(hub, b),
        "designDrift" => drift::call(hub, b),
        "setArtifactRetention" => set_retention(hub, b),
        "watchDesignTokens" => tokens_watch::call(hub, b),
        "backupLibrary" => backup::backup(hub, b).await,
        "restoreLibrary" => backup::restore(hub, b).await,
        other if audit::METHODS.contains(&other) => audit::call(hub, other, b),
        other => bail!("unknown design library method {other}"),
    }
}

/// `setArtifactRetention {days?}`: how long a bot's artifact versions stay, `0` for every version
/// the ten-version cap allows. Left out, it returns to the default of 30 days. Prunes what the
/// setting already makes old.
fn set_retention(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let days = match b.get("days") {
        None | Some(Value::Null) => crate::chat::artifact_versions::DEFAULT_RETENTION_DAYS,
        Some(value) => value.as_u64().context("`days` must be a whole number")?,
    };
    crate::chat::artifact_versions::set_retention(&hub.store, days)?;
    let removed = crate::chat::artifact_versions::prune_all(&hub.store, days)?;
    Ok(json!({"days": days, "pruned": removed}))
}

/// `designLint {botId, artifactId}`: the accessibility lint plus, when the bot follows a design
/// system, the colors and fonts outside that system's palette and stacks.
fn design_lint(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let bot = bot_id(b)?;
    let id = artifact_id(b)?;
    let row = bot_row(hub, bot)?;
    let artifact = published(hub, bot, id)?;
    let html = read_html(&artifact)?;
    let (issues, branded) = audit::lint_issues(hub, &row, &html);
    Ok(json!({
        "issues": issues,
        "system": branded,
        "artifactId": artifact.id,
    }))
}

fn bot_id(b: &Value) -> Result<&str> {
    b["botId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`botId` is required")
}

fn artifact_id(b: &Value) -> Result<&str> {
    b["artifactId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`artifactId` is required")
}

/// The bot, alive, and with a workspace a client can write beside.
pub(crate) fn bot_row(hub: &Hub, bot: &str) -> Result<BotRow> {
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("unknown bot")?;
    Ok(row)
}

/// A published artifact of `bot`.
pub(crate) fn published(hub: &Hub, bot: &str, id: &str) -> Result<Artifact> {
    let artifact = artifacts::get(&hub.store, bot, id).context("unknown artifact")?;
    if !artifact.is_public() {
        bail!("artifact is not yet published");
    }
    Ok(artifact)
}

/// The artifact's current HTML as text, the way a read opens it (lossy, like the publish lint).
pub(crate) fn read_html(artifact: &Artifact) -> Result<String> {
    let path = artifacts::html_path(&artifact.bot_id, &artifact.id)?;
    let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// A design system's palette: one `(token, #rrggbb)` pair per color.
pub(crate) type Palette = Vec<(String, String)>;

/// A design system's palette as tokens the artifact can use, for drift.
pub(crate) fn palette(store: &crate::store::Store, id: &str) -> Result<(String, Palette)> {
    let (name, css) = tokens_css(store, id)?;
    Ok((name, lint::token_colors(&css)))
}

#[cfg(test)]
#[path = "audit_tests.rs"]
mod audit_tests;
#[cfg(test)]
#[path = "library_fixtures.rs"]
mod fixtures;
#[cfg(test)]
#[path = "library_tests.rs"]
mod tests;
