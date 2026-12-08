//! What a user message asks the agent: the note on the message it replies to, its text with a
//! `/skill …`, `/n8n …` or `/comfy …` command expanded, then the paths of the files attached to it.

use crate::chat::{replies, uploads};
use crate::hub::Hub;
use crate::store::{BotConfig, Store};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// `skills`: the asked bot's skills on. `root`: the chat's uploads (`uploads::root`; a group's
/// own in a group). `attachments`: the message's `{id, name}` upload metadata, as saved in the chat.
/// `backend`: the asked bot's agent, which decides the image and video tools.
pub fn of_message(
    store: &Store,
    skills: &[String],
    backend: &str,
    root: &Path,
    text: &str,
    attachments: &[Value],
) -> String {
    let asked =
        crate::market::expand_command(store, skills, text).or_else(|| super::tool_commands::expand(text, backend));
    let asked = asked.as_deref().unwrap_or(text);
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    for meta in attachments {
        let name = meta["name"].as_str().unwrap_or("file").to_owned();
        match uploads::path_of(root, meta) {
            Some(path) if path.is_file() => paths.push(path),
            _ => missing.push(name),
        }
    }
    // A file that is gone cannot be read: the agent says so, and the person attaches it again
    // (openbot 0.85.0, #21203).
    let asked = if missing.is_empty() {
        asked.to_owned()
    } else {
        format!("{asked}{}", uploads::missing_suffix(&missing))
    };
    if paths.is_empty() { asked } else { format!("{asked}{}", uploads::prompt_suffix(&paths)) }
}

/// What a user message in `bot`'s own chat (its saved `data`) asks the agent.
pub fn of_entry(hub: &Hub, bot: &BotConfig, data: &Value) -> String {
    let text = data["text"].as_str().unwrap_or_default();
    let attachments = data["attachments"].as_array().map_or(&[][..], Vec::as_slice);
    let asked = of_message(&hub.store, &bot.skills, &bot.backend, &uploads::root(bot), text, attachments);
    let asked = match data["forwardedFrom"]["author"].as_str() {
        Some(author) => format!("{}{asked}", crate::chat::forward::note(author)),
        None => asked,
    };
    match replies::note(hub, &bot.id, &data["replyTo"]) {
        Some(note) => format!("{note}\n{asked}"),
        None => asked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_file_that_is_gone_asks_the_person_to_attach_it_again() {
        // openbot 0.85.0 (#21203): an attachment that is no longer on the disk cannot be read, so
        // the agent is told it is gone and asks for it again, instead of reading a path that leads
        // nowhere.
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let root = std::env::temp_dir().join(format!("codync-prompt-{}", uuid::Uuid::new_v4()));
        let id = uuid::Uuid::new_v4().to_string();
        let saved = uploads::append(&root, &id, "notes.txt", 0, b"hello", true).unwrap().unwrap();
        std::fs::remove_dir_all(root.join(&id)).unwrap();
        let asked = of_message(&store, &[], "opencode", &root, "read this", &[saved]);
        assert!(asked.contains("no longer available"), "{asked}");
        assert!(asked.contains("notes.txt"), "{asked}");
        assert!(!asked.contains("Attached files — read them"), "a gone file is not a path to read");
    }

    #[test]
    fn a_file_that_is_there_is_read_from_its_path() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let root = std::env::temp_dir().join(format!("codync-prompt-{}", uuid::Uuid::new_v4()));
        let id = uuid::Uuid::new_v4().to_string();
        let saved = uploads::append(&root, &id, "notes.txt", 0, b"hello", true).unwrap().unwrap();
        let asked = of_message(&store, &[], "opencode", &root, "read this", &[saved]);
        assert!(asked.contains("Attached files — read them"), "{asked}");
        assert!(!asked.contains("no longer available"), "{asked}");
        std::fs::remove_dir_all(&root).unwrap();
    }
}
