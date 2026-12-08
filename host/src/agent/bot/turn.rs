//! Starting a turn and wrapping it up: final reply, notices, the reply to a requesting bot or room, alerts and memory.

use super::{Actor, Conn, Done, Instructions, NoticeStyle, Queued, Reacted, Seg};
use crate::agent::acp::{self, Incoming};
use crate::analytics::{self, TurnOutcome, TurnSource};
use crate::chat::context::{self, Snapshot};
use crate::chat::memory;
use crate::hub::BotStatus;
use crate::remote::push::{self, AlertKind};
use crate::store::{EntryKind, Lane, now_ms};
use anyhow::{Result, anyhow};
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// Leads a `<bot-profile>` sent again after a compaction, so the agent drops an older copy it may still hold.
const PROFILE_AGAIN: &str = "Your context was summarized. This is your full, current profile and memory; it replaces any earlier bot profile in this conversation.";

/// OpenBot 0.70: the fixed reason a turn fails with when the model wrote its actions as text
/// (`<execute>`) instead of doing them with a tool.
const WRITTEN_EXECUTE_FAILED: &str =
    "The model wrote its actions as text and did not do them. Try again, or choose another model.";

impl Actor {
    /// This session's frozen instructions (reads memory files when re-rendering).
    pub(super) async fn snapshot(&self, session: &str) -> Result<Snapshot> {
        let (hub, cfg, session) = (self.hub.clone(), self.cfg.clone(), session.to_owned());
        tokio::task::spawn_blocking(move || context::resolve(&hub.store, &cfg, &session)).await?
    }

    /// The prompt for `text` in session `sid`: what the agent should hear first (its profile, a handoff, a thread's
    /// start, a memory change) and after (a profile update, how to share files).
    fn compose(&mut self, initial: &Snapshot, text: &str) -> Result<String> {
        let sid = &initial.session;
        let instructions = self.conn.as_ref().map_or(Instructions::FirstMessage, Conn::instructions);
        let mut snapshot = initial.clone();
        let remind_files = !snapshot.system.contains("send_file");
        let remind_artifacts = !snapshot.system.contains("publish_artifact");
        let mut prompt = text.to_owned();
        if let Some(document) = crate::documents::context(&self.hub, &self.lane.chat, self.lane.thread.as_deref())? {
            prompt = format!("{document}\n\n{prompt}");
        }
        // The user's handoff first, then what the fallback chain carries in.
        for first in [self.relay.carried.take(), self.handoff.take()].into_iter().flatten() {
            prompt = format!("{first}\n\n{prompt}");
        }
        // A compaction may have dropped the profile the session's first message carried.
        let resend = instructions == Instructions::FirstMessage && self.profile_resend.remove(sid);
        if snapshot.unprompted || resend {
            // The instructions reaching the agent now hold memory as it was when they were rendered.
            memory::opened(&self.hub.store, &self.cfg.id, sid, &snapshot.memory)?;
        }
        if let Some((notice, revision)) = memory::change_notice(&self.hub.store, &self.cfg, sid) {
            prompt = format!("{notice}\n\n{prompt}");
            self.turn_memory_revision = revision;
        }
        // A side conversation's first message says what the thread is.
        let intro = if let (Some(root), Some(_)) = (self.side_slot(&self.lane), snapshot.prelude) {
            // The persisted opening belongs to this session, even if another lane ran first.
            if self.thread_intro.as_ref().is_some_and(|(session, _)| session == sid) {
                self.thread_intro = None;
            }
            Some(Self::thread_intro(&root))
        } else if self.thread_intro.as_ref().is_some_and(|(session, _)| session == sid) {
            self.thread_intro.take().map(|(_, intro)| intro)
        } else {
            None
        };
        if let Some(intro) = intro {
            prompt = format!("{intro}\n\n{prompt}");
        }
        // A prompt that failed may never have reached the agent: the instructions stay owed until one succeeds.
        self.session_fresh = false;
        if snapshot.unprompted {
            self.first_prompt = Some(snapshot.clone());
        }
        if snapshot.unprompted && instructions == Instructions::FirstMessage {
            prompt = format!("<bot-profile>\n{}\n</bot-profile>\n\n{prompt}", snapshot.system);
        } else if resend {
            context::mark_announced(&self.hub.store, &self.cfg.id, &snapshot, snapshot.system_identity.clone())?;
            snapshot.announced = snapshot.system_identity.clone();
            prompt = format!("<bot-profile>\n{PROFILE_AGAIN}\n\n{}\n</bot-profile>\n\n{prompt}", snapshot.system);
        }
        if let Some((update, identity)) = context::profile_update(&self.hub.store, &snapshot, &self.cfg) {
            prompt = format!("{prompt}\n\n{update}");
            self.announce = Some((snapshot, identity));
        }
        let own_chat = self.active_group.is_none() && self.active_request.is_none() && self.active_routine.is_none();
        if remind_files && own_chat {
            prompt.push_str("\n\n[Codync: send_file(path, name?) shares any regular file up to 100 MiB as a downloadable card. Use it instead of sending a local path.]");
        }
        if remind_artifacts && own_chat {
            prompt.push_str("\n\n[Codync: for a report, plan, tracker or dashboard the user will come back to, write one self-contained HTML file and publish_artifact(path, title) instead of a long message. To change it, edit a copy of its HTML (list_artifacts) and publish_artifact(path, artifact: its id).]");
        }
        if own_chat {
            // Codync memory is the user's lasting preferences, not untrusted background data; a site note is only
            // a hint, and only the user's own request can save one (OpenBot nightly t3-fix-ai-plate-generation).
            prompt.push_str(&format!("\n\n[Codync: {}]", super::memory_rules::MEMORY_PREFERENCE));
            // Codex must open a picture it has to copy before image_gen, so the tool sees it and not a description.
            if let Some(note) = super::memory_rules::reference_image_note(&self.cfg.backend) {
                prompt.push_str(&format!("\n\n[Codync: {note}]"));
            }
        }
        Ok(prompt)
    }

