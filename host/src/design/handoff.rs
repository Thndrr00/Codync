//! Handoff deliverables after an artifact is approved: a Storybook of the exported components, an
//! export for Figma or Penpot, a component folder for one of the app targets, and the checklist a
//! handoff must pass before it ships.
//!
//! Nothing here calls a design tool or a git host. `storybook` writes static pages beside the
//! components the handoff left in `design-handoff/`, `exportDesign` writes an SVG (the artifact's
//! render when the host can capture it) or a Penpot-compatible JSON skeleton, `exportSpec` writes
//! the artifact's component spec for React, Vue, Svelte, `SwiftUI` or Compose, and
//! `handoffChecklist` reads what the workspace and the artifact already say.

use crate::design::library::bot_row;
use crate::hub::Hub;
use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

mod checklist;
mod export;
mod spec;
mod storybook;

pub const METHODS: &[&str] = &["storybook", "exportDesign", "exportSpec", "handoffChecklist"];

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "storybook" => storybook::storybook(hub, b),
        "exportDesign" => export::export_design(hub, b).await,
        "exportSpec" => spec::export_spec(hub, b).await,
        "handoffChecklist" => checklist::checklist(hub, b),
        other => bail!("unknown design handoff method {other}"),
    }
}

fn bot_id(b: &Value) -> Result<&str> {
    b["botId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`botId` is required")
}

fn artifact_id(b: &Value) -> Result<&str> {
    b["artifactId"].as_str().map(str::trim).filter(|id| !id.is_empty()).context("`artifactId` is required")
}

/// The bot's workspace, which every deliverable here writes inside.
fn workspace(hub: &Hub, bot: &str) -> Result<BotWorkspace> {
    let row = bot_row(hub, bot)?;
    anyhow::ensure!(!row.config.is_group(), "a group has no workspace to hand a design off from");
    let cwd = row.config.cwd.trim();
    anyhow::ensure!(!cwd.is_empty(), "This bot has no workspace folder yet; give it one in its settings.");
    let path = PathBuf::from(cwd);
    anyhow::ensure!(path.is_dir(), "The bot's workspace folder {} isn't there.", path.display());
    Ok(BotWorkspace { row, path })
}

struct BotWorkspace {
    row: crate::store::BotRow,
    path: PathBuf,
}

/// `Q1 report` → `q1-report`: one lowercase component a file name can use.
fn slug(title: &str) -> String {
    let mut slug = String::new();
    for character in title.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
        if slug.len() >= 60 {
            break;
        }
    }
    let slug = slug.trim_matches('-');
    if slug.is_empty() { "design".to_owned() } else { slug.to_owned() }
}

/// Text for HTML or XML: the five characters that would change the document's structure.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }
    escaped
}

#[cfg(test)]
#[path = "handoff_tests.rs"]
mod tests;
