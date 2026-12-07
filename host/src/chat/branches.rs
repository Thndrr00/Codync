//! Conversation branches: a named side conversation of one bot with its own agent session. A branch starts
//! from a message in the main chat, works without touching it, and comes back as a summary card (with any
//! artifacts its turns published already attached to the bot).

use crate::hub::{BotStatus, Hub};
use crate::store::{Branch, BranchState, Entry, EntryKind, Lane, Store, message_text};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::sync::Arc;

/// The `thread_id` prefix that marks a conversation branch (the rest is the branch id).
pub const PREFIX: &str = "branch:";

/// The first message line a branch's own session gets, so the branch starts with the main conversation.
pub fn intro(store: &Store, branch: &Branch) -> Result<String> {
    let before = if branch.parent_seq > 0 {
        store.history(&branch.bot_id, branch.parent_seq.saturating_add(1), 14)?
    } else {
        store.history(&branch.bot_id, i64::MAX, 14)?
    };
    let mut context: Vec<String> = before
        .iter()
        .filter_map(|entry| {
            let text = message_text(&entry.data);
            let text = text.trim();
            if text.is_empty() {
                return None;
            }
            let who = match entry.kind.as_str() {
                "user" => "User",
                "agent" => "You",
                _ => return None,
            };
            Some(format!("{who}: {}", truncate(text, 1200)))
        })
        .collect();
    if !branch.parent_text.trim().is_empty() && !context.iter().any(|line| line.contains(branch.parent_text.trim())) {
        context.push(format!("The message the branch started from: {}", truncate(&branch.parent_text, 1200)));
    }
    let context = if context.is_empty() {
        String::from("(The main chat had no messages before this branch.)")
    } else {
        context.join("\n")
    };
    Ok(format!(
        "[Branch: {}] This is a branch of your main chat with the user. It keeps its own session; nothing said here reaches the main chat. Work on the user's request here, and when you finish, end with a short summary of what you did and which artifacts matter, because the user can bring the branch back into the main chat.\n\n[Main chat before the branch]\n{context}",
        branch.name
    ))
}

fn truncate(text: &str, limit: usize) -> String {
    let mut out: String = text.chars().take(limit).collect();
    if text.chars().count() > limit {
        out.push('…');
    }
    out
}

/// The branch `thread` names, in any state: every branch stays readable after it closes.
pub fn read_thread(store: &Store, bot: &str, thread: &str) -> Result<Branch> {
    let id = thread.strip_prefix(PREFIX).context("unknown conversation")?;
    store.branch_for(bot, id)?.context("unknown branch")
}

/// Checks that `thread` names one of `bot`'s open branches, for `send`.
pub fn check_thread(store: &Store, bot: &str, thread: &str) -> Result<Branch> {
    let branch = read_thread(store, bot, thread)?;
    ensure!(branch.is_open(), "This branch is closed: reopen it before writing in it");
    Ok(branch)
}

/// The branch behind a side conversation, if it is one.
pub fn of_thread(store: &Store, bot: &str, thread: &str) -> Result<Option<Branch>> {
    let Some(id) = thread.strip_prefix(PREFIX) else { return Ok(None) };
    store.branch_for(bot, id)
}

/// Opens a branch from `fromEntryId` (or from the newest message) and announces it in the main chat.
pub fn create(hub: &Arc<Hub>, body: &Value) -> Result<Value> {
    let bot = body["botId"].as_str().context("botId is required")?;
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("unknown bot")?;
    ensure!(!row.config.is_group(), "open a branch from a bot's own chat, not a group");
    let parent = match body["fromEntryId"].as_str().filter(|id| !id.is_empty()) {
        Some(id) => {
            let entry = hub.store.entry(id).filter(|entry| entry.bot_id == bot).context("unknown message")?;
            ensure!(entry.thread_id.is_none(), "a branch starts from a message in the main chat");
            Some(entry)
        }
        None => hub.store.history(bot, i64::MAX, 1)?.pop(),
    };
    let (parent_entry_id, parent_seq, parent_text, turn) = parent.map_or((None, 0, String::new(), 0), |entry| {
        (Some(entry.id), entry.seq, truncate(&message_text(&entry.data), 2000), entry.turn)
    });
    let name = body["name"].as_str().unwrap_or_default();
    let color = body["color"].as_str().unwrap_or_default();
    let branch = hub.store.create_branch(bot, parent_entry_id, parent_seq, &parent_text, name, color)?;
    announce(hub, &row.config, &branch, turn)?;
    Ok(json!({"branch": branch}))
}