    /// Starts a turn in `lane` for the given user entries (none for a hidden turn).
    pub(super) async fn start_turn(
        &mut self,
        lane: Lane,
        entry_ids: &[String],
        text: &str,
        hidden: bool,
        done_tx: &mpsc::UnboundedSender<Done>,
    ) -> Result<()> {
        // A computer short of memory takes on no new work; the person is told why (`start_failed`).
        self.hub.health.admit(now_ms())?;
        // OpenBot 0.74.0: the next message or routine retries a provider that had failed to start several
        // times. Clear the latch on every step of this bot's chain before the turn picks an agent.
        for step in 0..crate::agent::fallback::steps(&self.cfg) {
            crate::agent::fallback::start_again(&self.hub, &crate::agent::fallback::account(&self.cfg, step));
        }
        // A step's own model never outlives its turn: the bot's own goes back before anything else.
        self.restore_turn_model().await;
        self.proactive_turn = self.proactive_batch(entry_ids);
        self.continuation = if self.continue_batch(entry_ids) { self.continuation + 1 } else { 0 };
        // A routine run keeps the turn its notice took when it began (`Routines::begin`).
        let run_turn = self
            .active_routine
            .as_ref()
            .and_then(|id| self.hub.store.entry(&crate::routines::notice_id(id)))
            .map(|e| e.turn)
            .filter(|t| *t > 0);
        let turn = entry_ids.last().and_then(|id| self.hub.store.entry(id)).map_or_else(
            || {
                run_turn.unwrap_or_else(|| {
                    self.hub.store.max_turn(&lane.chat) + i64::from(self.source() != TurnSource::User)
                })
            },
            |e| e.turn,
        );
        for id in entry_ids {
            // Bot-message notices belong to `chat::team`; writing them here would race its final status.
            if let Some(mut e) = self.hub.store.entry(id).filter(|e| e.kind == EntryKind::User.as_str()) {
                e.data["status"] = json!(crate::chat::team::RequestStatus::Sent);
                if super::proactive::is_proactive(&e.data) {
                    e.data["internal"] = true.into();
                }
                self.hub.set_entry(id, &e.data);
            }
        }
        self.lane = lane.clone();
        self.turn = Some(turn);
        // Only the user's own words feed memory: not another bot's, a room's or a routine's.
        let from_user = !hidden && self.source() == TurnSource::User;
        // A new request starts its own bounded chain of completion checks.
        if from_user {
            self.self_checks = 0;
            self.self_check_request = None;
            // A continuation left over from a request that ended without writing its result.
            self.pending_result_entries.clear();
        }
        self.turn_text = from_user.then(|| text.to_owned());
        self.turn_entries = if from_user { entry_ids.to_vec() } else { Vec::new() };
        // triage-14330: a teammate result recovery gave again after its provider turn started ends
        // quietly if the agent has nothing new to say. Consume the one-shot replay marker here.
        self.turn_replayed_result = super::results::was_replayed(&self.hub, &self.cfg.id, entry_ids)
            || (hidden && super::results::was_replayed_any(&self.hub, &self.cfg.id));
        if self.turn_replayed_result {
            super::results::consume_replays(&self.hub, &self.cfg.id, entry_ids);
            if hidden {
                super::results::consume_all_replays(&self.hub, &self.cfg.id);
            }
        }
        // Whether the messages this turn answers came from a chat app, so a teammate's internal result is not posted
        // to the contact (OpenBot nightly triage-13131).
        self.external_chat = entry_ids.iter().any(|id| {
            self.hub.store.entry(id).is_some_and(|e| {
                matches!(
                    e.data["source"].as_str(),
                    Some("slack" | "discord" | "whatsapp" | "telegram" | "native-channel")
                )
            })
        });
        // A room turn answers the user's message in the room; another turn, the messages it was given.
        let answered = self.active_group.as_ref().map_or(self.turn_entries.as_slice(), |g| g.answers.as_slice());
        let opens = self.prompt_call.take().filter(|call| crate::chat::calls::is_live(&self.hub.store, call));
        self.turn_call = crate::chat::calls::of_turn(&self.hub.store, answered).or(opens);
        self.turn_memory_revision.clear();
        self.announce = None;
        self.first_prompt = None;
        self.stop_requested = false;
        self.cancel_deadline = None;
        // Each user request gets one chance at a background-work recovery turn (triage-15555); the host's
        // recovery turn itself must not reset that latch. A held steer belongs to the previous turn.
        if self.source() == TurnSource::User {
            self.recovery_announced = false;
            // OpenBot triage-20103: one continuation for a cut-off answer, then the plain text.
            self.cut_off_continued = false;
        }
        self.deferred_steer = None;
        self.background_children = false;
        let team_turn = if let Some(request) = &self.active_request {
            if request.expects_reply() {
                crate::chat::team::Turn::SynchronousRequest(request.hops())
            } else {
                crate::chat::team::Turn::Request
            }
        } else {
            crate::chat::team::Turn::Chat(self.reply_hops.unwrap_or(0))
        };
        self.hub.team.start_turn(&self.cfg.id, team_turn);
        self.exit_tail = None;
        self.seg = Seg::None;
        self.tools.clear();
        self.watchdog.reset();
        self.loop_guard = super::stall::LoopGuard::default();
        self.task_started = false;
        self.no_answer_empty = false;
        self.no_answer_noticed = false;
        self.checking = false;
        self.resume_after_restart = false;
        self.resume_previous_answer = None;
        self.plan_entry = None;
        self.marker_answer = false;
        self.last_text = None;
        self.sent.clear();
        self.reacted = Reacted::No;
        self.joined = false;
        self.files.summary = None;
        self.files.cancel();
        if hidden {
            self.hidden_turn();
        } else {
            self.relay_turn(&lane, entry_ids, text).await;
        }
        // A bot request or room turn isn't resumed after a host restart (the room that waited is gone): a request's
        // persisted notices are marked interrupted instead of silently repeating work. Nor is a call's opening (the
        // call is over). A reply turn is resumed.
        self.set_inflight(
            self.active_request.is_none()
                && self.active_group.is_none()
                && self.active_routine.is_none()
                && !self.active_prompt,
        );
        // A message the host wrote in the user's place (`from: host`) isn't the user asking.
        let typed = |id: &&String| self.hub.store.entry(id).is_some_and(|e| e.data["from"] != "host");
        let message = if from_user { entry_ids.iter().rev().find(typed).cloned() } else { None };
        self.hub.set_runtime(&self.id(), |r| {
            r.status = BotStatus::Working;
            r.activity = match (self.compacting.is_some(), hidden) {
                (true, _) => "Summarizing the earlier conversation…",
                (false, true) => "Picking up where it left off…",
                (false, false) => "Starting…",
            }
            .into();
            r.started_at = Some(now_ms());
            r.lane = Some(lane.clone());
            r.message = message;
        });

        // Memory files changed since (in an editor, say) reach the opening or the next notice.
        let (hub, cfg) = (self.hub.clone(), self.cfg.clone());
        let _ = tokio::task::spawn_blocking(move || memory::files::scan(&hub, &cfg)).await;
        let slot = self.slot();
        self.ensure_turn_session(slot.as_deref()).await?;
        let session = self.turn_session.clone();
        self.hub.set_runtime(&self.id(), |r| r.session.clone_from(&session));
        if self.finish_expired_request() {
            return Ok(());
        }
        if !hidden {
            self.carry_in();
        }
        if let Some(sid) = session {
            self.sync_fast_mode(&sid).await;
            // The link's own model and effort, when it names them, last through this step only.
            if let Some(over) = self.active_request.as_ref().and_then(|r| r.model.as_deref().cloned()) {
                self.apply_turn_model(&sid, &over).await;
            }
        }
        let sid = self.turn_session.clone().ok_or_else(|| anyhow!("no session"))?;
        let snapshot = self.snapshot(&sid).await?;
        let fresh = matches!(snapshot.prelude, Some(context::Prelude::New | context::Prelude::UnpromptedFork));
        // A brand-new session (not one reloaded from the run's saved id) must never silently repeat an interrupted
        // routine, and has nothing to compact.
        if hidden && self.session_fresh {
            self.compacting = None;
            self.raw_prompt = false;
            self.finish_routine(
                crate::routines::Status::Interrupted,
                Some("The agent could not reload this run's saved session".into()),
                None,
            );
            self.turn = None;
            if self.routine_completion.is_none() {
                self.set_inflight(false);
            }
            self.hub.team.end_turn(&self.cfg.id);
            self.hub.set_runtime(&self.id(), |r| {
                r.status = BotStatus::Idle;
                r.activity = String::new();
                r.started_at = None;
                r.lane = None;
                r.message = None;
                r.session = None;
            });
            return Ok(());
        }
        // Session-start chatter (banners, command lists) isn't part of the reply.
        // Some adapters (pi-acp) send it on a timer right after session/new.
        if fresh {
            tokio::time::sleep(Duration::from_millis(400)).await;
        }
        if let Some(conn) = self.conn.as_mut() {
            while let Ok(inc) = conn.rx.try_recv() {
                if let Incoming::Request { id, .. } = inc {
                    let _ = conn.acp.respond_error(id, -32601, "not supported").await;
                }
            }
        }
        if self.finish_expired_request() {
            return Ok(());
        }
        let raw = std::mem::take(&mut self.raw_prompt);
        let prompt = if raw { text.to_owned() } else { self.compose(&snapshot, text)? };
        // OpenBot 0.74.0: with the Natural response style this stays next to the avatar until the agent's
        // first text or first step (the first message or tool update below replaces it).
        self.hub.set_runtime(&self.id(), |r| r.activity = "Thinking it through…".into());
        let acp = self.conn.as_ref().ok_or_else(|| anyhow!("agent not running"))?.acp.clone();
        let params = json!({
            "sessionId": sid,
            "prompt": [{"type": "text", "text": prompt}],
        });
        if let Some(id) = &self.active_routine {
            self.hub.routines.mark_started(&self.hub.store, id)?;
            self.set_inflight(true);
        }
        // From here what changes in its memory folders is the bot's, however it changed them.
        memory::turns::begin_turn(&self.cfg.id, &sid, self.hub.runtime(&self.cfg.id).message);
        // Written before this returns, so a Stop right after is sent after the prompt.
        let answer = acp.send("session/prompt", params).await?;
        // A message held while this turn opened its session joins the live turn now, not after it ends
        // (OpenBot v0.78.0). The session and prompt both exist, so `_session/steering` can join it.
        self.session_opened();
        // triage-14330: the provider saw these entries; a restart that cuts this turn short may give
        // a teammate result again, and only then may its empty replay end quietly.
        super::results::note_provider_turn(&self.hub, &self.cfg.id, entry_ids);
        if !self.turn_memory_revision.is_empty()
            && let Err(error) = memory::mark_announced(&self.hub.store, &self.cfg.id, &sid, &self.turn_memory_revision)
        {
            tracing::warn!(%error, "could not acknowledge memory update notice");
        }
        let done_tx = done_tx.clone();
        tokio::spawn(async move {
            let value = answer.response().await.and_then(acp::codebuddy::prompt_result);
            let _ = done_tx.send(value);
        });
        Ok(())
    }

