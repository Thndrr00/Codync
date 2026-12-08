//! The agent-facing tool that gives a bot folders outside its own (openbot `t3-agent-folder-creation`):
//! when the person asks in a chat, the agent asks for an existing bot — itself or one it created — to
//! be given folders on this computer. Every folder is checked the way the person's Folders setting
//! checks one, each refusal carries that setting's own words, and one card in the person's chat
//! approves the whole list. The card is required even when the asking bot has Full access: only the
//! person grants access to their files.
//!
//! What is granted is stored per bot in a kv row and reaches the agent as ACP
//! `additionalDirectories` beside the memory folders (`bot::session`), so the folders persist across
//! sessions without changing the bot's workspace.

use crate::agent::bot::Cmd;
use crate::chat::manage::{APPROVAL_TIMEOUT, MAX_CARD_DETAIL, checked_folder};
use crate::hub::Hub;
use crate::store::{BotConfig, EntryKind, Lane};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::sync::Arc;
use tokio::sync::oneshot;

/// The tool's name inside the `manage` server.
pub const TOOL: &str = "grant_folders";

/// The most folders one request (and one card) may name.
pub const MAX_FOLDERS: usize = 5;

/// The most folders one bot keeps granted at once, across several grants. Oldest fall out first, so a
/// long-lived bot's session request stays small.
pub const MAX_GRANTED: usize = 20;

/// The kv row holding one bot's granted folders, as a JSON array.
pub(crate) fn key(bot: &str) -> String {
    format!("granted-folders:{bot}")
}

/// The tool's MCP definition.
pub fn tool() -> Value {
    json!({
        "name": TOOL,
        "description": "Give an agent folders on this computer outside its own, such as a project or a \
            notes vault, when the person asked for them in this chat. The person approves the folders \
            on one card, and only they can: Full access of the asking agent does not skip it.",
        "inputSchema": {
            "type": "object",
            "properties": {
                "agentId": {
                    "type": "string",
                    "description": "The agent's id from list_team: your own, or one you created.",
                },
                "folders": {
                    "type": "array", "minItems": 1, "maxItems": MAX_FOLDERS,
                    "items": {"type": "string"},
                    "description": format!(
                        "Absolute paths of folders on this computer, at most {MAX_FOLDERS}: missing folders, \
                         Codync's own data and other agents' files are refused. One card names them all."
                    ),
                },
            },
            "required": ["agentId", "folders"],
        },
        "annotations": {"readOnlyHint": false, "idempotentHint": true},
    })
}

/// What one request names: the agent and its folders, trimmed, in the order given and without
/// repeats. An empty list or one past [`MAX_FOLDERS`] is refused so the card stays readable; a blank
/// entry is skipped rather than failing the whole request.
pub fn requested(args: &Value) -> Option<(String, Vec<String>)> {
    let agent = args["agentId"].as_str().map(str::trim).filter(|id| !id.is_empty())?.to_owned();
    let list = args["folders"].as_array()?;
    let mut folders: Vec<String> = Vec::new();
    for folder in list {
        let folder = folder.as_str().map(str::trim)?;
        if folder.is_empty() {
            continue;
        }
        if !folders.iter().any(|seen| seen == folder) {
            folders.push(folder.to_owned());
        }
    }
    (!folders.is_empty() && folders.len() <= MAX_FOLDERS).then_some((agent, folders))
}

/// `known` plus `granted`, without repeats, in the order they were first given, capped at
/// [`MAX_GRANTED`]. Answers `None` when the addition would go past the cap: dropping an older grant
/// would revoke access the person approved earlier, on the strength of a card that named only the
/// new folders. The request itself is capped too (see [`requested`]). Pure.
pub fn merged(known: Vec<String>, granted: Vec<String>) -> Option<Vec<String>> {
    let mut all = known;
    for folder in granted {
        if !all.iter().any(|seen| seen == &folder) {
            all.push(folder);
        }
    }
    (all.len() <= MAX_GRANTED).then_some(all)
}

/// A bot's granted folders, oldest first; a missing or unreadable row is none.
pub fn load(hub: &Hub, bot: &str) -> Vec<String> {
    hub.store.kv_get(&key(bot)).and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok()).unwrap_or_default()
}

