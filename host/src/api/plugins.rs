//! Plugins (`market::plugins`): an `open-design.json` package installed from a folder, an https
//! archive or this computer's registry.
//!
//! Staging never runs anything and never installs anything: the payload waits in quarantine,
//! unapproved. `approvePlugin` is the owner's review, and approval is what installs the payload:
//! a `skill` copies its folders into `~/.codync/skills`, a `scenario` creates a bot with the
//! plugin's instructions, skills, routines and design system, and a `bundle` creates a team of
//! bots and their group, all or nothing. An `atom` is prompt text only: approval records it and
//! installs nothing yet.

use super::catalog::routine_triggers;
use super::recipe;
use super::str_arg;
use crate::hub::Hub;
use crate::market::plugins::{self, Kind, Staged, manifest};
use crate::market::{Installed, enable_new};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Routines one plugin payload may bring.
const MAX_ROUTINES: usize = 20;
/// Bots one bundle may bring.
const MAX_MEMBERS: usize = 8;

pub(super) async fn call(hub: &Arc<Hub>, method: &str, b: Value) -> Result<ControlFlow<Value, Value>> {
    Ok(ControlFlow::Break(match method {
        "plugins" => plugins::list()?,
        "pluginReviewQueue" => crate::plugin_review::queue()?,
        "pluginReview" => crate::plugin_review::review(str_arg(&b, "id")?, str_arg(&b, "version")?)?,
        "pluginDiff" => crate::plugin_review::diff(str_arg(&b, "id")?, str_arg(&b, "from")?, str_arg(&b, "to")?)?,
        "pluginFilePair" => crate::plugin_review::file_pair(
            str_arg(&b, "id")?,
            str_arg(&b, "path")?,
            b["from"].as_str(),
            str_arg(&b, "to")?,
        )?,
        "installPlugin" => install(&b).await?,
        "approvePlugin" => approve(hub, &b).await?,
        "revokePlugin" => json!({"plugin": plugins::revoke(str_arg(&b, "id")?, b["version"].as_str())?}),
        "pluginScaffold" => scaffold(hub, &b)?,
        "pluginValidate" => validate(hub, &b)?,
        _ => return Ok(ControlFlow::Continue(b)),
    }))
}

/// `installPlugin {source}`: a folder (`./my-plugin`, `~/plugins/my-plugin`), an https `.zip` or
/// `.tar.gz`, or an id this computer's registry already has. The answer says what it is and that it
/// waits for approval.
async fn install(b: &Value) -> Result<Value> {
    let held = plugins::stage(str_arg(b, "source")?).await?;
    Ok(json!({"plugin": held.public(), "requiresApproval": true}))
}

/// `approvePlugin {id, version}`: the owner reviewed the quarantined payload, so it may be used.
async fn approve(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let id = str_arg(b, "id")?;
    let version = str_arg(b, "version")?;
    let held = plugins::staged(id, version)?;
    let mut created = Vec::new();
    let mut value = match activate(hub, &held, b, &mut created).await {
        Ok(value) => value,
        Err(e) => {
            drop_skills(hub, &created);
            return Err(e);
        }
    };
    match plugins::approve(id, version) {
        Ok(mut plugin) => {
            // The owner's approval is signed with this computer's identity, so a plugin shows who
            // approved it and that its payload is the one they reviewed (N20's key, reused).
            let digest = plugin["sha256"].as_str().unwrap_or_default();
            let input = crate::signing::plugin_input(id, version, digest);
            let signature = crate::signing::sign(Some(&hub.identity), &input, digest);
            match plugins::sign_owner(id, version, &signature) {
                Ok(signed) => plugin = signed,
                Err(e) => {
                    drop_skills(hub, &created);
                    return Err(e);
                }
            }
            value["plugin"] = plugin;
            Ok(value)
        }
        Err(e) => {
            // The registry couldn't record the approval: what it installed leaves with it.
            drop_skills(hub, &created);
            Err(e)
        }
    }
}

/// All or nothing: skills an approval installed leave when it fails.
fn drop_skills(hub: &Hub, skills: &[String]) {
    for skill in skills {
        if let Err(e) = crate::market::remove_skill(&hub.store, skill) {
            tracing::warn!(skill = %skill, error = format!("{e:#}"), "couldn't remove a skill from a failed plugin approval");
        }
    }
}