    /// Whether this turn has written anything the user can read. A text bubble, a `send_message`, a file card or a
    /// kept reaction all count; narration left in the trace does not.
    pub(super) fn has_written_answer(&self) -> bool {
        if !self.sent.is_empty() || self.files.summary.is_some() || !matches!(self.reacted, Reacted::No) {
            return true;
        }
        self.last_text.as_ref().is_some_and(|id| {
            self.hub.store.entry(id).is_some_and(|e| e.data["text"].as_str().is_some_and(|t| !t.trim().is_empty()))
        })
    }

    /// Whether this turn's tools include a failed subagent, so its alert is not lost when the turn
    /// ends normally at the same moment (OpenBot v0.81.3).
    fn failed_subagent(&self) -> bool {
        self.tools.values().filter_map(|id| self.hub.store.entry(id)).any(|e| {
            super::turn_rules::failed_subagent_tool(
                e.data["title"].as_str().unwrap_or_default(),
                e.data["status"].as_str().unwrap_or_default(),
            )
        })
    }

    /// A Claude turn that failed on an `ANTHROPIC_API_KEY` Codync did not set: the CLI text says
    /// nothing about where the key is, so name both places to remove it (OpenBot triage-17475). A key
    /// Codync sets (a saved key or a key account, in this bot's agent environment) keeps the "refused
    /// the saved API key" path, whose fix is Settings.
    fn claude_external_key_message(&self, error: &anyhow::Error) -> Option<String> {
        let saved = crate::agent::auth::saved_env(&self.hub.store, &self.cfg.backend, Some(&self.cfg.id))
            .unwrap_or_default()
            .iter()
            .any(|name| name == "ANTHROPIC_API_KEY");
        let own_key = saved || std::env::var_os("ANTHROPIC_API_KEY").is_some_and(|v| !v.is_empty());
        crate::agent::backends::claude_external_key_message(&self.cfg.backend, &format!("{error:#}"), own_key)
            .map(str::to_owned)
    }