/// Every folder the agent may work in besides its own: the memory folders and what the person
/// granted, without repeats and without blank entries. Pure part of `bot::session`'s `session_params`.
pub fn outside(memory: Vec<String>, granted: Vec<String>) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for path in memory.into_iter().chain(granted) {
        if !path.is_empty() && !all.iter().any(|seen| seen == &path) {
            all.push(path);
        }
    }
    all
}

/// The `additionalDirectories` one session request carries: the memory folders (when the bot uses
/// memory) and the folders the person granted it. `None` when there are none, so the key is left out.
pub fn additional(cfg: &BotConfig, hub: &Hub) -> Option<Vec<String>> {
    let memory: Vec<String> = if crate::chat::memory::switch::enabled(cfg) {
        crate::chat::memory::files::folders(cfg).iter().map(|dir| dir.to_string_lossy().into_owned()).collect()
    } else {
        Vec::new()
    };
    let all = outside(memory, load(hub, &cfg.id));
    (!all.is_empty()).then_some(all)
}

/// Why `folder` can't be granted, in the Folders setting's own words; `None` when it can. Reuses
/// `manage::checked_folder`, so a granted folder and a bot's own folder obey one rule.
fn refusal(hub: &Hub, folder: &str, agent: &str) -> Option<String> {
    const PREFIX: &str = "that folder can't be used: ";
    checked_folder(hub, folder, Some(agent)).err().map(|error| {
        let message = format!("{error:#}");
        message.strip_prefix(PREFIX).unwrap_or(&message).to_owned()
    })
}

/// Runs the tool: per-folder refusals, then one person-only card naming every folder to grant, then
/// the grant itself.
pub async fn perform(hub: &Arc<Hub>, source: &BotConfig, args: &Value) -> Result<Value> {
    let (agent, folders) =
        requested(args).with_context(|| format!("Name an agent and 1 to {MAX_FOLDERS} folders"))?;
    let target = hub
        .store
        .bot(&agent)?
        .filter(|row| !row.deleted && !row.config.is_group())
        .map(|row| row.config)
        .context("unknown agent")?;
    // A manager gives folders to itself and the agents it created; the person's own agents stay theirs.
    if agent != source.id && target.created_by.as_deref() != Some(source.id.as_str()) {
        bail!(
            "you can only give folders to yourself and the agents you created; \
             ask the person to give {} folders",
            target.name
        );
    }
    let mut refused: Vec<Value> = Vec::new();
    let mut granted: Vec<String> = Vec::new();
    for folder in folders {
        match refusal(hub, &folder, &agent) {
            Some(reason) => refused.push(json!({"folder": folder, "error": reason})),
            None => granted.push(folder),
        }
    }
    if granted.is_empty() {
        return Ok(json!({"granted": [], "refused": refused}));
    }
    // Checked before the card, so a grant that cannot fit is never offered for approval.
    let held = load(hub, &agent);
    if merged(held.clone(), granted.clone()).is_none() {
        bail!(
            "this agent would have more than {MAX_GRANTED} folders; it keeps the {} it has, \
             so nothing was granted",
            held.len()
        );
    }
    let title = if granted.len() == 1 { "Give a folder?".to_owned() } else { "Give folders?".to_owned() };
    let mut detail = format!("{}:\n{}", target.name, granted.join("\n"));
    detail.push_str("\n\nOnly you can approve this: the agent's access never does.");
    if !refused.is_empty() {
        let lines: Vec<String> = refused
            .iter()
            .filter_map(|r| Some(format!("{}: {}", r["folder"].as_str()?, r["error"].as_str()?)))
            .collect();
        detail.push_str(&format!("\n\nNot granted:\n{}", lines.join("\n")));
    }
    if detail.encode_utf16().count() > MAX_CARD_DETAIL {
        bail!("this grant is too long for its approval card to show in full (at most {MAX_CARD_DETAIL} characters)");
    }
    // Unlike `manage::approve`, always ask: a grant of the person's files is never automatic.
    let (reply, answer) = oneshot::channel();
    hub.send_cmd(&source.id, Cmd::Approve { title, detail, reply })?;
    let allowed = matches!(tokio::time::timeout(APPROVAL_TIMEOUT, answer).await, Ok(Ok(true)));
    if !allowed {
        bail!("the person didn't allow this: no folder was granted");
    }
    // Re-merged against what is stored now: the card may have waited, and another grant in the
    // meantime must not be overwritten by the list this one was built from.
    let current = load(hub, &agent);
    let Some(granted_now) = merged(current.clone(), granted) else {
        bail!(
            "this agent would have more than {MAX_GRANTED} folders; it keeps the {} it has, \
             so nothing was granted",
            current.len()
        );
    };
    hub.store.kv_set(&key(&agent), &Value::from(granted_now.clone()).to_string())?;
    // The new folders reach the agent's next session. A bot that isn't running needs no restart at
    // all: its next session reads the row and opens with them.
    if let Err(error) = hub.send_cmd(&agent, Cmd::RestartAgent) {
        tracing::debug!(
            bot = %agent,
            error = format!("{error:#}"),
            "the agent isn't running; its next session opens with the new folders"
        );
    }
    let added: Vec<String> = granted_now.iter().filter(|folder| !current.contains(folder)).cloned().collect();
    if !added.is_empty() {
        notice(hub, &source.id, &format!("Gave {}: {}", target.name, added.join(", ")));
    }
    Ok(json!({"granted": granted_now, "added": added, "refused": refused}))
}

