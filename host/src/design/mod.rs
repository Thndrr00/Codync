//! Design systems: the brand contract a bot follows when it makes anything visual
//! (HTML artifacts, slides, emails, image briefs).
//!
//! The host owns the catalog and resolves the one a bot picked into a compact brief
//! added to its profile (`chat::context::render`), so every client shows the same
//! choices and the agent needs no client to know about design. A bot without one is
//! told nothing extra; an unknown id is refused when the bot is saved and ignored when
//! an older host reads a newer bot.

use crate::store::BotConfig;
use anyhow::{Result, bail};
use serde_json::{Value, json};

pub mod catalog;
pub mod lint;
pub mod source;
pub use catalog::{SYSTEMS, System, get, is_known};

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &["designSystems"];

/// A brief longer than this is a sign of a wrong file, not a design system.
pub const MAX_BRIEF: usize = 8 * 1024;

/// What the agent is told for this bot's design system, if it has one.
pub fn bot_brief(cfg: &BotConfig) -> Option<&'static str> {
    let id = cfg.design_system.as_deref()?;
    get(id).map(|system| system.brief)
}

/// Refuses an id this host doesn't have. Called for every bot save (`hub::validate`).
pub fn validate(cfg: &BotConfig) -> Result<()> {
    let Some(id) = cfg.design_system.as_deref() else { return Ok(()) };
    if id.trim().is_empty() {
        bail!("design system must be one of the available ids, or null for none");
    }
    if !is_known(id) {
        bail!("unknown design system {id}");
    }
    Ok(())
}

/// `designSystems`: the catalog every client renders, from the host.
pub fn call(method: &str, _b: &Value) -> Result<Value> {
    match method {
        "designSystems" => Ok(json!({"systems": SYSTEMS})),
        other => bail!("unknown design method {other}"),
    }
}

#[cfg(test)]
mod tests;