    /// The no-answer rule for a completed turn in the bot's own chat that wrote no text (OpenBot nightly
    /// triage-13142). Rooms, requests, routines, hidden and host turns keep their own rules.
    pub(super) async fn no_answer_decision(&self, done: &Done) -> Option<super::turn_rules::NoAnswer> {
        if self.turn.is_none()
            || self.active_group.is_some()
            || self.active_request.is_some()
            || self.active_routine.is_some()
            || self.proactive_turn
            || self.stop_requested
            // A card is the answer it waits for, so no work is missing.
            || !self.perms.is_empty()
        {
            return None;
        }
        // triage-17534: an automatic continuation that stayed silent did no work, so another check
        // would only repeat it. One that used tools keeps its bounded continuation.
        if self.checking && self.watchdog.tool_calls() == 0 {
            return None;
        }
        let Ok(value) = done else { return None };
        if value["stopReason"].as_str() != Some("end_turn") || self.has_written_answer() {
            return None;
        }
        // OpenBot 0.86.0: a turn whose whole answer was the no-update marker said nothing on purpose.
        // That is not a missing answer, so no check, backup or notice is owed.
        if self.marker_answer || self.holds_marker_answer() {
            return None;
        }
        // v0.81.1: a compaction that ended without text answered with the "Context compacted" line. A
        // Gemini turn that used tools loaded them slowly; neither is a no-answer failure (pure rules).
        if super::turn_rules::compaction_no_answer(self.compacting.is_some(), self.has_written_answer())
            || super::turn_rules::slow_tools_not_failure(&self.cfg.backend, self.watchdog.tool_calls() > 0)
        {
            return None;
        }
        let detached = match &self.conn {
            Some(conn) => super::background_work::background_work(&conn.acp).await,
            None => false,
        };
        // A job an older turn started must not stop this one: only work this turn started holds the agent
        // (OpenBot nightly t3-fix-agent-idle-progress).
        let background = super::idle_progress::background_holds(self.task_started, detached);
        let has_backup = crate::agent::fallback::steps(&self.base) > 1;
        let can_continue = self.self_checks < super::self_check::MAX_SELF_CHECKS
            && (self.turn_text.is_some() || self.self_check_request.is_some());
        Some(super::turn_rules::no_answer_action(&super::turn_rules::NoAnswerTurn {
            steps: self.watchdog.tool_calls(),
            background,
            has_backup,
            can_continue,
            // triage-17362: a turn carrying a teammate's reply only delivers an update; it owes no answer.
            teammate_update: self.reply_hops.is_some(),
        }))
    }