/// `replyInThread {botId, entryId, text, name?}`: answers a message in a thread of its own (a branch
/// seeded with that message), so the main chat keeps one line for it. The branch is announced, the
/// reply is posted in it, and the bot answers there. A branch that already exists for that message
/// (open) is reused, so consecutive replies stay in one thread.
pub fn reply_in_thread(hub: &Arc<Hub>, body: &Value) -> Result<Value> {
    let bot = body["botId"].as_str().context("botId is required")?;
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("unknown bot")?;
    ensure!(!row.config.is_group(), "reply in a thread from a bot's own chat, not a group");
    let text =
        body["text"].as_str().map(str::trim).filter(|text| !text.is_empty()).context("the reply needs its text")?;
    let id = body["entryId"].as_str().filter(|id| !id.is_empty()).context("entryId is required")?;
    let entry = hub.store.entry(id).filter(|entry| entry.bot_id == bot).context("unknown message")?;
    ensure!(entry.thread_id.is_none(), "a thread starts from a message in the main chat");
    // The same message keeps one open thread, so a follow-up reply lands where the first did.
    let existing = hub
        .store
        .branches(bot)?
        .into_iter()
        .find(|branch| branch.is_open() && branch.parent_entry_id.as_deref() == Some(id));
    let branch = match existing {
        Some(branch) => branch,
        None => {
            let name = body["name"].as_str().unwrap_or_default();
            let color = body["color"].as_str().unwrap_or_default();
            let seed = truncate(&message_text(&entry.data), 2000);
            let branch = hub.store.create_branch(bot, Some(id.to_owned()), entry.seq, &seed, name, color)?;
            announce(hub, &row.config, &branch, entry.turn)?;
            branch
        }
    };
    let lane = Lane::in_thread(bot, &branch.thread_id());
    let sent = crate::chat::messages::post_in_lane(hub, &row.config, lane, json!({"text": text}))?;
    Ok(json!({"branch": branch, "entry": sent}))
}

fn announce(hub: &Arc<Hub>, cfg: &crate::store::BotConfig, branch: &Branch, turn: i64) -> Result<()> {
    let data = json!({
        "text": format!("Branch opened · {}", branch.name),
        "heading": format!("Branch · {}", branch.name),
        "branch": branch,
        // The side conversation's id, so a client's row shows its unread count and opens it.
        "branchThread": branch.thread_id(),
    });
    let lane = Lane::main(&cfg.id);
    hub.add_entry(&lane, EntryKind::Notice, turn, &data).context("couldn't announce the branch")?;
    Ok(())
}

/// Renames/recolors a branch, archives it, reopens it, or (with `summary`) brings it back.
pub fn change(hub: &Arc<Hub>, body: &Value) -> Result<Value> {
    let bot = body["botId"].as_str().context("botId is required")?;
    let id = body["branchId"].as_str().context("branchId is required")?;
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted).context("unknown bot")?;
    let action = body["action"].as_str().context("action is required")?;
    let branch = match action {
        "rename" => hub.store.update_branch(bot, id, body["name"].as_str(), body["color"].as_str())?,
        "archive" => {
            let branch = hub.store.archive_branch(bot, id)?;
            // A branch put away is closed for the reader too: one alert says what happened in it.
            announce_closed(hub, &row.config, &branch, "Archived");
            branch
        }
        "reopen" => hub.store.reopen_branch(bot, id)?,
        "merge" => {
            let branch = merge(hub, bot, id, body["summary"].as_str())?;
            announce_closed(hub, &row.config, &branch, "came back");
            branch
        }
        other => bail!("unknown branch action `{other}`"),
    };
    Ok(json!({"branch": branch}))
}

/// One aggregated alert when a branch closes: how many replies it took and what it ended with, so
/// a person who was away reads the branch's outcome without opening every message. The alert goes
/// through the computer's notification rules like any other. A branch nobody wrote in says nothing.
fn announce_closed(hub: &Hub, cfg: &crate::store::BotConfig, branch: &Branch, verb: &str) {
    let Ok(entries) = hub.store.thread(&branch.bot_id, &branch.thread_id(), 500) else { return };
    let replies = entries.iter().filter(|entry| entry.kind == "agent" && entry.data["final"] == true).count();
    let asked = entries.iter().filter(|entry| entry.kind == "user").count();
    if asked == 0 && branch.summary.trim().is_empty() {
        return;
    }
    let tail = if branch.summary.trim().is_empty() {
        entries
            .iter()
            .rev()
            .find(|entry| entry.kind == "agent" && entry.data["final"] == true)
            .map(|entry| message_text(&entry.data))
            .unwrap_or_default()
    } else {
        branch.summary.clone()
    };
    let tail: String = tail.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(160).collect();
    let counts = if replies == 0 {
        format!("{asked} asked, no answer yet")
    } else {
        format!("{asked} asked, {replies} answered")
    };
    let title = format!("{} · {} {verb}", cfg.name, branch.name);
    let body = if tail.is_empty() { counts } else { format!("{counts}. {tail}") };
    crate::remote::push::notify(hub, cfg, None, &title, &body, crate::remote::push::AlertKind::Done);
}

