//! Files the user marked as a design reference for one bot: the look its visual work follows.
//!
//! The ids are upload ids, kept per bot in this host's kv store, so a reference outlives the
//! message it came with. `chat::context::render` lists their names for the agent (up to
//! [`LISTED`]); the files themselves stay in the bot's upload folder, where an attachment
//! message already points.

use crate::hub::Hub;
use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

pub const METHODS: &[&str] = &["designReferences", "markDesignReference"];

/// Names the agent is told; the rest are only counted, so the brief stays short.
pub const LISTED: usize = 12;

/// References kept per bot.
const MAX: usize = 24;

/// One file the user marked, with the name it was sent under.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Reference {
    pub id: String,
    pub name: String,
}

fn key(bot: &str) -> String {
    format!("design.references.{bot}")
}

/// The bot's references, oldest first. An unreadable value is an error, never "none marked", so a
/// later mark can't write over references nobody could read.
pub fn all(store: &Store, bot: &str) -> Result<Vec<Reference>> {
    match store.kv_read(&key(bot))? {
        Some(text) if !text.trim().is_empty() => Ok(serde_json::from_str(&text)?),
        _ => Ok(Vec::new()),
    }
}

fn save(store: &Store, bot: &str, refs: &[Reference]) -> Result<()> {
    store.kv_set(&key(bot), &serde_json::to_string(refs)?)
}

/// The line added to a bot's instructions, `None` when the user marked none. Best effort: a bot's
/// turn still runs when its references can't be read, and nothing is written.
pub fn line(store: &Store, bot: &str) -> Option<String> {
    let refs = match all(store, bot) {
        Ok(refs) => refs,
        Err(error) => {
            tracing::warn!(bot, error = format!("{error:#}"), "a bot's design references could not be read");
            return None;
        }
    };
    if refs.is_empty() {
        return None;
    }
    let names: Vec<&str> = refs.iter().take(LISTED).map(|r| r.name.as_str()).collect();
    let more = refs.len().saturating_sub(names.len());
    let rest = if more > 0 { format!(" (and {more} more)") } else { String::new() };
    Some(format!(
        "Design references: the user marked {} as the look to follow{rest}. Match their palette, type and spacing \
         in anything visual you make; the files themselves are in the chat's attachments and uploads folder.",
        names.join(", ")
    ))
}

/// `designReferences {botId}` and `markDesignReference {botId, uploadId, on}` (`on` absent toggles).
pub fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "designReferences" => list(hub, b),
        "markDesignReference" => mark(hub, b),
        other => bail!("unknown design reference method {other}"),
    }
}

fn bot_of(hub: &Hub, b: &Value) -> Result<crate::store::BotConfig> {
    let id = b["botId"].as_str().filter(|id| !id.is_empty()).context("botId is required")?;
    let row = hub.store.bot(id)?.filter(|row| !row.deleted).context("unknown bot")?;
    Ok(row.config)
}

fn list(hub: &Hub, b: &Value) -> Result<Value> {
    let cfg = bot_of(hub, b)?;
    Ok(json!({"references": all(&hub.store, &cfg.id)?}))
}

fn mark(hub: &Hub, b: &Value) -> Result<Value> {
    let cfg = bot_of(hub, b)?;
    let upload = b["uploadId"].as_str().filter(|id| !id.is_empty()).context("uploadId is required")?;
    let mut refs = all(&hub.store, &cfg.id)?;
    let had = refs.iter().any(|r| r.id == upload);
    let on = b["on"].as_bool().unwrap_or(!had);
    if on && !had {
        let root = crate::chat::uploads::root(&cfg);
        let (_, meta) = crate::chat::uploads::resolve(&root, upload).context("unknown upload")?;
        let name = meta["name"].as_str().unwrap_or(upload).to_owned();
        ensure!(refs.len() < MAX, "a bot can have at most {MAX} design references");
        refs.push(Reference { id: upload.to_owned(), name });
    } else if !on {
        refs.retain(|r| r.id != upload);
    }
    save(&hub.store, &cfg.id, &refs)?;
    Ok(json!({"on": on, "references": refs}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_lists_names_and_counts_the_rest() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        assert!(line(&store, "bot").is_none());
        let refs: Vec<Reference> =
            (0..LISTED + 3).map(|i| Reference { id: format!("u{i}"), name: format!("file-{i}.png") }).collect();
        save(&store, "bot", &refs).expect("save");
        let text = line(&store, "bot").expect("a line");
        assert!(text.contains("file-0.png"), "{text}");
        assert!(text.contains("file-11.png"), "{text}");
        assert!(!text.contains("file-12.png"), "only the first twelve are named: {text}");
        assert!(text.contains("(and 3 more)"), "{text}");
    }

    #[test]
    fn unreadable_references_are_an_error_not_none_marked() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        store.kv_set(&key("bot"), "[not a reference").expect("write");
        assert!(all(&store, "bot").is_err(), "a corrupt value must not read as none marked");
        assert!(line(&store, "bot").is_none(), "the agent's brief still renders");
    }
}