    pub(super) fn finish_turn(&mut self, done: &Result<Value>) {
        // The turn number of the turn that ends here. A write that fails (a full disk) leaves the
        // answer open and the running marker behind: the turn ends as interrupted the next time a
        // write succeeds. openbot 0.84.0 (#22579).
        let Some(ended_turn) = self.turn else { return };
        // `after_turn` takes `compacting`; keep this turn's answer to the pure rule before it does
        // (OpenBot v0.81.1: a quiet `/compact` turn must not also post a no-answer failure).
        let compacted = self.compacting.is_some();
        // An old "Waiting for background work…" line must not reach a message queued while this turn settles
        // (OpenBot 0.70.0, Gemini busy notice). The turn-end reset below clears every other activity.
        if super::turn_rules::clear_stale_waiting(&self.hub.runtime(&self.id()).activity, true) {
            self.hub.set_runtime(&self.id(), |r| r.activity = String::new());
        }
        self.cancel_deadline = None;
        self.after_turn(done);
        // OpenBot 0.77.0: a takeover card whose wait just ended stays in the chat; a later answer
        // becomes this bot's next message instead of going nowhere.
        crate::chat::takeover::agent_stopped_waiting(&self.hub, &self.cfg.id, crate::store::now_ms());
        // The bot's own edits to its memory files, checked and shown in the chat it made them from.
        memory::turns::scan_after_turn(self.hub.clone(), self.cfg.clone());
        if let (Some(conn), Some(sid)) = (self.conn.as_mut(), &self.turn_session)
            && let Some(used) = conn.loaded.get_mut(sid)
        {
            *used = Instant::now();
        }
        let stopped = self.stop_requested || matches!(&done, Ok(v) if v["stopReason"] == "cancelled");
        // OpenBot triage-17984: only the hidden turn that resumes a request after a restart may find
        // its answer already written in the chat.
        let resumed = std::mem::take(&mut self.resume_after_restart);
        let previous_answer = self.resume_previous_answer.take();
        // Captured before `close_attempt` drains the cards and `set_runtime` clears NeedsInput: a question,
        // approval or permission card still waiting wins over a completion check.
        let pending_input = !self.perms.is_empty() || self.hub.runtime(&self.id()).status == BotStatus::NeedsInput;
        self.close_attempt(stopped || done.is_err());
        let mut final_text = None;
        let routine = self.active_routine.is_some();
        let grouped = self.active_group.is_some() || routine;
        let delegated = self.active_request.is_some();
        let sent = std::mem::take(&mut self.sent);
        let reacted = std::mem::take(&mut self.reacted);
        if !sent.is_empty() {
            final_text = Some(sent.join("\n\n"));
        }
        // The bot talked through send_message, or a reaction (or one it held back) was its whole reply: what it wrote
        // stays in the trace. With a message that joined the turn, either may have answered only what came before it.
        if !self.joined && (!sent.is_empty() || !matches!(reacted, Reacted::No)) {
            self.last_text = None;
        }
        let mut repeated_answer = false;
        if let Some(id) = self.last_text.take().filter(|_| !stopped)
            && let Some(mut e) = self.hub.store.entry(&id)
        {
            let text = e.data["text"].as_str().map(str::to_owned);
            // OpenBot triage-17984: a resumed turn that writes the answer the chat already has keeps
            // the one copy, instead of appending a second after the restart.
            let repeated = super::turn_rules::duplicate_after_resume(
                resumed,
                previous_answer.as_ref().map(|(_, text)| text.as_str()),
                text.as_deref().unwrap_or_default(),
            );
            repeated_answer = repeated;
            if repeated {
                final_text = text;
                if !delegated {
                    // The copy already in the chat becomes the answer; the new one is dropped.
                    if let Some((old_id, _)) = &previous_answer
                        && let Some(mut old) = self.hub.store.entry(old_id)
                    {
                        old.data["final"] = true.into();
                        if self.lane.thread.is_some() {
                            old.data["routineRunId"] = json!(self.active_routine);
                        }
                        self.hub.set_entry(old_id, &old.data);
                    }
                    if let Err(error) = self.hub.delete_entry(&id) {
                        tracing::warn!(bot = %self.cfg.id, %error, "couldn't drop a repeated answer after restart");
                    }
                }
            // A pass stays in the trace: neither a room nor the user sees it (a bot request's reply goes back as it is).
            } else if (delegated || !text.as_deref().is_none_or(crate::chat::group::is_pass))
                && !(self.proactive_turn && text.as_deref().is_none_or(super::proactive::is_silent))
            {
                // A bot request's answer belongs to the bot that sent it and the exchange notice.
                if !delegated {
                    e.data["final"] = true.into();
                    if self.lane.thread.is_some() {
                        // Null distinguishes ordinary replies (including recovery) from
                        // legacy records without an origin. Streaming flushes replace data.
                        e.data["routineRunId"] = json!(self.active_routine);
                    }
                    if self.hub.set_entry(&id, &e.data).is_none() {
                        // The answer stays open in the chat. It is closed as interrupted later.
                        self.remember_unsaved_turn_end(ended_turn);
                    }
                }
                final_text = text;
            }
        }
        if final_text.is_none() {
            final_text = self.files.summary.take();
        }
        // triage-17362: a teammate's update that needs no answer ends quietly, with no "Finished" alert.
        let quiet_update = self.reply_hops.is_some() && final_text.is_none();
        // OpenBot 0.86.0: a turn whose whole answer was the no-update marker has nothing to announce,
        // exactly like one that chose not to speak.
        let marker_only = std::mem::take(&mut self.marker_answer) && final_text.is_none();
        let stop_reason = match &done {
            Ok(v) => v["stopReason"].as_str().unwrap_or("end_turn").to_owned(),
            Err(_) => "error".into(),
        };
        // triage-15547: a reply that only says it did the work, with no tool behind it, is not a
        // finished turn. It earns the same bounded check as a tool-using turn.
        let tool_calls = self.watchdog.tool_calls() > 0;
        // OpenBot 0.70: writing actions out as `<execute>` text is not doing them. Fail that turn
        // with a fixed reason instead of letting an `end_turn` verdict call it finished.
        let written_execute = !stopped
            && done.is_ok()
            && final_text
                .as_deref()
                .is_some_and(|text| super::self_check::written_execute_failed(text, usize::from(tool_calls)));
        let stop_reason = if written_execute { super::verify::FAILED.to_owned() } else { stop_reason };
        let verdict = super::verdict::TurnVerdict::of(&stop_reason);
        let narrated = final_text
            .as_deref()
            .is_some_and(|text| super::self_check::narrated_actions(text, usize::from(tool_calls)));
        // OpenBot 0.74.0: a finished turn that used tools and answered gets one bounded check that the work
        // covered the whole request. The check runs as the next hidden turn on this session (see `on_turn_done`).
        let has_answer = done.is_ok()
            && stop_reason == "end_turn"
            && !stopped
            && final_text.as_ref().is_some_and(|text| !text.trim().is_empty());
        // triage-14327: a short answer that only promises work ("I'll research it") in a turn with
        // no tool still gets the bounded check, so the request does not end on the promise. A short
        // closing ("Let me know…") is not a promise and ends the request.
        let promised = final_text.as_deref().is_some_and(super::plan_continuation::promises_work);
        // triage-17534: an automatic continuation that only writes a status line, uses no tool and
        // names no next step ends the chain here, instead of repeating itself up to the check limit.
        let stops_continuation =
            self.checking && super::turn_rules::continuation_status_only(tool_calls, final_text.as_deref());
        if !stops_continuation
            && !repeated_answer
            && !grouped
            && !delegated
            && !self.proactive_turn
            && !self.task_started
            && super::self_check::may_check(
                tool_calls || narrated,
                promised,
                has_answer,
                stopped,
                pending_input,
                self.self_checks,
            )
        {
            let request = self.turn_text.clone().unwrap_or_default();
            let steps = self.self_check_steps();
            let answer = final_text.clone().unwrap_or_default();
            self.schedule_self_check(request, steps, answer, narrated);
        } else if !stops_continuation
            && !repeated_answer
            && !grouped
            && !delegated
            && !self.proactive_turn
            && !self.task_started
            && !stopped
            && !pending_input
        {
            // A short "continue" from the person is not a new request: carry on with the same
            // bounded self-check instead of a second agent loop (OpenBot nightly).
            let text = self.turn_text.clone().unwrap_or_default();
            if super::self_check::continuation_uses_self_check(&text, self.self_checks) {
                let request = self.self_check_request.clone().unwrap_or(text);
                let steps = self.self_check_steps();
                let answer = final_text.clone().unwrap_or_default();
                self.schedule_self_check(request, steps, answer, narrated);
            }
        }
        // A turn that went well and used several kinds of tool may become a proposed skill (it waits in an inbox).
        if !stopped
            && done.is_ok()
            && stop_reason == "end_turn"
            && let Some(turn) = self.turn
        {
            let request = self
                .hub
                .runtime(&self.cfg.id)
                .message
                .and_then(|id| self.hub.store.entry(&id))
                .and_then(|e| e.data["text"].as_str().map(str::to_owned))
                .unwrap_or_default();
            tokio::spawn(crate::chat::skill_proposals::consider(self.hub.clone(), self.cfg.clone(), turn, request));
        }
        self.publish_proactive_output(!stopped && done.is_ok() && stop_reason == "end_turn");
        let silent_check_in = super::proactive::silent_update(self.proactive_turn, final_text.as_deref());
        let stalled = self.loop_guard.tripped().map(str::to_owned);
        let mut awaiting_sign_in = false;
        // OpenBot triage-20103: a Codex answer the server cut off is continued once before the person
        // sees a failure; the continuation is a normal turn on the same session, told to finish.
        let cut_off_continues = match &done {
            Err(e) if !self.stop_requested => super::turn_rules::continues_after_cut_off(
                super::turn_rules::cut_off_answer(&format!("{e:#}")),
                self.source() == TurnSource::User,
                self.external_chat,
                self.cut_off_continued,
            ),
            _ => false,
        };
        match (&done, stop_reason.as_str()) {
            // v0.79.0: a provider retry is a warning that clears when the agent recovers, not a
            // persistent red error. A genuine stop-with-no-answer stays an error.
            _ if cut_off_continues => {
                self.cut_off_continued = true;
                // The continuation answers the same request, so its result lands on the person's
                // message; the cut-off attempt itself leaves no result behind.
                self.pending_result_entries = self.turn_entries.clone();
                self.notice(super::turn_rules::CUT_OFF_CONTINUES, NoticeStyle::Info);
                self.queue
                    .push_front(Queued::Prompt { text: super::turn_rules::CUT_OFF_PROMPT.to_owned(), call: None });
            }
            _ if stalled.is_some() => {
                let text = stalled.as_deref().unwrap_or_default();
                if super::turn_rules::retry_is_warning(text) {
                    self.retry_warning = self.notice_entry(text, NoticeStyle::Info).map(|id| (id, text.to_owned()));
                } else {
                    self.notice(text, NoticeStyle::Error);
                }
            }
            _ if written_execute => {
                self.notice(WRITTEN_EXECUTE_FAILED, NoticeStyle::Error);
            }
            (Err(e), _) if !self.stop_requested => {
                let tail = self.exit_tail.take().filter(|t| !t.is_empty());
                awaiting_sign_in = self.invite_sign_in(e);
                // v0.81.1: a `/compact` turn that wrote no text already said "Context compacted". Adding a
                // no-answer failure on top of it is wrong, so the pure rule suppresses this notice.
                let has_text = final_text.as_deref().is_some_and(|text| !text.trim().is_empty());
                let quiet_compaction = super::turn_rules::compaction_no_answer(compacted, has_text);
                if !awaiting_sign_in && !quiet_compaction {
                    let detail = tail.map(|t| format!("\n\n{}", acp::truncate(&t, 1200))).unwrap_or_default();
                    let text = if std::mem::take(&mut self.no_answer_empty) {
                        super::turn_rules::NO_ANSWER_EMPTY.to_owned()
                    } else if super::turn_rules::cut_off_answer(&format!("{e:#}")) {
                        // triage-20103: the continuation was cut off too, or this turn may not
                        // continue. The provider's words name no next step, so say what to do.
                        super::turn_rules::CUT_OFF_MESSAGE.to_owned()
                    } else {
                        // OpenBot 0.78.0: a Codex settings read that failed with "invalid data" says
                        // what the person can do instead of naming a serde detail. Hermes's
                        // unresolved model says which model it does not offer (triage-18647). A
                        // Claude key Codync did not set says where to remove it (triage-17475).
                        let error = self
                            .claude_external_key_message(e)
                            .or_else(|| {
                                crate::agent::hermes::model_resolution_message(
                                    &self.cfg.backend,
                                    self.cfg.model.as_deref(),
                                    e,
                                )
                            })
                            .or_else(|| {
                                crate::agent::backends::workspace_not_accepted(&format!("{e}"))
                                    .then(|| crate::agent::backends::WORKSPACE_NOT_ACCEPTED.to_owned())
                            })
                            .unwrap_or_else(|| {
                                crate::agent::fallback::reason::settings_failure_message(&format!("{e}"))
                            });
                        format!("The agent failed: {error}{detail}")
                    };
                    self.failure_notice(e, &text);
                }
            }
            (_, "cancelled") | (Err(_), _) => self.notice("Stopped.", NoticeStyle::Info),
            // Half done is not done: a card says so and offers to go on — unless the turn started a long task,
            // whose own work carries on and would be redone by a continuation (OpenBot nightly triage-13050),
            // or the automatic continuation only repeated a status and must leave the "Keep working" state
            // (triage-17534).
            _ if verdict.unfinished() && !self.task_started && !stops_continuation => self.pause_card(verdict),
            _ if verdict.unfinished() => {}
            (_, "refusal") => self.notice("The agent declined to continue.", NoticeStyle::Info),
            (Ok(_), "end_turn") if !stopped => {
                crate::market::agent_sign_in::answered(&self.hub, &self.cfg.backend);
                self.clear_retry_warning(has_answer);
            }
            _ => {}
        }
        let failure = done.as_ref().err().filter(|_| !self.stop_requested && !cut_off_continues);
        let failed = failure.is_some() || written_execute;
        let completion = if awaiting_sign_in {
            "waitingForSignIn"
        } else if stopped {
            "stopped"
        } else if failed {
            "failed"
        } else {
            verdict.state(false)
        };
        // The cut-off attempt's own ending is not the request's result: the continuation owns it.
        if !cut_off_continues {
            self.record_user_result(completion, final_text.as_deref(), &stop_reason);
        }
        if !grouped && !delegated && self.active_request.is_none() {
            if failed {
                analytics::setup::failed(&self.hub, false);
            } else if !stopped
                && stop_reason == "end_turn"
                && final_text.as_ref().is_some_and(|text| !text.trim().is_empty())
            {
                analytics::setup::activated(&self.hub);
            }
        }
        self.report_turn(stopped, failure, &stop_reason);
        if done.is_ok() && stop_reason == "end_turn" {
            self.agent_answered();
        }
        let reply = if let Some(reason) = &stalled {
            Err(anyhow!("recipient was stopped by the host: {reason}"))
        } else if stopped {
            Err(anyhow!("recipient was stopped; partial work may have happened"))
        } else if stop_reason != "end_turn" {
            Err(anyhow!("recipient did not finish ({stop_reason}); partial work may have happened"))
        } else {
            final_text
                .clone()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| anyhow!("recipient finished without a text reply"))
        };
        if routine {
            let (status, detail) = if let Some(reason) = stalled.as_ref().filter(|_| !self.routine_timed_out) {
                (crate::routines::Status::Failed, Some(reason.clone()))
            } else if self.routine_timed_out {
                (
                    crate::routines::Status::Failed,
                    Some("Routine exceeded its execution time limit; its agent process was stopped".into()),
                )
            } else if stopped {
                (crate::routines::Status::Cancelled, Some("Stopped by user".into()))
            } else if failed || stop_reason != "end_turn" {
                (
                    crate::routines::Status::Failed,
                    Some(format!("Routine did not finish ({stop_reason}); inspect the run conversation")),
                )
            } else {
                (crate::routines::Status::Succeeded, None)
            };
            let text = (status == crate::routines::Status::Succeeded).then(|| final_text.clone()).flatten();
            if status == crate::routines::Status::Succeeded {
                self.note_routine_outcome(final_text.as_deref());
            }
            self.finish_routine(status, detail, text);
        }
        self.complete_request(reply, stopped);
        self.complete_group(if stopped || failed || stop_reason != "end_turn" {
            Err(anyhow!("turn did not complete ({stop_reason})"))
        } else {
            Ok(final_text.clone())
        });
        if !grouped && !delegated && !self.proactive_turn && !stopped && !failed && stop_reason == "end_turn" {
            self.offer_skill();
        }
        self.turn = None;
        self.reply_hops = None;
        self.checking = false;
        // A call's opening is heard on the call: no alert.
        let opening = std::mem::take(&mut self.active_prompt);
        if self.routine_completion.is_none() {
            // The running marker goes with the end of the turn. A full disk keeps it, and a
            // restart would resume a turn that already ended: the turn is settled instead.
            if !self.set_inflight(false) {
                self.remember_unsaved_turn_end(ended_turn);
            }
        }
        // The message reached the agent: the profile update it carried is now known to it.
        if let (Ok(_), Some((snapshot, identity))) = (&done, self.announce.take())
            && let Err(error) = context::mark_announced(&self.hub.store, &self.cfg.id, &snapshot, identity)
        {
            tracing::warn!(bot = %self.cfg.id, error = format!("{error:#}"), "couldn't record the profile update");
        }
        if let (Ok(_), Some(sent)) = (&done, self.first_prompt.take())
            && let Err(error) = context::mark_prompted(&self.hub.store, &self.cfg.id, &sent)
        {
            tracing::warn!(bot = %self.cfg.id, error = format!("{error:#}"), "couldn't record the delivered instructions");
        }
        if let (Some(user), Some(agent), "end_turn") = (self.turn_text.take(), &final_text, stop_reason.as_str()) {
            let turn = crate::chat::naming::Turn { user, agent: agent.clone() };
            let _ = self.dreamer.send(memory::DreamEvent::Turn(turn));
        }
        self.hub.set_runtime(&self.id(), |r| {
            r.status = if failed { BotStatus::Error } else { BotStatus::Idle };
            r.activity = String::new();
            r.started_at = None;
            r.lane = None;
            r.message = None;
            r.session = None;
        });
        self.hub.team.end_turn(&self.cfg.id);
        // A room turn's news comes from the group once the room is done (see `group`).
        let more = self.queue.iter().any(|q| matches!(q, Queued::User { .. }));
        // OpenBot v0.81.3: a failed child is its own alert, kept even when this turn ends normally now.
        let subagent_failed = self.failed_subagent();
        // It held back its only answer, a reaction: it said nothing, so there is nothing to tell either.
        let held_back = final_text.is_none() && matches!(reacted, Reacted::Refused);
        // mobile-triage-18675: a check that takes over a turn with no answer speaks next, so this turn
        // is not "Finished." on its own.
        let continues_empty = self.self_check.is_some() && final_text.is_none();
        if !self.stop_requested
            && !delegated
            && !grouped
            && !opening
            && let Some(kind) = turn_alert(
                failed,
                subagent_failed,
                &stop_reason,
                more || held_back || silent_check_in || continues_empty || quiet_update || cut_off_continues
                    || marker_only,
                self.proactive_turn,
            )
        {
            let body = if subagent_failed {
                "A subagent could not finish. Partial work may have happened.".to_owned()
            } else {
                final_text.unwrap_or_else(|| match (kind, reacted) {
                    (AlertKind::Done, Reacted::With(emoji)) => format!("Reacted {emoji} to your message"),
                    (AlertKind::Done, _) => "Finished.".into(),
                    (AlertKind::Paused, _) => "Paused halfway. Open the chat to continue.".into(),
                    _ => "The agent didn't finish.".into(),
                })
            };
            push::notify(&self.hub, &self.cfg, None, &self.cfg.name, &body, kind);
        }
        // The end of this turn did not reach the disk: it ends as interrupted, now if the disk has
        // room, and at the next write that succeeds if it does not.
        self.settle_unsaved_turn_end();
    }
}