/// What approving a plugin installs, by kind.
async fn activate(hub: &Arc<Hub>, held: &Staged, b: &Value, created: &mut Vec<String>) -> Result<Value> {
    match held.manifest.od.kind {
        Kind::Skill => {
            let skills = install_declared_skills(hub, held, created)?;
            Ok(json!({"skills": skills}))
        }
        Kind::Scenario => scenario(hub, held, b, created).await,
        Kind::Bundle => bundle(hub, held, b, created).await,
        Kind::Atom => Ok(json!({"installed": false, "note": "an atom is prompt text only: nothing is installed"})),
    }
}

fn source_of(held: &Staged) -> String {
    format!("plugin/{}@{}", held.manifest.name, held.manifest.version)
}

fn install_declared_skills(hub: &Arc<Hub>, held: &Staged, created: &mut Vec<String>) -> Result<Vec<String>> {
    let mut skills = Vec::new();
    for skill in &held.manifest.compat.agent_skills {
        let dir = manifest::inside(&held.dir, &skill.path)?;
        skills.push(install_skill_dir(hub, &source_of(held), &dir, created)?);
    }
    Ok(skills)
}

/// Copies one skill folder into the skills list and turns it on for every bot.
fn install_skill_dir(hub: &Arc<Hub>, source: &str, dir: &Path, created: &mut Vec<String>) -> Result<String> {
    let before = Installed::Skills.ids(&hub.store)?;
    let installed = crate::market::install_skill_folder(&hub.store, source, dir)?;
    if !before.contains(&installed.id) {
        created.push(installed.id.clone());
    }
    enable_new(hub, Installed::Skills, &before)?;
    Ok(installed.id)
}

/// A `scenario`: one bot with the plugin's instructions, skills, routines and design system.
async fn scenario(hub: &Arc<Hub>, held: &Staged, b: &Value, created: &mut Vec<String>) -> Result<Value> {
    let plugin = &held.manifest;
    let instructions = plugins::read_text(
        &held.dir,
        plugin.od.instructions.as_deref().context("the scenario names no instructions")?,
    )?;
    ensure!(!instructions.trim().is_empty(), "the scenario's instructions are empty");
    let skills = install_declared_skills(hub, held, created)?;
    let routines = routine_file(&held.dir, plugin.od.routines.as_deref())?;
    let body = json!({
        "name": manifest::title(plugin),
        "description": instructions,
        "backend": b["backend"].as_str().unwrap_or_default(),
        "model": b["model"].as_str(),
        "skills": skills,
        "designSystem": design_system(plugin.od.design_system.as_deref())?,
    });
    let bot = recipe::install(hub, recipe::Bot { body, routines }).await?;
    Ok(json!({"bot": bot}))
}

/// A `bundle`: the bots its team file names, plus the group that holds them.
async fn bundle(hub: &Arc<Hub>, held: &Staged, b: &Value, created: &mut Vec<String>) -> Result<Value> {
    let plugin = &held.manifest;
    let text = plugins::read_text(&held.dir, plugin.od.team.as_deref().context("the bundle names no team")?)?;
    let team: TeamFile = serde_json::from_str(&text).context("reading the bundle's team")?;
    ensure!(!team.name.trim().is_empty(), "the bundle's team needs a name");
    ensure!(!team.members.is_empty(), "the bundle's team needs at least one bot");
    ensure!(team.members.len() <= MAX_MEMBERS, "a bundle brings at most {MAX_MEMBERS} bots");
    let source = source_of(held);
    let mut bots = Vec::new();
    for member in team.members {
        let name = member.name.trim().to_owned();
        ensure!(!name.is_empty(), "every bot in a bundle needs a name");
        let instructions = match (member.instructions, member.instructions_path) {
            (Some(text), None) => text,
            (None, Some(path)) => plugins::read_text(&held.dir, &path)?,
            _ => bail!("{name} needs instructions or instructionsPath, not both"),
        };
        ensure!(!instructions.trim().is_empty(), "{name}'s instructions are empty");
        let mut skills = Vec::new();
        for path in &member.skills {
            let dir = manifest::inside(&held.dir, path)?;
            skills.push(install_skill_dir(hub, &source, &dir, created)?);
        }
        let routines = routine_file(&held.dir, member.routines.as_deref())?;
        bots.push(recipe::Bot {
            body: json!({
                "name": name,
                "description": instructions,
                "backend": b["backend"].as_str().unwrap_or_default(),
                "model": b["model"].as_str(),
                "skills": skills,
                "designSystem": design_system(member.design_system.as_deref())?,
            }),
            routines,
        });
    }
    recipe::install_team(hub, team.name.trim(), team.purpose.trim(), bots).await
}

