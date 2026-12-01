//! Belief provenance: where each belief came from (the oldest retained version that holds it and the person's
//! message before it), how sure the bot is, what later replaced or contradicted it, and the person's own decisions
//! with their reasons. Confirming, correcting and forgetting here are new versions, so the trail is never rewritten.

use super::{action, arg, field, item, layer};
use crate::chat::memory::beliefs::confirmed;
use crate::chat::memory::dates::ymd;
use crate::chat::memory::files::{self, Writer};
use crate::chat::memory::trail;
use crate::hub::Hub;
use crate::store::BotConfig;
use anyhow::{Context, Result, bail};
use codync_mem::files::belief;
use codync_mem::files::{self as mf, Author, Cause, MAIN, Version};
use serde_json::{Value, json};
use std::fmt::Write as _;

const VERSIONS: usize = 20;
const NOTICES: i64 = 10;
const QUOTE: usize = 160;

pub(super) const ACTIONS: &[&str] = &["beliefConfirm", "beliefCorrect", "beliefForget"];

pub(super) fn section(hub: &Hub, cfg: &BotConfig) -> Result<Value> {
    let decisions = trail::list(&hub.store, &cfg.id);
    let mut items = Vec::new();
    for layer in files::layers(cfg) {
        let notes = hub.store.memory_read(|c| mf::layer(c, layer.as_deref()))?;
        for note in notes.iter().filter(|n| n.name != MAIN) {
            let versions = hub.store.memory_read(|c| mf::versions(c, layer.as_deref(), &note.name, VERSIONS))?;
            // A forgotten note reads its header from the last version that still had content.
            let content = versions.iter().find_map(|v| v.content.clone()).unwrap_or_default();
            let belief = belief::read(&content);
            let shared = layer.is_none();
            let source = versions.last().map_or_else(|| "No version kept.".to_owned(), |v| origin(hub, cfg, v));
            let mut text = format!("Source: {source}\n");
            if note.deleted
                && let Some(deletion) = versions.first().filter(|v| v.content.is_none())
            {
                let _ = writeln!(
                    text,
                    "\nForgotten on {}. Its history is kept for 30 days; bring it back from the memory graph.",
                    ymd(deletion.at)
                );
            }
            let replaced = contradictions(&versions);
            let changes = if replaced.is_empty() {
                String::new()
            } else {
                format!(" · {} contradicted line(s)", replaced.len())
            };
            text.push_str("\nReplaced or contradicted:\n");
            text.push_str(&if replaced.is_empty() { "Nothing yet.".to_owned() } else { replaced.join("\n") });
            let notices = hub.store.memory_notices(&cfg.id, &note.name, shared, NOTICES)?;
            if !notices.is_empty() {
                text.push_str("\n\nWhat the bot told you it learned:\n");
                for notice in notices {
                    let undone = if notice.data["memoryUndo"]["undone"] == true { " (undone)" } else { "" };
                    let _ = writeln!(
                        text,
                        "{} · {}{undone}",
                        ymd(notice.created_at),
                        notice.data["text"].as_str().unwrap_or_default()
                    );
                }
            }
            let own: Vec<String> = decisions
                .iter()
                .filter(|t| t["file"] == note.name.as_str() && t["shared"] == shared)
                .map(|t| {
                    format!(
                        "{} · {} · version {} · {}",
                        ymd(t["at"].as_i64().unwrap_or_default()),
                        t["action"].as_str().unwrap_or_default(),
                        t["version"],
                        t["reason"].as_str().filter(|r| !r.is_empty()).unwrap_or("no reason given")
                    )
                })
                .collect();
            if !own.is_empty() {
                let _ = write!(text, "\n\nYour decisions:\n{}", own.join("\n"));
            }
            let args = json!({"file": note.name, "shared": shared.to_string(), "base": note.hash});
            let reason = || field("reason", "Why (kept in the trail)", "", false, vec![]);
            let actions = if note.deleted {
                vec![]
            } else {
                vec![
                    action("beliefConfirm", "Still true", args.clone(), vec![reason()], ""),
                    action(
                        "beliefCorrect",
                        "Correct",
                        args.clone(),
                        vec![
                            field("content", "Corrected note (including its header)", &content, true, vec![]),
                            reason(),
                        ],
                        "",
                    ),
                    action(
                        "beliefForget",
                        "Forget",
                        args,
                        vec![reason()],
                        "Forget this belief? The trail and its history stay for 30 days.",
                    ),
                ]
            };
            items.push(item(
                &format!("{}:{}", if shared { "shared" } else { "bot" }, note.name),
                &note.name,
                &format!(
                    "{} · {} confidence · {} · {}{}{} · {}",
                    belief.kind.as_str(),
                    belief.confidence.as_str(),
                    belief.confirmed.map_or_else(|| "never confirmed".to_owned(), |d| format!("confirmed {d}")),
                    if shared { "Shared" } else { "This bot" },
                    if note.deleted { " · forgotten" } else { "" },
                    changes,
                    crate::agent::acp::truncate(&source, 120)
                ),
                &text,
                vec![],
                actions,
            ));
        }
    }
    Ok(super::section(
        "provenance",
        "Belief sources",
        "Each belief shows the version and message it came from, its confidence, and what replaced or contradicted it. Confirming, correcting or forgetting adds to the trail; nothing is rewritten.",
        items,
        vec![],
    ))
}