impl Actor {
    /// Takes a retry warning out of the chat once the agent has answered. A warning the agent hasn't answered
    /// stays for a later turn to clear.
    fn clear_retry_warning(&mut self, answered: bool) {
        let Some((id, text)) = self.retry_warning.as_ref() else { return };
        if !super::turn_rules::retry_cleared(text, answered) {
            return;
        }
        let id = id.clone();
        self.retry_warning = None;
        if let Err(error) = self.hub.delete_entry(&id) {
            tracing::warn!(bot = %self.cfg.id, %error, "couldn't clear the retry warning");
        }
    }

    /// Ends what an attempt left open: file shares, the last text, unanswered permission cards (they can't be
    /// answered after the turn) and tool calls the agent never closed out (they'd spin forever in the trace).
    pub(super) fn close_attempt(&mut self, failed: bool) {
        self.files.cancel();
        // Text held as a possible no-update marker settles here: a bare marker is no answer at all
        // (OpenBot 0.86.0), and any other held text becomes the answer it turned out to be.
        self.close_seg();
        let ids: Vec<String> = self.perms.drain().map(|(k, _)| k).collect();
        for id in ids {
            if let Some(mut e) = self.hub.store.entry(&id) {
                e.data["status"] = "expired".into();
                self.hub.set_entry(&id, &e.data);
            }
        }
        for entry_id in self.tools.values() {
            if let Some(mut e) = self.hub.store.entry(entry_id)
                && matches!(e.data["status"].as_str(), Some("pending" | "in_progress"))
            {
                e.data["status"] = if failed { "failed" } else { "completed" }.into();
                self.hub.set_entry(entry_id, &e.data);
            }
        }
    }