/// A design system a plugin names, which must be one this host ships.
fn design_system(id: Option<&str>) -> Result<Option<String>> {
    let Some(id) = id else { return Ok(None) };
    ensure!(crate::design::is_known(id), "this host has no design system {id}");
    Ok(Some(id.to_owned()))
}

/// A plugin's routines file: `[...]` or `{routines: [...]}`, each with a name, an instruction and
/// either host triggers or a calendar `schedule`.
fn routine_file(dir: &Path, relative: Option<&str>) -> Result<Vec<Value>> {
    let Some(relative) = relative else { return Ok(Vec::new()) };
    let text = plugins::read_text(dir, relative)?;
    let value: Value = serde_json::from_str(&text).with_context(|| format!("reading {relative}"))?;
    let items = match value {
        Value::Array(items) => items,
        Value::Object(mut object) => {
            object.remove("routines").and_then(|list| list.as_array().cloned()).unwrap_or_default()
        }
        other => bail!("{relative} must be a list of routines, not {other}"),
    };
    ensure!(items.len() <= MAX_ROUTINES, "{relative} lists at most {MAX_ROUTINES} routines");
    items.iter().map(|item| routine(item, relative)).collect()
}

fn routine(item: &Value, file: &str) -> Result<Value> {
    let name = item["name"]
        .as_str()
        .filter(|name| !name.trim().is_empty())
        .with_context(|| format!("{file}: every routine needs a name"))?;
    let instruction = item["instruction"]
        .as_str()
        .filter(|instruction| !instruction.trim().is_empty())
        .with_context(|| format!("{file}: the routine {name} needs an instruction"))?;
    let triggers = match item.get("triggers") {
        Some(Value::Array(triggers)) => Value::Array(triggers.clone()),
        _ if item.get("schedule").is_some() => routine_triggers(&item["schedule"])?,
        _ => bail!("{file}: the routine {name} needs a schedule or triggers"),
    };
    Ok(
        json!({"name": name, "instruction": instruction, "enabled": item["enabled"].as_bool().unwrap_or(true), "triggers": triggers}),
    )
}

/// `pluginScaffold {id, title, botId?}`: a minimal plugin in the bot's workspace, or under the
/// plugins folder when no bot is named.
fn scaffold(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let id = str_arg(b, "id")?;
    ensure!(manifest::is_id(id), "a plugin id is lowercase letters, digits, '.' or '-', like od-logo");
    let title = b["title"].as_str().unwrap_or(id);
    let dir = match b["botId"].as_str() {
        Some(bot) => workspace(hub, bot)?.join("plugins").join(id),
        None => plugins::root().join("scaffold").join(id),
    };
    plugins::scaffold(&dir, id, title)
}

/// `pluginValidate {path, botId?}`: the same checks an install does, reported instead of thrown.
/// `path` is relative to the bot's workspace or the plugins folder.
fn validate(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let relative = str_arg(b, "path")?;
    let mut bases = Vec::new();
    if let Some(bot) = b["botId"].as_str() {
        bases.push(workspace(hub, bot)?);
    }
    bases.push(plugins::root());
    plugins::validate(&plugins::resolve(&bases, relative)?)
}

/// A bot's workspace folder on this computer.
fn workspace(hub: &Hub, bot: &str) -> Result<PathBuf> {
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("Unknown bot")?;
    let cwd = PathBuf::from(row.config.cwd);
    ensure!(cwd.is_dir(), "the bot's workspace folder is gone");
    Ok(cwd)
}

/// The team file a bundle brings.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TeamFile {
    name: String,
    #[serde(default)]
    purpose: String,
    members: Vec<Member>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Member {
    name: String,
    #[serde(default)]
    instructions: Option<String>,
    /// A file beside the team file instead of inline instructions.
    #[serde(default)]
    instructions_path: Option<String>,
    /// Skill folders, relative to the plugin folder.
    #[serde(default)]
    skills: Vec<String>,
    #[serde(default)]
    design_system: Option<String>,
    /// A routines file, relative to the plugin folder.
    #[serde(default)]
    routines: Option<String>,
}

#[cfg(test)]
#[path = "plugins_tests.rs"]
mod tests;
