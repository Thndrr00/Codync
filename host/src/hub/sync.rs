//! Bot snapshots shared by full, incremental and live synchronization.

use super::{BotStatus, Hub};
use crate::LockExt;
use crate::store::BotRow;
use anyhow::Result;
use serde_json::{Value, json};

/// The thread a bot's row opens: its main chat while a card waits there, else the newest thread
/// that waits for the person (an open approval first, then unread replies). `None` is the main chat.
///
/// OpenBot triage-18405: a question, approval or takeover in a side thread must give the agent its
/// "Needs you" state, and opening the agent must land on that thread. The main chat keeps priority,
/// as in OpenBot, so a person is never taken away from an older card in the chat itself.
pub(crate) fn waiting_thread(approval_threads: &[Option<String>], unread_threads: &[String]) -> Option<String> {
    if approval_threads.iter().any(Option::is_none) {
        return None;
    }
    approval_threads.iter().flatten().next().cloned().or_else(|| unread_threads.first().cloned())
}

/// Whether a bot's roster row says it needs the person: the host already says `needsInput`, or a
/// thread waits with a card or unread replies the runtime hasn't folded into the main status.
pub(crate) fn needs_you(status: BotStatus, approvals: usize, unread_threads: usize) -> bool {
    status == BotStatus::NeedsInput || approvals > 0 || unread_threads > 0
}

impl Hub {
    pub fn bot_json(&self, row: &BotRow) -> Value {
        let cfg = &row.config;
        let mut v = serde_json::to_value(cfg).expect("BotConfig is plain data and always serializes");
        v["managedWorkspace"] = crate::agent::workspace::is_managed(cfg).into();
        // Null where there is no switch to show.
        v["harnessMemory"] =
            (!cfg.is_group() && crate::agent::own_memory::switchable(cfg)).then_some(cfg.harness_memory).into();
        // Null where Codync doesn't summarize the chat. The sizes it may take: none until the agent tells its window.
        // A channel has no agent of its own: Compact context is hidden unless one of its members can do it.
        let compacts = if cfg.is_group() {
            crate::chat::group::channel_compact_available(&self.store, cfg)
        } else {
            crate::agent::bot::offers_threshold(&self.store, cfg)
        };
        v["compaction"] = if compacts { v["compaction"].take() } else { Value::Null };
        let window = compacts
            .then(|| {
                if cfg.is_group() {
                    cfg.members
                        .iter()
                        .filter_map(|id| self.store.bot(id).ok().flatten())
                        .filter(|row| crate::agent::bot::offers_threshold(&self.store, &row.config))
                        .find_map(|row| crate::agent::bot::context_window(&self.store, &row.config.id))
                } else {
                    crate::agent::bot::context_window(&self.store, &cfg.id)
                }
            })
            .flatten();
        v["compactionTokens"] = json!(window.and_then(codync_mem::compaction::sizes));
        if !cfg.is_group() {
            v["harnessMemoryShared"] = crate::agent::own_memory::shared(cfg).into();
            v["sharedMemory"] = crate::chat::memory::shared(cfg).into();
            v["memoryRev"] = self.store.memory_rev().into();
            v["devServers"] = self.dev_servers.wire(&cfg.id);
        }
        let rt = if cfg.is_group() {
            // A group has no agent: Fast mode belongs to its members.
            crate::hub::Runtime {
                fast_mode: crate::agent::config::FastModeSupport::default(),
                ..self.group_runtime(cfg)
            }
        } else {
            self.runtime.locked().get(&cfg.id).cloned().unwrap_or_default()
        };
        let last = self.store.last_message(&cfg.id);
        v["rev"] = row.rev.into();
        v["deleted"] = row.deleted.into();
        v["status"] = json!(rt.status);
        v["activity"] = rt.activity.into();
        v["startedAt"] = rt.started_at.into();
        v["workingChat"] = rt.lane.as_ref().map(|l| l.chat.clone()).into();
        v["fastModeSupport"] = rt.fast_mode.as_str().into();
        if !cfg.is_group() {
            v["agentStep"] = json!(rt.agent_step);
            v["resting"] = json!(crate::agent::fallback::resting(&self.store, cfg, crate::store::now_ms()));
        }
        v["fastModeIssue"] = rt.fast_mode.issue().into();
        let unread = self.store.unread(&cfg.id, row.read_rev);
        v["unread"] = unread.into();
        v["readRev"] = row.read_rev.into();
        // OpenBot triage-18405: a wait in a side thread belongs to its agent too, and opening it
        // lands on that thread. A group has no agent of its own, so its row keeps the runtime state.
        // A thread wait is unread by the store's own count, so an idle, read bot costs no extra query.
        let (needs_you, needs_you_thread) = if cfg.is_group() {
            (rt.status == BotStatus::NeedsInput, None)
        } else if rt.status == BotStatus::NeedsInput || unread > 0 {
            let approvals = self.store.pending_approvals(&cfg.id).unwrap_or_default();
            // Open threads only: an archived thread keeps its unread count out of the roster.
            // A channel's own thread is that channel's wait, not the agent's (OpenBot triage-18405).
            let waiting: Vec<String> = self
                .store
                .threads(&cfg.id, false)
                .unwrap_or_default()
                .into_iter()
                .filter(|thread| thread.unread > 0)
                .map(|thread| thread.id)
                .filter(|id| !crate::agent::bot::approval_visibility::is_messaging_thread(Some(id.as_str())))
                .collect();
            let approval_threads: Vec<Option<String>> = approvals.iter().map(|entry| entry.thread_id.clone()).collect();
            (needs_you(rt.status, approvals.len(), waiting.len()), waiting_thread(&approval_threads, &waiting))
        } else {
            (false, None)
        };
        v["needsYou"] = needs_you.into();
        v["needsYouThread"] = needs_you_thread.into();
        let preview = last.as_ref().map(|l| match &l.author {
            // A group names who spoke.
            Some(author) if cfg.is_group() => format!("{}: {}", self.bot_name(author), l.text),
            Some(_) => l.text.clone(),
            None => format!("You: {}", l.text),
        });
        v["lastMessage"] = preview.map(|p| crate::agent::acp::truncate(&p, 280)).into();
        v["lastAt"] = last.map_or(cfg.created_at, |l| l.at).into();
        v
    }

