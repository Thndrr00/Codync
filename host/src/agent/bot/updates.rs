//! Agent → client: `session/update`s, permission requests and streamed text mapped onto entries.

use super::approval_age;
use super::fast_mode::Listing;
use super::stall::ToolOutcome;
use super::tool_entry::{activity, mark_bookkeeping, merge_tool_content};
use super::{Actor, EXIT_RECOVERY_NOTICE, NoticeStyle, Reacted, Seg, SegKind, turn_rules};
use crate::agent::acp::{self, Incoming};
use crate::hub::BotStatus;
use crate::remote::push::{self, AlertKind};
use crate::store::{EntryKind, Permission};
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;

#[cfg(test)]
#[path = "updates_tests.rs"]
mod tests;

/// Hermes presents clarification questions as ACP permission cards when form elicitation is unavailable.
/// These are questions for the user, even if the bot is configured to approve tools automatically.
fn is_hermes_clarification(tool: &Value) -> bool {
    tool["toolCallId"].as_str().is_some_and(|id| id.starts_with("clarify-"))
        && tool["rawInput"]["question"].is_string()
        && tool["rawInput"]["choices"].is_array()
}

/// What a completed media tool call made: its kind, what it left and what was asked for.
fn media_of(update: &Value) -> Option<(crate::media::Kind, crate::media::Output, Option<String>)> {
    let kind = crate::media::kind(update)?;
    let output = crate::media::output(update)?;
    let prompt = update["rawInput"]["prompt"].as_str().map(str::to_owned);
    Some((kind, output, prompt))
}

/// Who waits for an approval card's answer.
pub(super) enum Answer {
    /// The agent's `session/request_permission`, by its JSON-RPC id.
    Agent(Value),
    /// A Codync tool (`Cmd::Approve`): true when the user allowed it.
    Codync(oneshot::Sender<bool>),
}

impl Actor {
    pub(super) async fn on_incoming(&mut self, inc: Option<Incoming>) {
        match inc {
            None | Some(Incoming::Closed { .. }) => {
                let tail = match inc {
                    Some(Incoming::Closed { stderr_tail }) => stderr_tail,
                    _ => String::new(),
                };
                // OpenBot nightly triage-15555: a Claude process that dies with live background work must not
                // leave the chat saying "waiting" forever. Announce once and put a short recovery turn first.
                let children = self.task_started || self.background_children || self.cancel_deadline.is_some();
                if self.turn.is_some()
                    && !self.stop_requested
                    && turn_rules::recovery_after_exit(children, self.cfg.backend == "claude", self.recovery_announced)
                {
                    self.recovery_announced = true;
                    self.notice(EXIT_RECOVERY_NOTICE, NoticeStyle::Info);
                    if self.active_routine.is_none() && self.active_group.is_none() && self.active_request.is_none() {
                        self.queue_recovery();
                    }
                }
                self.conn = None;
                // The in-flight prompt request resolves with an error; finish_turn reports it with this output.
                self.exit_tail = Some(tail);
            }
            Some(Incoming::Notification { method, params }) => {
                // Any session's, turn or not: the agent changed an option itself.
                if method == "session/update"
                    && params["update"]["sessionUpdate"] == "config_option_update"
                    && let Some(sid) = params["sessionId"].as_str()
                {
                    self.note_options(sid, &params["update"], Listing::Update);
                } else if method == "session/update"
                    && params["sessionId"].as_str() == self.turn_session.as_deref()
                    && self.turn.is_some()
                {
                    self.watchdog.seen(&params["update"]);
                    self.note_skill_use(&params["update"]);
                    self.on_update(&params["update"]);
                    if let Some(reason) = self.watchdog.tripped() {
                        tracing::warn!(bot = %self.cfg.id, "stopping a turn stuck in a tool loop");
                        let notice = json!({"text": reason, "style": "error"});
                        self.hub.add_entry(&self.lane, EntryKind::Notice, self.turn.unwrap_or(0), &notice);
                        self.cancel_turn().await;
                    } else if self.loop_guard.tripped().is_some() && !self.stop_requested {
                        self.cancel_turn().await;
                    }
                } else if method == "warning" {
                    // Codex warns mid-turn that it fell back to live web search because the thread was
                    // started with no `web_search_mode` (OpenBot triage-20007). Search works and the
                    // person can't act on it, so it stays in the log and never reaches the chat — which
                    // is also how Codync treats every other provider warning.
                    tracing::info!(
                        bot = %self.cfg.id,
                        warning = %params["message"].as_str().unwrap_or_default(),
                        "provider warning"
                    );
                }
            }
            Some(Incoming::Request { id, method, params }) => {
                let Some(conn) = &self.conn else { return };
                let acp = conn.acp.clone();
                if method == "session/request_permission" && self.turn.is_some() {
                    self.on_permission(id, params).await;
                } else {
                    let _ = acp.respond_error(id, -32601, &format!("{method} is not supported by Codync")).await;
                }
            }
        }
    }

