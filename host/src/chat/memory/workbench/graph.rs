use super::{action, arg, choice, field, item};
use crate::chat::memory::files::{self, Writer};
use crate::hub::Hub;
use crate::store::BotConfig;
use anyhow::{Context, Result, bail};
use codync_mem::files::{self as mf, Author, Cause, MAIN};
use serde_json::{Value, json};
use std::path::{Component, Path};

pub(super) fn section(hub: &Hub, cfg: &BotConfig) -> Result<Value> {
    let mut nodes = Vec::new();
    for layer in files::layers(cfg) {
        let notes = hub.store.memory_read(|c| mf::layer(c, layer.as_deref()))?;
        for note in &notes {
            let versions = hub.store.memory_read(|c| mf::versions(c, layer.as_deref(), &note.name, 20))?;
            let content = versions.first().and_then(|v| v.content.as_deref()).unwrap_or_default();
            let args = json!({"file": note.name, "shared": layer.is_none().to_string(), "base": note.hash});
            let mut actions = Vec::new();
            if !note.deleted {
                actions.push(action(
                    "save",
                    "Edit note",
                    args.clone(),
                    vec![field("content", "Whole note (including description header)", content, true, vec![])],
                    "",
                ));
                actions.push(action(
                    "forget",
                    "Forget",
                    args.clone(),
                    vec![],
                    "Forget this note? Its history is kept for 30 days.",
                ));
                let targets: Vec<Value> = notes
                    .iter()
                    .filter(|n| !n.deleted && n.name != note.name && n.name != MAIN)
                    .map(|n| choice(&format!("{}|{}", n.name, n.hash), &n.name))
                    .collect();
                if note.name != MAIN && !targets.is_empty() {
                    actions.push(action(
                        "merge",
                        "Merge into…",
                        args.clone(),
                        vec![field(
                            "target",
                            "Destination note",
                            targets[0]["id"].as_str().unwrap_or_default(),
                            false,
                            targets,
                        )],
                        "Combine this note into the destination and forget the source? Both histories are kept.",
                    ));
                }
            }
            let mut history = Vec::new();
            for version in versions.iter().take(20) {
                history.push(format!("{} · {} · {:?} · {:?}", version.id, version.at, version.author, version.cause));
                if version.content.is_some() && version.id != note.version {
                    let mut restore = args.clone();
                    restore["version"] = version.id.to_string().into();
                    actions.push(action(
                        "restore",
                        &format!("Bring back version {}", version.id),
                        restore,
                        vec![],
                        "Replace the current note with this version? The current version stays in history.",
                    ));
                }
            }
            let links = linked_names(&note.name, content)
                .into_iter()
                .filter(|name| notes.iter().any(|n| !n.deleted && &n.name == name))
                .map(|name| json!({"id": node_id(layer.is_none(), &name), "label": name}))
                .collect();
            nodes.push(item(
                &node_id(layer.is_none(), &note.name),
                &note.name,
                &format!(
                    "{} · {} tokens{}",
                    if layer.is_none() { "Shared" } else { "This bot" },
                    note.tokens,
                    if note.deleted { " · Forgotten" } else { "" }
                ),
                &format!("{content}\n\nHistory (version · Unix ms · author · action):\n{}", history.join("\n")),
                links,
                actions,
            ));
        }
    }
    let new = action(
        "save",
        "New note",
        json!({"base": "", "shared": "false"}),
        vec![
            field("file", "File name", "note.md", false, vec![]),
            field("content", "Whole note", "---\ndescription: A lasting memory\n---\n", true, vec![]),
            field("shared", "Layer", "false", false, vec![choice("false", "This bot"), choice("true", "Shared")]),
        ],
        "",
    );
    Ok(super::section(
        "graph",
        "Memory graph",
        "Notes and MEMORY.md are nodes. Follow a link to its note. Edit, merge or forget with version history; forgotten notes remain restorable for 30 days.",
        nodes,
        vec![new],
    ))
}

fn node_id(shared: bool, name: &str) -> String {
    format!("{}:{name}", if shared { "shared" } else { "bot" })
}

/// Local Markdown destinations, relative to the referring note. External URLs, escaping paths,
/// and invalid memory names cannot become edges or read targets.
pub(super) fn linked_names(from: &str, content: &str) -> Vec<String> {
    let mut names = Vec::new();
    for rest in content.split("](").skip(1) {
        let Some((destination, _)) = rest.split_once(')') else { continue };
        let destination = destination.split('#').next().unwrap_or_default().trim();
        if destination.contains([':', '\\']) || destination.starts_with('/') {
            continue;
        }
        let path = Path::new(from).parent().unwrap_or(Path::new("")).join(destination);
        let mut parts = Vec::new();
        let mut valid = true;
        for part in path.components() {
            match part {
                Component::Normal(p) => parts.push(p.to_string_lossy().into_owned()),
                Component::CurDir => {}
                Component::ParentDir if !parts.is_empty() => {
                    parts.pop();
                }
                _ => {
                    valid = false;
                    break;
                }
            }
        }
        let name = parts.join("/");
        if valid && mf::valid_name(&name) && !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

pub(super) fn act(hub: &Hub, cfg: &BotConfig, action: &str, args: &Value, confirmed: bool) -> Result<()> {
    let layer = if arg(args, "shared")? == "true" {
        if !crate::chat::memory::shared(cfg) {
            bail!("Enable shared memory before editing it.");
        }
        None
    } else {
        Some(cfg.id.as_str())
    };
    let name = arg(args, "file")?;
    let base = arg(args, "base")?;
    let before = files::read(layer, name)?;
    if before.as_deref().map(mf::hash).unwrap_or_default() != base {
        bail!("The note changed; reload before saving.");
    }
    if action != "save" && !confirmed {
        bail!("Confirm this memory change first.");
    }
    let (content, cause) = match action {
        "save" => (Some(arg(args, "content")?.to_owned()), Cause::Edit),
        "forget" => {
            before.as_ref().context("This note is already forgotten.")?;
            (None, Cause::Delete)
        }
        "restore" => {
            let id = arg(args, "version")?.parse()?;
            let version =
                hub.store.memory_read(|c| mf::version(c, id))?.context("This version is no longer retained.")?;
            if version.bot.as_deref() != layer || version.name != name {
                bail!("This version belongs to another note.");
            }
            (Some(version.content.context("Choose a version before the deletion.")?), Cause::Restore)
        }
        "merge" => {
            let (target, hash) = arg(args, "target")?.split_once('|').context("Choose a destination note.")?;
            return files::editor::merge(hub, layer, name, base, target, hash);
        }
        _ => bail!("Unknown note action."),
    };
    if let Some(content) = &content {
        mf::check_change(layer, name, before.as_deref(), content, true)?;
    }
    files::write(
        hub,
        layer,
        name,
        content.as_deref(),
        (!base.is_empty()).then_some(base),
        Writer { author: Author::User, bot: None, cause, message: None },
    )?;
    Ok(())
}