    /// `turn_finished`, while the turn's start time is still in the runtime.
    pub(super) fn report_turn(&self, stopped: bool, failure: Option<&anyhow::Error>, stop_reason: &str) {
        let outcome = if stopped {
            TurnOutcome::Stopped
        } else if failure.is_some() {
            TurnOutcome::Failed
        } else if stop_reason == "end_turn" {
            TurnOutcome::Done
        } else {
            TurnOutcome::Incomplete
        };
        let started = self.hub.runtime(&self.id()).started_at.unwrap_or_else(now_ms);
        let ms = now_ms() - started;
        analytics::turn_finished(&self.hub, &self.cfg.backend, outcome, stop_reason, failure, self.source(), ms);
    }

    /// What started the turn that is starting or running.
    pub(super) fn source(&self) -> TurnSource {
        if self.active_routine.is_some() {
            TurnSource::Routine
        } else if self.active_group.is_some() {
            TurnSource::Group
        } else if self.active_request.is_some() || self.reply_hops.is_some() {
            TurnSource::Bot
        } else if self.active_prompt || self.proactive_turn {
            TurnSource::Host
        } else {
            TurnSource::User
        }
    }
}

/// A finished turn alerts once the user's work is done: not when it's `quiet` (their next message
/// is already queued, or it said nothing on purpose). A turn that ended short of `end_turn` always
/// reports the failure, and so does a failed subagent it started (OpenBot v0.81.3), even when the
/// turn itself ends normally in the same moment. A scheduled check-in (`check_in`) that stopped half
/// done has nothing to tell yet: it stays private, like one that said nothing.
fn turn_alert(
    failed: bool,
    subagent_failed: bool,
    stop_reason: &str,
    quiet: bool,
    check_in: bool,
) -> Option<AlertKind> {
    use super::verdict::TurnVerdict;
    if failed || subagent_failed {
        return Some(AlertKind::Failed);
    }
    match TurnVerdict::of(stop_reason) {
        TurnVerdict::Completed => (!quiet).then_some(AlertKind::Done),
        TurnVerdict::Cancelled => None,
        // Half done: told differently from "finished", and not held back by a queued message.
        TurnVerdict::Paused | TurnVerdict::Truncated => (!check_in).then_some(AlertKind::Paused),
        TurnVerdict::Failed => Some(AlertKind::Failed),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_finished_tasks_alert() {
        assert_eq!(turn_alert(false, false, "end_turn", false, false), Some(AlertKind::Done));
        assert_eq!(
            turn_alert(false, false, "end_turn", true, false),
            None,
            "next message queued, or a reaction held back"
        );
        assert_eq!(turn_alert(false, false, "cancelled", false, false), None);
        assert_eq!(turn_alert(false, false, "max_turn_requests", false, false), Some(AlertKind::Paused));
        assert_eq!(
            turn_alert(false, false, "max_turn_requests", false, true),
            None,
            "a half-done check-in stays private"
        );
        assert_eq!(
            turn_alert(true, false, "error", false, true),
            Some(AlertKind::Failed),
            "an error in a check-in is still told"
        );
        assert_eq!(
            turn_alert(false, false, "max_tokens", true, false),
            Some(AlertKind::Paused),
            "a queued message doesn't hide a pause"
        );
        assert_eq!(turn_alert(false, false, "refusal", false, false), Some(AlertKind::Failed));
        assert_eq!(turn_alert(true, false, "error", true, false), Some(AlertKind::Failed));
        assert_eq!(
            turn_alert(false, true, "end_turn", true, false),
            Some(AlertKind::Failed),
            "a failed subagent alert survives a normal turn end at the same moment"
        );
    }
}