    /// Full refreshes retain cached client state, so they need deletion records too.
    pub fn bots_json(&self, since: i64) -> Result<Vec<Value>> {
        Ok(self.store.bots()?.iter().filter(|b| b.rev > since).map(|b| self.bot_json(b)).collect())
    }
}

#[cfg(test)]
mod tests {
    use crate::hub::Hub;
    use crate::remote::identity::Identity;
    use crate::store::Store;
    use serde_json::json;

    #[test]
    fn a_bot_offers_compaction_sizes_once_its_agent_tells_the_window() {
        let dir = std::env::temp_dir().join(format!("codync-compaction-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("t.db")).unwrap();
        for (id, backend) in [("c", "claude"), ("g", "gemini")] {
            let bot = json!({"id": id, "name": id, "backend": backend, "cwd": "/tmp", "compaction": 300_000});
            store.save_bot(&serde_json::from_value(bot).unwrap()).unwrap();
        }
        let hub = Hub::new(store, "test".into(), Identity::load_or_create(&dir).unwrap(), "token".into(), 0);

        let claude = hub.bot_value_for_test("c");
        assert_eq!(claude["compaction"], 300_000);
        assert!(claude["compactionTokens"].is_null(), "no window reported yet");
        hub.store.kv_set("context.window.c", "1000000").unwrap();
        assert_eq!(
            hub.bot_value_for_test("c")["compactionTokens"],
            json!({"min": 50_000, "max": 960_000, "step": 10_000, "presets": (1..=9).map(|n| n * 100_000).collect::<Vec<u64>>()})
        );

        let gemini = hub.bot_value_for_test("g");
        assert!(gemini["compaction"].is_null() && gemini["compactionTokens"].is_null(), "Codync can't compact it");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_wait_in_a_thread_lights_the_agent_and_opens_that_thread() {
        let dir = std::env::temp_dir().join(format!("codync-thread-attention-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("t.db")).unwrap();
        let bot = json!({"id": "b", "name": "b", "backend": "claude", "cwd": "/tmp"});
        store.save_bot(&serde_json::from_value(bot).unwrap()).unwrap();
        let hub = Hub::new(store, "test".into(), Identity::load_or_create(&dir).unwrap(), "token".into(), 0);

        let thread = crate::store::Lane::in_thread("b", "doc:review");
        hub.store
            .insert_entry(
                &thread,
                crate::store::EntryKind::Permission,
                1,
                &json!({"status": "pending", "title": "Approve"}),
            )
            .unwrap();
        let card = hub.bot_value_for_test("b");
        assert_eq!(card["needsYou"], true);
        assert_eq!(card["needsYouThread"], "doc:review");

        // The main chat keeps priority: a card there opens the chat, never a thread.
        hub.store
            .insert_entry(
                &crate::store::Lane::main("b"),
                crate::store::EntryKind::Permission,
                1,
                &json!({"status": "pending"}),
            )
            .unwrap();
        let card = hub.bot_value_for_test("b");
        assert_eq!(card["needsYou"], true);
        assert!(card["needsYouThread"].is_null());

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn an_unread_thread_waits_for_the_person_even_without_a_card() {
        let dir = std::env::temp_dir().join(format!("codync-thread-unread-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("t.db")).unwrap();
        let bot = json!({"id": "b", "name": "b", "backend": "claude", "cwd": "/tmp"});
        store.save_bot(&serde_json::from_value(bot).unwrap()).unwrap();
        let hub = Hub::new(store, "test".into(), Identity::load_or_create(&dir).unwrap(), "token".into(), 0);

        let thread = crate::store::Lane::in_thread("b", "routine:1");
        hub.store
            .insert_entry(&thread, crate::store::EntryKind::Agent, 1, &json!({"final": true, "text": "Done"}))
            .unwrap();
        let card = hub.bot_value_for_test("b");
        assert_eq!(card["needsYou"], true);
        assert_eq!(card["needsYouThread"], "routine:1");

        // A messaging thread waits in its channel, not on the agent's roster row.
        let slack = json!({"id": "s", "name": "s", "backend": "claude", "cwd": "/tmp"});
        hub.store.save_bot(&serde_json::from_value(slack).unwrap()).unwrap();
        hub.store
            .insert_entry(
                &crate::store::Lane::in_thread("s", "slack-C1"),
                crate::store::EntryKind::Agent,
                1,
                &json!({"final": true, "text": "Done"}),
            )
            .unwrap();
        let card = hub.bot_value_for_test("s");
        assert_eq!(card["needsYou"], false);
        assert!(card["needsYouThread"].is_null());

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn waiting_thread_prefers_a_card_and_falls_back_to_the_newest_unread_thread() {
        assert_eq!(
            waiting_thread(&[Some("doc:a".into())], &["routine:b".into()]),
            Some("doc:a".into()),
            "an approval is the wait to open"
        );
        assert_eq!(waiting_thread(&[None], &["doc:a".into()]), None, "the main chat keeps priority");
        assert_eq!(waiting_thread(&[], &["routine:b".into()]), Some("routine:b".into()));
        assert_eq!(waiting_thread(&[], &[]), None);
    }

    #[test]
    fn a_channel_hides_compact_context_unless_a_member_can_compact() {
        let dir = std::env::temp_dir().join(format!("codync-channel-compaction-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("t.db")).unwrap();
        for (id, backend) in [("a", "claude"), ("b", "gemini")] {
            let bot = json!({"id": id, "name": id, "backend": backend, "cwd": "/tmp"});
            store.save_bot(&serde_json::from_value(bot).unwrap()).unwrap();
        }
        let hub = Hub::new(store, "test".into(), Identity::load_or_create(&dir).unwrap(), "token".into(), 0);
        let save = |members: &[&str]| {
            let group = json!({"id": "g", "name": "g", "kind": "group", "members": members, "compaction": 300_000});
            hub.store.save_bot(&serde_json::from_value(group).unwrap()).unwrap();
        };
        save(&["b"]);
        let card = hub.bot_value_for_test("g");
        assert!(card["compaction"].is_null(), "no member can compact this channel");

        save(&["b", "a"]);
        let card = hub.bot_value_for_test("g");
        assert!(card["compaction"].is_number(), "the Claude member makes Compact context available");
        assert!(card["compactionTokens"].is_null(), "no member reported a window yet");
        hub.store.kv_set("context.window.a", "1000000").unwrap();
        let card = hub.bot_value_for_test("g");
        assert!(card["compactionTokens"].is_object(), "the window comes from the member who can compact");
        hub.store.kv_set("context.window.b", "1000000").unwrap();
        assert_eq!(
            hub.bot_value_for_test("g")["compactionTokens"],
            json!({"min": 50_000, "max": 960_000, "step": 10_000, "presets": (1..=9).map(|n| n * 100_000).collect::<Vec<u64>>()})
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}
