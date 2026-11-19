//! Design systems and render templates: the brand contract and the shapes a bot follows when it
//! makes anything visual (HTML artifacts, slides, emails, image briefs).
//!
//! The host owns both catalogs and resolves the system a bot picked into a compact brief
//! added to its profile (`chat::context::render`), so every client shows the same
//! choices and the agent needs no client to know about design. A bot without one is
//! told nothing extra; an unknown id is refused when the bot is saved and ignored when
//! an older host reads a newer bot. Templates are offered by id only: they change what a
//! client starts from, never what a saved bot means.
//!
//! Besides Codync's built-ins, `design::custom` holds systems imported from a public site
//! (`design::brand`); `designSystems` lists them after the built-ins and a bot may name one.
//! `design::directions` are the five named looks a bot offers when the user hasn't picked one.
//! `design::package` unpacks a local design package into a bot's workspace (`importDesignPackage`).
//! `design::prompts` is the attribution-free image prompt catalog (`designPrompts`).
//! `design::projects` shares a workspace folder with the account's team on this computer
//! (`designProjectsShared`, `shareDesignProject`), and tells a member bot to read it.
//! `design::library` covers what happens after a publish: a handoff pull request, visual baselines,
//! token drift and brand lint, retention, and a Library backup.
//! `design::activity` keeps those projects' recent history (`designActivity`), and `design::review` makes a
//! local, account-free review link for one artifact (`reviewerLink`).

use crate::store::{BotConfig, Store};
use anyhow::{Result, bail};
use serde_json::{Value, json};

pub mod activity;
pub mod brand;
pub mod catalog;
pub mod custom;
pub mod directions;
pub mod lint;
pub mod library;
pub mod package;
pub mod projects;
pub mod prompts;
pub mod references;
pub mod review;
pub mod source;
pub mod studio;
pub mod templates;
pub mod tokens;
pub use catalog::{SYSTEMS, System, get, is_known};
pub use templates::{TEMPLATES, THEMES};

/// Methods this module answers (see `api::dispatch`).
pub const METHODS: &[&str] = &["designSystems", "designTemplates", "designDirections", "designTokens", "designPrompts"];

/// A brief longer than this is a sign of a wrong file, not a design system.
pub const MAX_BRIEF: usize = 8 * 1024;

/// What the agent is told about design for this bot: its system's brief plus, when it named one, the
/// OpenDesign project its visual work reads, the shared design projects it belongs to, and the files the
/// user marked as references. `None` when it has none of them.
pub fn bot_brief(store: &Store, cfg: &BotConfig) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if let Some(id) = cfg.design_system.as_deref().filter(|id| !id.trim().is_empty()) {
        if let Some(system) = get(id) {
            parts.push(system.brief.to_owned());
        } else if let Some(imported) = custom::get(store, id) {
            parts.push(imported.brief);
        }
    }
    if let Some(project) = project_line(cfg) {
        parts.push(project);
    }
    if let Some(shared) = projects::line(store, &cfg.id) {
        parts.push(shared);
    }
    if let Some(references) = references::line(store, &cfg.id) {
        parts.push(references);
    }
    (!parts.is_empty()).then(|| parts.join("\n"))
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
pub fn validate(store: &Store, cfg: &BotConfig) -> Result<()> {
    let Some(id) = cfg.design_system.as_deref() else { return Ok(()) };
    if id.trim().is_empty() {
        bail!("design system must be one of the available ids, or null for none");
    }
    if !is_known(id) && custom::get(store, id).is_none() {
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

/// The CSS `id` names as `tokens.css`: a built-in system's own values, or an imported brand's swatch over the
/// default system's type, shape and layout. `Ok((name, css))`, refused for an id this host doesn't have.
pub fn tokens_css(store: &Store, id: &str) -> Result<(String, String)> {
    if let Some(system) = get(id) {
        return Ok((system.name.to_owned(), tokens::css(system)));
    }
    if let Some(imported) = custom::get(store, id) {
        let Some(base) = SYSTEMS.first() else { bail!("this host has no default design system") };
        return Ok((imported.name.clone(), tokens::css_imported(&imported, base)));
    }
    bail!("unknown design system {id}")
}

/// `designSystems`: the catalog every client renders, from the host, built-ins first and then the
/// systems imported from a site. `designTemplates`: the render templates a bot can start from and
/// the deck themes their ids name. `designDirections`: the five named looks a bot offers.
/// `designTokens`: a system's CSS (`tokens.css`), so a client can show it or copy it; the default
/// system when `systemId` is left out. `designPrompts`: the image prompt catalog and the categories
/// a client filters it by.
pub fn call(store: &Store, method: &str, b: &Value) -> Result<Value> {
    match method {
        "designSystems" => {
            let mut systems: Vec<Value> = Vec::with_capacity(SYSTEMS.len());
            for system in SYSTEMS {
                systems.push(serde_json::to_value(system)?);
            }
            for system in custom::list(store) {
                systems.push(serde_json::to_value(&system)?);
            }
            Ok(json!({"systems": systems}))
        }
        "designTemplates" => Ok(json!({"templates": TEMPLATES, "themes": THEMES})),
        "designDirections" => Ok(json!({"directions": directions::DIRECTIONS})),
        "designPrompts" => Ok(json!({"prompts": prompts::PROMPTS, "categories": prompts::CATEGORIES})),
        "designTokens" => {
            let requested = b["systemId"].as_str().map(str::trim).filter(|id| !id.is_empty());
            // The default the picker starts on (`catalog::SYSTEMS` ships `neutral` first).
            let id = requested.unwrap_or("neutral");
            let (name, css) = tokens_css(store, id)?;
            Ok(json!({"systemId": id, "name": name, "css": css}))
        }
        other => bail!("unknown design method {other}"),
    }
}

#[cfg(test)]
mod tests;
