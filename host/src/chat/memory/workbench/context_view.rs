//! What the bot's next session opens with: each block of its instructions, its weight, what was withheld, marked or
//! cut and why, and which sessions still run on older instructions. The person leaves an optional block out or
//! pins a note in full (`instruction_blocks`).

use super::{action, arg, choice, field, item};
use crate::chat::instruction_blocks::{self as blocks, PIN_MAX, Pin, Source};
use crate::chat::memory::files;
use crate::hub::Hub;
use crate::store::BotConfig;
use anyhow::{Context, Result, bail};
use codync_mem::files::{self as mf, MAIN};
use codync_mem::tokens;
use serde_json::{Value, json};
use std::fmt::Write as _;

pub(super) const ACTIONS: &[&str] = &["contextSource", "contextPin"];
const BAR: usize = 20;

/// `██████░░░░` for a share of the whole.
pub(super) fn bar(part: usize, whole: usize) -> String {
    let filled = if whole == 0 { 0 } else { (part * BAR).div_ceil(whole).min(BAR) };
    format!("{}{}", "█".repeat(filled), "░".repeat(BAR - filled))
}

fn percent(part: usize, whole: usize) -> usize {
    if whole == 0 { 0 } else { part * 100 / whole }
}

pub(super) fn section(hub: &Hub, cfg: &BotConfig) -> Result<Value> {
    let all = blocks::blocks(&hub.store, cfg);
    let sent: usize = all.iter().filter(|b| !b.omitted).map(blocks::Block::tokens).sum();
    let live = all
        .iter()
        .filter(|b| !b.omitted && !b.text.is_empty())
        .map(|b| b.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    let mut summary = format!(
        "About {sent} tokens of instructions open each new session, before the conversation and the engine's own prompt.\n\n"
    );
    for block in &all {
        let _ = writeln!(
            summary,
            "{} {:>3}% {:>6} tok  {}{}",
            bar(if block.omitted { 0 } else { block.tokens() }, sent),
            percent(if block.omitted { 0 } else { block.tokens() }, sent),
            block.tokens(),
            title(block),
            if block.omitted {
                " (left out)"
            } else if block.trimmed.is_empty() {
                ""
            } else {
                " (trimmed)"
            }
        );
    }
    summary.push_str("\nSessions:\n");
    let sessions = crate::chat::context::snapshots(&hub.store, &cfg.id);
    if sessions.is_empty() {
        summary.push_str("None yet: the next session opens with the blocks above.\n");
    }
    for snapshot in sessions {
        let state = if snapshot.system.is_empty() {
            "renders its instructions again on its next turn"
        } else if snapshot.system == live {
            "matches the blocks above"
        } else {
            "opened with earlier instructions; changes reach it at its next new session or compaction"
        };
        let _ = writeln!(
            summary,
            "- {} (compaction {}): {} tokens, {state}",
            snapshot.session,
            snapshot.epoch,
            tokens::estimate(&snapshot.system)
        );
    }
    let omitted = all.iter().filter(|b| b.omitted).count();
    let trimmed = all.iter().filter(|b| !b.trimmed.is_empty()).count();
    let mut detail = format!("{sent} tokens · {} blocks", all.len());
    if trimmed > 0 {
        let _ = write!(detail, " · {trimmed} trimmed");
    }
    if omitted > 0 {
        let _ = write!(detail, " · {omitted} left out");
    }
    let mut items = vec![item("summary", "Next session", &detail, &summary, vec![], vec![])];
    let chosen = blocks::choices(&hub.store, &cfg.id);
    for block in &all {
        let mut text = String::new();
        if !block.trimmed.is_empty() {
            let _ = write!(text, "Trimmed:\n- {}\n\n", block.trimmed.join("\n- "));
        }
        text.push_str(if block.text.is_empty() { "(nothing sent)" } else { block.text.as_str() });
        let mut actions = Vec::new();
        if block.source.optional() {
            let (label, omit) = if block.omitted { ("Send again", "false") } else { ("Leave out", "true") };
            actions.push(action(
                "contextSource",
                label,
                json!({"source": block.source.id(), "omit": omit}),
                vec![],
                "",
            ));
        }
        if let Some(pin) = &block.pin {
            actions.push(action(
                "contextPin",
                "Unpin",
                json!({"file": pin.name, "shared": pin.shared.to_string(), "pin": "false"}),
                vec![],
                "",
            ));
        }
        let weight = if block.omitted {
            format!("{} tokens · left out", block.tokens())
        } else {
            format!("{} tokens · {}% of what is sent", block.tokens(), percent(block.tokens(), sent))
        };
        items.push(item(&block_id(block), &title(block), &weight, &text, vec![], actions));
    }
    let mut notes = Vec::new();
    for layer in files::layers(cfg) {
        for note in hub.store.memory_read(|c| mf::layer(c, layer.as_deref()))? {
            let pinned = chosen.pin.iter().any(|p| p.name == note.name && p.shared == layer.is_none());
            if !note.deleted && note.name != MAIN && !pinned {
                let shared = layer.is_none();
                notes.push(choice(
                    &format!("{shared}|{}", note.name),
                    &format!("{}{}", note.name, if shared { " (shared)" } else { "" }),
                ));
            }
        }
    }
    let mut section_actions = Vec::new();
    if chosen.pin.len() < PIN_MAX
        && let Some(first) = notes.first().map(|c| c["id"].as_str().unwrap_or_default().to_owned())
    {
        section_actions.push(action(
            "contextPin",
            "Pin a note",
            json!({"pin": "true"}),
            vec![field("note", "Note to keep in full", &first, false, notes)],
            "",
        ));
    }
    Ok(super::section(
        "context",
        "Context",
        "The instructions a new session opens with, block by block, with each block's estimated weight and what was withheld or cut and why. Codync doesn't cap the whole set: memory marks what passes its own caps and only pinned notes are cut, at their shared budget. The conversation, tool output and the engine's own prompt are added by the agent and aren't counted here. Leave an optional block out or pin a note in full; running sessions pick it up at their next new session or compaction.",
        items,
        section_actions,
    ))
}

fn title(block: &blocks::Block) -> String {
    match &block.pin {
        Some(pin) => format!("{}: {}{}", block.source.title(), pin.name, if pin.shared { " (shared)" } else { "" }),
        None => block.source.title().to_owned(),
    }
}

fn block_id(block: &blocks::Block) -> String {
    match &block.pin {
        Some(pin) => format!("block:pinned:{}:{}", pin.shared, pin.name),
        None => format!("block:{}", block.source.id()),
    }
}

pub(super) fn act(hub: &Hub, cfg: &BotConfig, name: &str, args: &Value) -> Result<()> {
    let mut chosen = blocks::choices(&hub.store, &cfg.id);
    match name {
        "contextSource" => {
            let source = Source::parse(arg(args, "source")?).context("Unknown block; reload.")?;
            if !source.optional() {
                bail!("{} is always sent; it can't be left out.", source.title());
            }
            chosen.omit.retain(|s| *s != source);
            if arg(args, "omit")? == "true" {
                chosen.omit.push(source);
            }
        }
        "contextPin" => {
            let (shared, file) = match args["note"].as_str() {
                Some(note) => note.split_once('|').map(|(s, f)| (s == "true", f)).context("Choose a note.")?,
                None => (arg(args, "shared")? == "true", arg(args, "file")?),
            };
            chosen.pin.retain(|p| !(p.name == file && p.shared == shared));
            if arg(args, "pin")? == "true" {
                if file == MAIN || !mf::valid_name(file) {
                    bail!("Choose a note; MEMORY.md is always sent in full.");
                }
                if shared && !crate::chat::memory::shared(cfg) {
                    bail!("This bot doesn't use the shared memory.");
                }
                let layer = if shared { None } else { Some(cfg.id.as_str()) };
                files::read(layer, file)?.context("That note no longer exists; reload.")?;
                chosen.pin.push(Pin { shared, name: file.to_owned() });
            }
        }
        _ => bail!("Unknown context action."),
    }
    blocks::save_choices(&hub.store, &cfg.id, &chosen)?;
    // The choice changes the next snapshot, not memory itself: move the screen's revision so every client reloads.
    crate::chat::memory::screen_changed(hub, &cfg.id);
    Ok(())
}