/// Posts the branch's result in the main chat and marks it merged.
fn merge(hub: &Arc<Hub>, bot: &str, id: &str, requested: Option<&str>) -> Result<Branch> {
    let branch = hub.store.branch_for(bot, id)?.context("unknown branch")?;
    ensure!(branch.is_open(), "This branch already came back or was archived");
    let summary = match requested.map(str::trim).filter(|text| !text.is_empty()) {
        Some(summary) => summary.to_owned(),
        None => summary_from(hub, &branch)?,
    };
    ensure!(!summary.is_empty(), "the branch has no result to bring back yet");
    let turn = hub.store.max_turn(bot).saturating_add(1);
    let lane = Lane::main(bot);
    let data = json!({
        "text": format!("Branch brought back · {}\n{summary}", branch.name),
        "heading": format!("Branch · {} came back", branch.name),
        "style": "info",
        "branch": {"id": branch.id, "name": branch.name, "color": branch.color, "summary": &summary},
    });
    hub.add_entry(&lane, EntryKind::Notice, turn, &data).context("couldn't bring the branch back")?;
    hub.store.merge_branch(bot, id, &summary)
}

/// The last thing the branch's agent said, or its newest user message when it hasn't answered yet.
fn summary_from(hub: &Arc<Hub>, branch: &Branch) -> Result<String> {
    let entries = hub.store.thread(&branch.bot_id, &branch.thread_id(), 200)?;
    let pick = entries
        .iter()
        .rev()
        .find(|entry| {
            entry.kind == "agent" && entry.data["final"] == true && !message_text(&entry.data).trim().is_empty()
        })
        .or_else(|| {
            entries.iter().rev().find(|entry| entry.kind == "user" && !message_text(&entry.data).trim().is_empty())
        });
    Ok(pick.map(|entry| message_text(&entry.data).trim().chars().take(4000).collect()).unwrap_or_default())
}

/// A branch's live state for the list: open/merged/archived, plus whether its turn is running.
pub fn state(branch: &Branch, runtime: BotStatus, working_thread: Option<&str>) -> &'static str {
    if branch.state == BranchState::Merged {
        return "merged";
    }
    if branch.state == BranchState::Archived {
        return "archived";
    }
    let thread = branch.thread_id();
    if working_thread == Some(thread.as_str()) {
        return match runtime {
            BotStatus::NeedsInput => "waiting",
            _ => "working",
        };
    }
    "open"
}

/// The branch rows for `branches` with their live state.
pub fn list(hub: &Hub, bot: &str) -> Result<Value> {
    let runtime = hub.runtime(bot);
    let branches: Vec<Value> = hub
        .store
        .branches(bot)?
        .into_iter()
        .map(|branch| {
            let mut value = serde_json::to_value(&branch).unwrap_or(Value::Null);
            value["state"] =
                state(&branch, runtime.status, runtime.lane.as_ref().and_then(|lane| lane.thread.as_deref())).into();
            value
        })
        .collect();
    Ok(json!({"branches": branches}))
}

/// The main-chat messages a branch starts from: used by clients that show the root in a branch.
pub fn parent(store: &Store, branch: &Branch) -> Result<Option<Entry>> {
    Ok(branch.parent_entry_id.as_deref().and_then(|id| store.entry(id)))
}

/// A branch's own entries, oldest first (the `thread` method returns these to clients).
pub fn entries(store: &Store, branch: &Branch) -> Result<Vec<Entry>> {
    store.thread(&branch.bot_id, &branch.thread_id(), 500)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_branch_intro_names_its_root_and_the_main_chat() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        store.insert_entry(&Lane::main("b"), EntryKind::User, 1, &json!({"text": "Refactor the parser"})).unwrap();
        let branch = store.create_branch("b", None, 0, "Refactor the parser", "Parser", "blue").unwrap();
        let text = intro(&store, &branch).unwrap();
        assert!(text.contains("Branch: Parser"));
        assert!(text.contains("User: Refactor the parser"));
        assert!(text.contains("nothing said here reaches"));
    }

    #[test]
    fn a_closed_branch_stays_readable_but_takes_no_writes() {
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let branch = store.create_branch("b", None, 0, "", "Parser", "blue").unwrap();
        let thread = branch.thread_id();
        store.merge_branch("b", &branch.id, "Done").unwrap();
        assert_eq!(read_thread(&store, "b", &thread).unwrap().state, BranchState::Merged);
        assert!(check_thread(&store, "b", &thread).is_err(), "a merged branch takes no new messages");
        assert!(read_thread(&store, "other", &thread).is_err(), "another bot's branch stays out of reach");
    }

    #[test]
    fn states_follow_the_branch_and_its_running_turn() {
        let branch = Branch {
            id: "x".into(),
            bot_id: "b".into(),
            name: "One".into(),
            color: "blue".into(),
            state: BranchState::Open,
            parent_entry_id: None,
            parent_seq: 0,
            parent_text: String::new(),
            created_at: 0,
            updated_at: 0,
            merged_at: None,
            summary: String::new(),
        };
        assert_eq!(state(&branch, BotStatus::Idle, None), "open");
        assert_eq!(state(&branch, BotStatus::Working, Some("branch:x")), "working");
        assert_eq!(state(&branch, BotStatus::Working, Some("branch:y")), "open");
        let mut merged = branch;
        merged.state = BranchState::Merged;
        assert_eq!(state(&merged, BotStatus::Working, Some("branch:x")), "merged");
    }
}