/// Where a version came from, in one line: who wrote it, when, and the person's message before it.
fn origin(hub: &Hub, cfg: &BotConfig, version: &Version) -> String {
    let who = match version.author {
        Author::User => "you, in Codync",
        Author::Bot => "the bot",
        Author::Dream => "dreaming",
        Author::Computer => "a change on the computer",
        Author::Imported => "an import",
    };
    let mut line = format!("version {} on {} by {who}", version.id, ymd(version.at));
    if version.author == Author::Bot {
        let chat = version.author_bot.as_deref().unwrap_or(cfg.id.as_str());
        match hub.store.user_message_before(chat, version.at) {
            Ok(Some(message)) => {
                let _ = write!(
                    line,
                    ", after your message of {} ({}): \"{}\"",
                    ymd(message.created_at),
                    message.id,
                    crate::agent::acp::truncate(message.data["text"].as_str().unwrap_or_default(), QUOTE)
                );
            }
            Ok(None) => line.push_str(", with no message of yours before it"),
            Err(error) => tracing::warn!(bot = %cfg.id, error = format!("{error:#}"), "belief source lookup failed"),
        }
    }
    line
}

/// Lines each later version took out of the one before (newest first): what replaced or contradicted the belief.
pub(super) fn contradictions(versions: &[Version]) -> Vec<String> {
    let mut out = Vec::new();
    for pair in versions.windows(2) {
        let (newer, older) = (&pair[0], &pair[1]);
        let (Some(new), Some(old)) = (newer.content.as_deref(), older.content.as_deref()) else { continue };
        let kept: Vec<&str> = mf::facts(new);
        for gone in mf::facts(old).into_iter().filter(|line| !kept.contains(line)) {
            out.push(format!(
                "{} · version {} ({:?}, {:?}) replaced \"{}\"",
                ymd(newer.at),
                newer.id,
                newer.author,
                newer.cause,
                crate::agent::acp::truncate(gone, QUOTE)
            ));
        }
    }
    out
}

pub(super) fn act(hub: &Hub, cfg: &BotConfig, name: &str, args: &Value, confirmed_change: bool) -> Result<()> {
    let layer = layer(cfg, args)?;
    let file = arg(args, "file")?;
    if file == MAIN {
        bail!("MEMORY.md isn't a belief; edit it in the memory graph.");
    }
    let base = arg(args, "base")?;
    let before = files::read(layer, file)?.context("This belief is gone; reload.")?;
    if mf::hash(&before) != base {
        bail!("The belief changed; reload before changing it.");
    }
    let reason = args["reason"].as_str().unwrap_or_default().trim();
    let (content, cause, label) = match name {
        "beliefConfirm" => (Some(confirmed(&before)), Cause::Edit, "confirmed"),
        "beliefCorrect" => {
            let content = arg(args, "content")?;
            mf::check_change(layer, file, Some(&before), content, true)?;
            (Some(content.to_owned()), Cause::Edit, "corrected")
        }
        "beliefForget" => {
            if !confirmed_change {
                bail!("Confirm forgetting this belief first.");
            }
            (None, Cause::Delete, "forgot")
        }
        _ => bail!("Unknown belief action; reload the memory tools."),
    };
    let version = files::write(
        hub,
        layer,
        file,
        content.as_deref(),
        Some(base),
        Writer { author: Author::User, bot: None, cause, message: None },
    )?;
    trail::record(
        &hub.store,
        &cfg.id,
        trail::Decision { file, shared: layer.is_none(), action: label, reason, version: version.id, at: version.at },
    )?;
    // The version write already moved memory; this moves it again so no client can fetch between version and trail.
    crate::chat::memory::screen_changed(hub, &cfg.id);
    Ok(())
}