/// A line in the asking bot's chat, where it works now.
fn notice(hub: &Hub, bot: &str, text: &str) {
    let lane = hub.runtime(bot).lane.unwrap_or_else(|| Lane::main(bot));
    let _ = hub.add_entry(&lane, EntryKind::Notice, hub.store.max_turn(bot), &json!({"text": text}));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_deduplicated_and_capped() {
        let args = json!({"agentId": " a ", "folders": ["/notes", "/work", "/notes", "  "]});
        assert_eq!(requested(&args), Some(("a".to_owned(), vec!["/notes".to_owned(), "/work".to_owned()])));
        assert_eq!(requested(&json!({"agentId": "a"})), None);
        assert_eq!(requested(&json!({"agentId": "a", "folders": []})), None);
        assert_eq!(requested(&json!({"folders": ["/notes"]})), None, "an agent is named");
        assert_eq!(requested(&json!({"agentId": "a", "folders": ["/notes", 7]})), None, "a folder is text");
        let too_many: Vec<String> = (0..=MAX_FOLDERS).map(|i| format!("/f{i}")).collect();
        assert_eq!(requested(&json!({"agentId": "a", "folders": too_many})), None);
    }

    #[test]
    fn a_grant_keeps_every_earlier_folder_and_refuses_to_overflow() {
        let known = vec!["/notes".to_owned(), "/work".to_owned()];
        assert_eq!(
            merged(known.clone(), vec!["/notes".to_owned()]),
            Some(vec!["/notes".to_owned(), "/work".to_owned()])
        );
        assert_eq!(
            merged(known, vec!["/vault".to_owned()]),
            Some(vec!["/notes".to_owned(), "/work".to_owned(), "/vault".to_owned()])
        );
        // Filling the cap exactly is fine, and repeats inside the request collapse.
        let full: Vec<String> = (0..MAX_GRANTED).map(|i| format!("/f{i}")).collect();
        assert_eq!(merged(Vec::new(), full.clone()), Some(full.clone()));
        assert_eq!(merged(full.clone(), vec!["/f0".to_owned()]), Some(full));
        // One more would have to revoke an approved grant to fit, so none is made.
        assert_eq!(merged((0..MAX_GRANTED).map(|i| format!("/f{i}")).collect(), vec!["/new".to_owned()]), None);
    }

    #[test]
    fn the_agent_gets_the_memory_folders_and_the_granted_ones_without_repeats() {
        let all = outside(
            vec!["/mem/bot".to_owned(), "/workspace".to_owned()],
            vec!["/notes".to_owned(), "/mem/bot".to_owned(), String::new()],
        );
        assert_eq!(all, ["/mem/bot", "/workspace", "/notes"]);
        assert!(outside(Vec::new(), Vec::new()).is_empty());
    }
}