    /// Feeds a finished tool call to the stall gate; a tripped gate is stopped by `on_incoming`.
    fn observe_tool_end(&mut self, status: &str, title: &str, output: &str) {
        let outcome = match status {
            "completed" => ToolOutcome::Succeeded,
            "failed" => ToolOutcome::Failed { title, output },
            _ => return,
        };
        if let Some(reason) = self.loop_guard.observe(&outcome) {
            tracing::warn!(bot = %self.cfg.id, %reason, "stopping a looping turn");
        }
    }

    pub(super) fn on_update(&mut self, u: &Value) {
        let turn = self.turn.unwrap_or(0);
        match u["sessionUpdate"].as_str().unwrap_or_default() {
            "agent_message_chunk" => {
                let t = acp::content_text(&u["content"]);
                self.append(SegKind::Text, &t);
                self.set_activity("Writing a reply…");
            }
            "agent_thought_chunk" => {
                let t = acp::content_text(&u["content"]);
                self.append(SegKind::Thought, &t);
                // A thought is neither the first text nor a step: keep "Thinking it through…" until one of them.
            }
            "tool_call" => {
                self.close_seg();
                let tool_id = u["toolCallId"].as_str().unwrap_or_default().to_owned();
                let mut data = json!({
                    "toolCallId": tool_id,
                    "title": u["title"].as_str().unwrap_or("Tool"),
                    "toolKind": u["kind"].as_str().unwrap_or("other"),
                    "status": u["status"].as_str().unwrap_or("pending"),
                    "output": "",
                    "diffs": [],
                    "locations": u["locations"].clone(),
                });
                merge_tool_content(&mut data, &u["content"]);
                mark_bookkeeping(&self.cfg, &mut data);
                crate::chat::memory::turns::touched(&self.hub, &self.cfg, &data);
                // openbot triage-20466: the files this call reported, for a link that names only a file.
                super::file_history::track(&self.hub, &self.cfg.id, &data, false);
                let title = data["title"].as_str().unwrap_or("Tool").to_owned();
                if super::tool_entry::starts_background_task(&title) {
                    self.task_started = true;
                }
                // OpenBot 0.86.0: the quiet tool is the run saying it has nothing to report, so whatever
                // text it also writes is not an answer.
                if super::tool_entry::calls_no_update(&title) {
                    self.marker_answer = true;
                }
                let status = data["status"].as_str().unwrap_or_default().to_owned();
                self.observe_tool_end(&status, &title, data["output"].as_str().unwrap_or_default());
                let working = activity(&data).to_owned();
                if status == "completed"
                    && let Some(media) = media_of(u)
                {
                    let (kind, output, prompt) = media;
                    data["mediaShared"] = json!(true);
                    self.begin_media(kind, output, prompt);
                }
                if let Some(e) = self.add(EntryKind::Tool, turn, data) {
                    self.tools.insert(tool_id, e.id);
                }
                self.set_activity(&working);
            }
            "tool_call_update" => {
                let tool_id = u["toolCallId"].as_str().unwrap_or_default();
                let Some(entry_id) = self.tools.get(tool_id).cloned() else { return };
                let Some(mut e) = self.hub.store.entry(&entry_id) else { return };
                let before = e.data["status"].as_str().unwrap_or_default().to_owned();
                for (k, key) in [("title", "title"), ("kind", "toolKind"), ("status", "status")] {
                    if let Some(v) = u[k].as_str() {
                        e.data[key] = v.into();
                    }
                }
                if !u["locations"].is_null() {
                    e.data["locations"] = u["locations"].clone();
                }
                merge_tool_content(&mut e.data, &u["content"]);
                mark_bookkeeping(&self.cfg, &mut e.data);
                crate::chat::memory::turns::touched(&self.hub, &self.cfg, &e.data);
                // openbot triage-20466: a call that completes on an update reports its files here too,
                // so a link that names only a file can open them later.
                super::file_history::track(&self.hub, &self.cfg.id, &e.data, before == "completed");
                let working = (e.data["status"] == "in_progress").then(|| activity(&e.data).to_owned());
                let status = e.data["status"].as_str().unwrap_or_default().to_owned();
                let title = e.data["title"].as_str().unwrap_or("Tool").to_owned();
                // The picture or clip a media tool made goes to the chat once, as its own message.
                let media = (status == "completed" && e.data["mediaShared"].is_null()).then(|| media_of(u)).flatten();
                if let Some((kind, output, prompt)) = media {
                    e.data["mediaShared"] = json!(true);
                    self.begin_media(kind, output, prompt);
                }
                self.hub.set_entry(&entry_id, &e.data);
                if status != before {
                    self.observe_tool_end(&status, &title, e.data["output"].as_str().unwrap_or_default());
                }
                if let Some(working) = working {
                    self.set_activity(&working);
                }
            }
            "compaction_update" => {
                if let Some(conn) = self.conn.as_mut() {
                    conn.reports_compaction = true;
                }
                // Claude's adapter carries the summary on one of its completed updates.
                if u["status"] == "completed" {
                    let summary = acp::content_text(&u["summary"]);
                    self.compacted(
                        u["compactionId"].as_str().unwrap_or_default(),
                        (!summary.trim().is_empty()).then_some(summary),
                    );
                }
            }
            "usage_update" => {
                let info = &u["_meta"]["_claude/rateLimit"];
                if info.is_object() {
                    crate::usage::ingest_claude_rate_limit(&self.hub, info);
                }
                if let Some(used) = u["used"].as_u64() {
                    self.track_usage(used, u["size"].as_u64().unwrap_or(0));
                }
            }
            "plan" => {
                let data = json!({"entries": u["entries"].clone(), "author": self.cfg.id});
                match &self.plan_entry {
                    Some(id) => {
                        self.hub.set_entry(id, &data);
                    }
                    None => {
                        if let Some(e) = self.add(EntryKind::Plan, turn, data) {
                            self.plan_entry = Some(e.id);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) async fn on_permission(&mut self, rpc_id: Value, params: Value) {
        use crate::agent::approval_rules::{self, Decision, Outcome};
        let options = params["options"].as_array().cloned().unwrap_or_default();
        let tool = &params["toolCall"];
        let title = tool["title"]
            .as_str()
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                let eid = self.tools.get(tool["toolCallId"].as_str()?)?;
                self.hub.store.entry(eid)?.data["title"].as_str().map(str::to_owned)
            })
            .unwrap_or_else(|| "Use a tool".into());
        let raw = &tool["rawInput"];
        let command = raw["command"].as_str().map(str::to_owned).or_else(|| {
            raw["command"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" "))
        });
        let kind = tool["kind"].as_str().unwrap_or("other");
        use crate::agent::security_profile::SecurityProfile;
        let profile =
            self.cfg.security_profile.unwrap_or_else(|| SecurityProfile::from_permission(self.cfg.permission));
        // The forbidden commands, then the user's rules, then the bot's general setting: one decision, the same one the
        // rule editor's tester gives.
        let quick =
            if self.cfg.action_rules_on { approval_rules::quick_rules(&self.cfg.action_rules) } else { Vec::new() };
        let evaluation = approval_rules::evaluate(
            &self.cfg.approval_rules,
            &quick,
            self.cfg.permission,
            kind,
            command.as_deref(),
            &title,
        );
        match &evaluation.outcome {
            Outcome::Forbidden { pattern } => {
                self.refuse(rpc_id, &options, &format!("Blocked command (\"{pattern}\"), never allowed: {title}"))
                    .await;
                return;
            }
            Outcome::Rule { decision: Decision::Deny, pattern, .. } => {
                // triage-15934: tell the person which profile stopped a write and how to change it.
                let hint = SecurityProfile::blocked_write_hint(profile, kind, true);
                let why = if hint.is_empty() {
                    format!("Denied by your rule \"{pattern}\": {title}")
                } else {
                    format!("Denied by your rule \"{pattern}\": {title} {hint}")
                };
                self.refuse(rpc_id, &options, &why).await;
                return;
            }
            _ => {}
        }
        let rule_pattern = match &evaluation.outcome {
            Outcome::Rule { pattern, .. } => Some(pattern.clone()),
            _ => None,
        };
        let mut allowed = matches!(
            evaluation.outcome,
            Outcome::Rule { decision: Decision::Allow, .. } | Outcome::Setting { permission: Permission::Auto }
        );
        let map = crate::approval_automation::load(&self.hub.store);
        let auto_approved = crate::approval_automation::enabled(&map, &self.cfg.backend);
        // An opted-in backend can auto-approve its ordinary tools, but never a deletion, secret,
        // computer-use or public-post card (approval_automation::always_manual).
        if !allowed {
            let card = json!({"title": title, "toolKind": kind});
            allowed = crate::approval_automation::should_auto_approve(&map, &self.cfg.backend, &card);
        }
        // OpenBot 0.77.0: Gemini (incl. Antigravity) uses Codync's own tools without a card at Full
        // access or while workspace-confined, the same as Claude agents. Shell commands, file changes,
        // other servers and every other backend keep their card. `evaluate` has already refused a
        // forbidden command or one denied by the person's rules, so this can only add an own tool.
        if !allowed {
            let confined = self.cfg.permission == Permission::Ask && profile != SecurityProfile::Full;
            allowed = approval_rules::own_tool_allowed(
                &self.cfg.backend,
                profile,
                auto_approved,
                confined,
                kind,
                &title,
                raw,
                std::path::Path::new(&self.cfg.cwd),
            );
        }
        // Like the bot's automatic setting always did: with no allow option, its first option.
        if allowed
            && !is_hermes_clarification(tool)
            && self.pick_option(&rpc_id, &options, &["allow_once", "allow_always"], true).await
        {
            return;
        }
        let mut detail = json!({"output": "", "diffs": []});
        merge_tool_content(&mut detail, &tool["content"]);
        let data = json!({
            "title": title,
            "toolKind": kind,
            "command": command,
            "detail": detail["output"],
            "diffs": detail["diffs"],
            "cwd": self.cfg.cwd,
            "options": options.iter().map(|o| json!({"optionId": o["optionId"], "name": o["name"], "kind": o["kind"]})).collect::<Vec<_>>(),
            "status": "pending",
            "inputEntryIds": self.turn_entries,
            "selected": Value::Null,
            // The rule that asked for this card, when one did (the bot itself approves everything).
            "rule": rule_pattern,
        });
        self.show_card(&title, data, Answer::Agent(rpc_id));
    }

    /// `Cmd::Approve`: Allow or Deny on a card, with what the tool will do in its details.
    pub(super) fn ask_approval(&mut self, title: &str, detail: &str, reply: oneshot::Sender<bool>) {
        if self.turn.is_none() {
            return; // dropping `reply` refuses: no turn waits on it
        }
        let data = json!({
            "title": title, "toolKind": "other", "command": Value::Null, "detail": detail, "diffs": [],
            "options": [{"optionId": "allow", "name": "Allow", "kind": "allow_once"},
                        {"optionId": "deny", "name": "Deny", "kind": "reject_once"}],
            "status": "pending", "selected": Value::Null,
        });
        self.show_card(title, data, Answer::Codync(reply));
    }

    /// Posts an approval card in the turn's lane and tells the user it needs them. While a downloaded update's
    /// restart waits for the provider to go idle, an ordinary question is detached instead: the card stays open,
    /// the agent ends its turn, and the later answer arrives as a new message (OpenBot nightly triage-12975).
    fn show_card(&mut self, title: &str, data: Value, answer: Answer) {
        let question = super::turn_rules::Question {
            choice: data["choices"].is_array()
                || data["options"].as_array().is_some_and(|options| {
                    options.iter().any(|o| matches!(o["kind"].as_str(), Some("choice" | "answer")))
                }),
            secret: data["secret"].as_bool() == Some(true) || data["vault"].is_object(),
            routine_thread: self.active_routine.is_some() || self.lane.thread.is_some(),
            saving: false,
        };
        let detach = crate::update::restart_waiting() && super::turn_rules::detachable_question(&question);
        let turn = self.turn.unwrap_or(0);
        self.close_seg();
        // OpenBot nightly triage-13781: a chat-app approval must show in the agent's chat and
        // sidebar, not only in the messaging thread where the turn runs. Keep that thread on the
        // card so the channel bridge can still find its link and answer there.
        let lane = super::approval_visibility::approval_lane(&self.lane, &self.cfg.id);
        if lane != self.lane {
            data["executionThread"] = self.lane.thread.clone().into();
        }
        let created = self.add_in(&lane, EntryKind::Permission, turn, data);
        if let Some(e) = &created {
            if detach {
                self.detach_question(&e.id, answer, title);
                return;
            }
            self.perms.insert(e.id.clone(), answer);
            self.waiting.asked(&e.id, Instant::now());
        }
        self.hub.set_runtime(&self.cfg.id, |r| {
            r.status = BotStatus::NeedsInput;
            r.activity = format!("Needs approval: {title}");
        });
        let approval = created.map(|e| approval_age::approval_payload(&e.id, &e.data));
        // Tapping it opens where the card is: the group, for a room turn.
        let target = self.hub.store.bot(&self.lane.chat).ok().flatten().map_or_else(|| self.cfg.clone(), |r| r.config);
        push::notify_with(
            &self.hub,
            &target,
            Some(&self.cfg.id),
            &format!("{} needs you", self.cfg.name),
            title,
            AlertKind::NeedsInput,
            approval,
        );
    }

    /// Lets the agent's turn end while the card stays open: the waiting update or routine can go on, and answering
    /// the card later starts a new message with the answer (OpenBot nightly triage-12975).
    fn detach_question(&mut self, entry_id: &str, answer: Answer, question: &str) {
        if let Answer::Agent(rpc_id) = answer
            && let Some(conn) = &self.conn
        {
            let acp = conn.acp.clone();
            let result = json!({"outcome": {"outcome": "cancelled"}});
            tokio::spawn(async move {
                let _ = acp.respond(rpc_id, result).await;
            });
        }
        if let Some(mut e) = self.hub.store.entry(entry_id) {
            e.data["status"] = "detached".into();
            e.data["detached"] = true.into();
            self.hub.set_entry(entry_id, &e.data);
        }
        self.detached_questions.insert(entry_id.to_owned(), super::DetachedQuestion { question: question.to_owned() });
        tracing::info!(bot = %self.cfg.id, entry = entry_id, "detached an open question so a provider update can proceed");
    }

    /// Keeps every card of a turn that ends early answerable: the card stays in the chat and its answer arrives
    /// as a new message, the same detachment an update restart uses (OpenBot nightly triage-15551).
    pub(super) fn detach_open_cards(&mut self) {
        let open: Vec<(String, String)> = self
            .perms
            .keys()
            .map(|id| {
                let title = self
                    .hub
                    .store
                    .entry(id)
                    .and_then(|e| e.data["title"].as_str().map(str::to_owned))
                    .unwrap_or_else(|| "Approval".to_owned());
                (id.clone(), title)
            })
            .collect();
        for (id, title) in open {
            if let Some(answer) = self.perms.remove(&id) {
                self.detach_question(&id, answer, &title);
            }
        }
    }

    /// Answers permission request `rpc_id` with its first option of one of `kinds`, in that order
    /// (with `any`, its first option when none fits); false when there's no such option or agent.
    pub(super) async fn pick_option(&self, rpc_id: &Value, options: &[Value], kinds: &[&str], any: bool) -> bool {
        let pick = kinds
            .iter()
            .find_map(|k| options.iter().find(|o| o["kind"] == *k))
            .or_else(|| if any { options.first() } else { None });
        let (Some(option), Some(conn)) = (pick, &self.conn) else { return false };
        let picked = json!({"outcome": {"outcome": "selected", "optionId": option["optionId"]}});
        let _ = conn.acp.respond(rpc_id.clone(), picked).await;
        true
    }

    /// A Codync card whose tool stopped waiting (it timed out, or its call was dropped) expires, buttons and all.
    pub(super) async fn expire_abandoned(&mut self) {
        let gone: Vec<String> = self
            .perms
            .iter()
            .filter(|(_, answer)| matches!(answer, Answer::Codync(reply) if reply.is_closed()))
            .map(|(id, _)| id.clone())
            .collect();
        for id in gone {
            self.answer_permission(&id, None).await;
        }
    }

    pub(super) async fn answer_permission(&mut self, entry_id: &str, option_id: Option<String>) {
        self.waiting.answered(entry_id);
        let Some(answer) = self.perms.remove(entry_id) else {
            // No agent waits on it any more (its process went away): close the card, so it
            // can't be answered as if it still mattered.
            if let Some(mut e) = self.hub.store.entry(entry_id)
                && e.data["status"] == "pending"
            {
                e.data["status"] = "cancelled".into();
                self.hub.set_entry(entry_id, &e.data);
            }
            return;
        };
        let mut status = if option_id.is_some() { "answered" } else { "cancelled" };
        match answer {
            Answer::Agent(rpc_id) => {
                let outcome = match &option_id {
                    Some(o) => json!({"outcome": {"outcome": "selected", "optionId": o}}),
                    None => json!({"outcome": {"outcome": "cancelled"}}),
                };
                if let Some(conn) = &self.conn {
                    let _ = conn.acp.respond(rpc_id, outcome).await;
                }
            }
            Answer::Codync(reply) => {
                // The tool stopped waiting (see `expire_abandoned`): nothing acts on the answer.
                if reply.send(option_id.as_deref() == Some("allow")).is_err() {
                    status = "expired";
                }
            }
        }
        if let Some(mut e) = self.hub.store.entry(entry_id) {
            e.data["status"] = status.into();
            e.data["selected"] = option_id.into();
            self.hub.set_entry(entry_id, &e.data);
        }
        if self.perms.is_empty() && self.turn.is_some() {
            self.hub.set_runtime(&self.cfg.id, |r| {
                r.status = BotStatus::Working;
                r.activity = "Continuing…".into();
            });
        }
    }

    /// A `send_message`: the user's next bubble, in the turn's lane, right away. Only in the
    /// bot's own chat; a room, a bot request or a routine reads the turn's reply.
    pub(super) fn send_to_user(&mut self, text: String) -> anyhow::Result<()> {
        let Some(turn) = self.turn else { anyhow::bail!("no turn is running") };
        if self.active_request.is_some() {
            anyhow::bail!(
                "send_message isn't available in a bot request: your final reply goes to the requesting bot, so put your answer there"
            );
        }
        if self.active_group.is_some() || self.active_routine.is_some() {
            anyhow::bail!("send_message isn't available in this turn: write your answer as your reply");
        }
        if self.proactive_turn && super::proactive::is_silent(&text) {
            return Ok(());
        }
        // OpenBot 0.86.0: a message that is only the no-update marker is no message at all, and the
        // turn that wrote it has nothing to announce. A routine run and a room never reach here, and
        // a check-in's own silence is settled above.
        if crate::chat::routine_quiet::is_no_update_marker(&text) {
            self.marker_answer = true;
            return Ok(());
        }
        self.close_seg();
        self.add(EntryKind::Agent, turn, json!({"text": text, "final": true}))
            .ok_or_else(|| anyhow::anyhow!("couldn't save the message"))?;
        self.sent.push(text);
        self.last_text = None;
        self.set_activity("Working…");
        Ok(())
    }

    /// `react`: the emoji goes on the user's message this turn answers, or in a room on a message the bot was shown.
    pub(super) fn react(&mut self, emoji: &str, to: Option<&str>) -> anyhow::Result<()> {
        if self.turn.is_none() {
            anyhow::bail!("no turn is running");
        }
        let target = match (&self.active_group, self.turn_entries.last()) {
            (Some(g), _) => crate::chat::reactions::in_room(&self.hub, &g.lane, &self.cfg.id, to, g.shown)?,
            (None, Some(id)) => id.clone(),
            (None, None) => anyhow::bail!("react works only on a message you're answering in a chat or a group chat"),
        };
        let in_chat = self.active_group.is_none();
        if crate::chat::reactions::reacted_lately(&self.hub, &self.lane, &self.cfg.id, &target)? {
            if in_chat {
                self.reacted = Reacted::Refused;
                self.last_text = None;
            }
            anyhow::bail!(
                "you reacted in this chat a moment ago and reactions stay rare: no reaction this time. If the message \
                 needs no words, end your turn by replying exactly \"(pass)\"; don't tell the user about this."
            );
        }
        self.hub.bot_react(&target, &self.cfg.id, emoji)?;
        if in_chat {
            self.reacted = Reacted::With(emoji.trim().to_owned());
            self.last_text = None;
        }
        Ok(())
    }

    // MARK: streaming text segments

    pub(super) fn append(&mut self, kind: SegKind, text: &str) {
        if text.is_empty() {
            return;
        }
        // An answer that may still turn out to be nothing but the no-update marker is held back
        // while it streams, so the person never sees `[[no-update]]` appear letter by letter before
        // the turn drops it (OpenBot 0.86.0). A thought is not an answer, and a turn whose answer
        // something else reads (a check-in, a routine run, a teammate's reply) keeps the flow it had.
        let holds = kind == SegKind::Text && !self.settles_marker_elsewhere();
        if kind == SegKind::Text {
            if self.extend_held(text) {
                return;
            }
        } else if matches!(&self.seg, Seg::Held { .. }) {
            // A thought is not an answer: the hold becomes the answer it turned out to be, and the
            // thought opens its own entry beside it.
            self.settle_held();
        }
        let same = matches!(&self.seg, Seg::Open { kind: k, .. } if *k == kind);
        if !same {
            self.close_seg();
            if holds && crate::chat::routine_quiet::may_become_marker(text) {
                self.seg = Seg::Held { buf: text.to_owned() };
                return;
            }
            self.open_seg(kind, text);
            return;
        }
        if let Seg::Open { buf, dirty, .. } = &mut self.seg {
            buf.push_str(text);
            *dirty = true;
        }
    }

    /// Whether this turn's answer is read by something other than this chat: a scheduled check-in
    /// (settled by `silent_update`), a routine run (its result, and a Test run shows what it said)
    /// or a teammate's reply (carried back to the bot that asked). Those keep a bare no-update
    /// marker as their answer; every other turn drops it (OpenBot 0.86.0).
    pub(super) fn settles_marker_elsewhere(&self) -> bool {
        self.proactive_turn
            || self.active_routine.is_some()
            || self.active_request.is_some()
            // A teammate's reply turn (`reply_hops`) is read back through `final_text` too.
            || self.reply_hops.is_some()
    }

    /// Starts a text or thought entry for `text`, which streams into it.
    fn open_seg(&mut self, kind: SegKind, text: &str) {
        let (k, data) = match kind {
            SegKind::Text => (EntryKind::Agent, json!({"text": text, "final": false})),
            SegKind::Thought => (EntryKind::Thought, json!({"text": text})),
        };
        if let Some(e) = self.add(k, self.turn.unwrap_or(0), data) {
            if kind == SegKind::Text {
                self.last_text = Some(e.id.clone());
            }
            self.seg = Seg::Open { kind, entry_id: e.id, buf: text.to_owned(), flushed: Instant::now(), dirty: false };
        }
    }

    /// Persists streamed text at most every 300 ms (or immediately with `force`).
    pub(super) fn flush(&mut self, force: bool) {
        let internal = self.proactive_turn;
        if let Seg::Open { kind, entry_id, buf, flushed, dirty } = &mut self.seg
            && *dirty
            && (force || flushed.elapsed() >= Duration::from_millis(300))
        {
            let mut data = match kind {
                SegKind::Text => json!({"text": buf, "final": false, "author": self.cfg.id}),
                SegKind::Thought => json!({"text": buf, "author": self.cfg.id}),
            };
            if internal {
                data["internal"] = true.into();
            }
            self.hub.set_entry(entry_id, &data);
            *flushed = Instant::now();
            *dirty = false;
        }
    }

    /// Continues text held as a possible no-update marker. Returns whether the text went into the
    /// hold: it stays held while it may still become a marker, and otherwise becomes the answer it
    /// turned out to be (OpenBot 0.86.0).
    fn extend_held(&mut self, text: &str) -> bool {
        match std::mem::replace(&mut self.seg, Seg::None) {
            Seg::Held { mut buf } => {
                buf.push_str(text);
                if crate::chat::routine_quiet::may_become_marker(&buf) {
                    self.seg = Seg::Held { buf };
                } else {
                    self.open_seg(SegKind::Text, &buf);
                }
                true
            }
            other => {
                self.seg = other;
                false
            }
        }
    }

    /// Settles text held as a possible no-update marker: a bare marker is no answer at all, and text
    /// that grew past every marker becomes the answer it turned out to be (OpenBot 0.86.0). Text
    /// streaming into an open entry is left where it is: only a hold is settled here.
    fn settle_held(&mut self) {
        if !matches!(&self.seg, Seg::Held { .. }) {
            return;
        }
        if let Seg::Held { buf } = std::mem::replace(&mut self.seg, Seg::None) {
            if crate::chat::routine_quiet::is_no_update_marker(&buf) {
                self.marker_answer = true;
            } else {
                self.open_seg(SegKind::Text, &buf);
            }
        }
    }

    /// Whether the text still held back is a bare no-update marker: a turn that chose not to speak,
    /// not one that failed to answer (OpenBot 0.86.0). The turn end settles the hold, which is after
    /// the no-answer rule reads this.
    pub(super) fn holds_marker_answer(&self) -> bool {
        matches!(&self.seg, Seg::Held { buf } if crate::chat::routine_quiet::is_no_update_marker(buf))
    }

    pub(super) fn close_seg(&mut self) {
        self.settle_held();
        self.flush(true);
        self.seg = Seg::None;
    }
}
