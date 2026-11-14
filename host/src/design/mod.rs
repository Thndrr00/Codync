//! Design systems and render templates: the brand contract and the shapes a bot follows when it
//! makes anything visual (HTML artifacts, slides, emails, image briefs).
//!
//! The host owns both catalogs and resolves the system a bot picked into a compact brief
//! added to its profile (`chat::context::render`), so every client shows the same
//! choices and the agent needs no client to know about design. A bot without one is
//! told nothing extra; an unknown id is refused when the bot is saved and ignored when
//! an older host reads a newer bot. Templates are offered by id only: they change what a
//! client starts from, never what a saved bot means.

use crate::store::BotConfig;
use anyhow::{Result, bail};
use serde_json::{Value, json};

pub mod catalog;
pub mod lint;
pub mod source;
pub mod templates;
pub use catalog::{SYSTEMS, System, get, is_known};
pub use templates::TEMPLATES;

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &["designSystems", "designTemplates"];

/// A brief longer than this is a sign of a wrong file, not a design system.
pub const MAX_BRIEF: usize = 8 * 1024;

/// What the agent is told about design for this bot: its system's brief plus, when it named one, the
/// OpenDesign project its visual work reads. `None` when it has neither.
pub fn bot_brief(cfg: &BotConfig) -> Option<String> {
    let system = cfg.design_system.as_deref().and_then(get).map(|system| system.brief.to_owned());
    match (system, project_line(cfg)) {
        (None, None) => None,
        (Some(brief), None) | (None, Some(brief)) => Some(brief),
        (Some(system), Some(project)) => Some(format!("{system}\n{project}")),
    }
}

/// The one line a bot with an OpenDesign project is told (`design::source`), empty for one without.
fn project_line(cfg: &BotConfig) -> Option<String> {
    let id = cfg.design_project.as_deref()?.trim();
    (!id.is_empty()).then(|| {
        format!(
            "OpenDesign project: {id}. Before making anything visual, read its DESIGN.md, tokens.css and components with read_design_file."
        )
    })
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

/// Refuses an OpenDesign project id a bot couldn't have picked from the local catalog. Empty means none.
pub fn validate_project(cfg: &BotConfig) -> Result<()> {
    let Some(id) = cfg.design_project.as_deref().map(str::trim) else { return Ok(()) };
    if id.is_empty() {
        return Ok(());
    }
    if id.len() >= 128 {
        bail!("the OpenDesign project id must be under 128 characters");
    }
    if id.chars().any(char::is_control) {
        bail!("the OpenDesign project id can't contain control characters");
    }
    Ok(())
}

/// `designSystems`: the catalog every client renders, from the host.
/// `designTemplates`: the render templates a bot can start from.
pub fn call(method: &str, _b: &Value) -> Result<Value> {
    match method {
        "designSystems" => Ok(json!({"systems": SYSTEMS})),
        "designTemplates" => Ok(json!({"templates": TEMPLATES})),
        other => bail!("unknown design method {other}"),
    }
}

#[cfg(test)]
mod tests;
