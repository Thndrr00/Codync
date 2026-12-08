//! Commands from clients and the queue of turns waiting for the bot.

use super::{Actor, CANCEL_GRACE, Cmd, Done, EXIT_RECOVERY_PROMPT, Queued, RESUME_PROMPT, RoutineCompletion};
use crate::agent::acp;
use crate::chat::memory;
use crate::hub::BotStatus;
use crate::market::agent_sign_in;
use crate::store::{Lane, now_ms};
use anyhow::{Result, anyhow, bail};
use serde_json::json;
use std::time::Instant;
use tokio::sync::mpsc;

/// What to do with a message that arrives while a sign-in/password/code card waits in the chat
/// (OpenBot 0.78.0, triage-15776). The card must stay open and answerable, so the person's message
/// joins it and goes out when they answer; a routine's or a teammate's message goes on as before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CardMessage {
    /// Hold it for the card; it is sent when the card is answered.
    Hold,
    /// The card does not concern this message: queue it normally.
    Proceed,
}

pub(super) fn message_during_card(card_open: bool, is_user: bool) -> CardMessage {
    if card_open && is_user { CardMessage::Hold } else { CardMessage::Proceed }
}

/// Whether a configuration change that asks for a restart applies now or only after the running
/// turns end (OpenBot triage-14455). A bot may change its own model mid-turn; applying that change
/// while it works would interrupt the very turn that asked for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DeferredChange {
    Apply,
    Defer,
}

pub(super) fn deferred_change(running: bool, change: bool) -> DeferredChange {
    if running && change { DeferredChange::Defer } else { DeferredChange::Apply }
}

impl Actor {
    pub(super) async fn on_cmd(&mut self, cmd: Cmd, done_tx: &mpsc::UnboundedSender<Done>) -> bool {
        match cmd {
            Cmd::NativeAuthorizationChanged { connection, generation, user } => {
                self.revoke_native_inputs(&connection, generation.as_deref(), user.as_deref()).await;
            }
            Cmd::HermesRuntimeChanged => {
                self.restart_after_turn = true;
                if self.turn.is_none() {
                    self.next_in_queue(done_tx).await;
                }
            }
            Cmd::RefreshTools => {
                self.tools_changed = true;
            }
            Cmd::RestartAgent => {
                if self.turn.is_some() {
                    self.stop_process_after_turn = true;
                } else {
                    self.stop_agent_process().await;
                }
            }
            Cmd::FreeMemory => self.free_memory().await,
            Cmd::KeeperRestarted => self.keeper_restarted().await,
            Cmd::Routine(id) => self.enqueue(Queued::Routine(id), done_tx).await,
            Cmd::Send { lane, entry_id, text } => {
                if self.hub.store.entry(&entry_id).is_some_and(|e| {
                    matches!(
                        e.data["source"].as_str(),
                        Some("slack" | "discord" | "whatsapp" | "telegram" | "native-channel")
                    ) && (e.data["status"] != "queued"
                        || self.queue.iter().any(|q| matches!(q,Queued::User{entry_id:id,..} if id==&entry_id)))
                }) {
                    return true;
                }
                // A message sent while a sign-in/password/code card is open waits with the card, and
                // goes out when it is answered (triage-15776). Steering it now would interrupt the
                // turn that opened the card, and a Stop would close the card the person still needs.
                let data = self.hub.store.entry(&entry_id).map(|e| e.data).unwrap_or_default();
                if message_during_card(self.card_open(&lane), super::steer::from_person(&data)) == CardMessage::Hold
                    && self.hold_for_card(&entry_id, &lane)
                {
                    return true;
                }
                self.enqueue(Queued::User { lane, entry_id, text, queued_at: Instant::now() }, done_tx).await;
            }
            Cmd::EditQueued { entry_id, text, reply } => {
                let _ = reply.send(self.edit_queued(&entry_id, &text));
            }
            Cmd::Steer { entry_id } => self.steer(entry_id).await,
            Cmd::Steered { entry_id, outcome } => self.steer_answered(&entry_id, &outcome, done_tx).await,
            Cmd::Unqueue { entry_id } => self.unqueue(&entry_id),
            Cmd::QueuedMessages { reply } => {
                let ids = self.queue.iter().filter_map(Queued::user_entry_id).map(str::to_owned).collect();
                let _ = reply.send(ids);
            }
            Cmd::CancelQueued { entry_id, reply } => {
                let result = (|| -> Result<bool> {
                    if !self.queue.iter().any(|queued| queued.user_entry_id() == Some(entry_id.as_str()))
                        || self.hub.store.entry(&entry_id).is_none()
                    {
                        return Ok(false);
                    }
                    let mut cancelled = false;
                    // Persist under the emission lock before dropping cached text. A failed write leaves it queued.
                    self.hub.edit_entry(&entry_id, |entry| {
                        if entry.bot_id != self.cfg.id || entry.kind != "user" || entry.data["status"] != "queued" {
                            return Ok(false);
                        }
                        entry.data["status"] = "cancelled".into();
                        cancelled = true;
                        Ok(true)
                    })?;
                    Ok(cancelled && Queued::remove_user(&mut self.queue, &entry_id))
                })();
                let _ = reply.send(result);
            }
            Cmd::Group(turn) => {
                // The room asks again: this turn answers for any still waiting there.
                self.queue.retain(|q| !matches!(q, Queued::Group(g) if g.lane == turn.lane));
                self.enqueue(Queued::Group(turn), done_tx).await;
            }
            Cmd::CancelGroup { chat } => {
                // Dropping a queued turn's reply tells the room it won't come.
                self.queue.retain(|q| !matches!(q, Queued::Group(g) if g.lane.chat == chat));
                if self.active_group.as_ref().is_some_and(|g| g.lane.chat == chat) {
                    self.cancel_turn().await;
                }
            }
            Cmd::BotRequest(request) => self.enqueue(Queued::BotRequest(request), done_tx).await,
            Cmd::CancelAsk { id } => {
                self.queue.retain(
                    |q| !matches!(q, Queued::BotRequest(request) if request.expects_reply() && request.id() == id),
                );
                if self.active_request.as_ref().is_some_and(|request| request.expects_reply() && request.id() == id) {
                    self.hub.team.cancel_from(&self.cfg.id);
                    // Hermes owns execution in its gateway: disconnecting the ACP viewer alone
                    // does not interrupt it. Send session/cancel, then use the normal bounded grace.
                    self.cancel_turn().await;
                }
            }
            Cmd::BotReply(reply) => self.enqueue(Queued::BotReply(reply), done_tx).await,
            Cmd::Prompt { text, call } => self.enqueue(Queued::Prompt { text, call }, done_tx).await,
            Cmd::SendToUser { text, reply } => {
                let _ = reply.send(self.send_to_user(text));
            }
            Cmd::React { emoji, to, reply } => {
                let _ = reply.send(self.react(&emoji, to.as_deref()));
            }
            Cmd::SendFile { path, name, cancelled, reply } => self.begin_file(path, name, cancelled, reply),
            Cmd::PostArtifact { data, reply } => {
                let _ = reply.send(self.post_artifact(data));
            }
            Cmd::Stop => self.stop().await,
            Cmd::Permission { entry_id, option_id } => {
                if !self.answer_detached(&entry_id, option_id.as_deref(), done_tx).await {
                    self.answer_permission(&entry_id, option_id).await;
                }
            }
            Cmd::Approve { title, detail, reply } => self.ask_approval(&title, &detail, reply),
            Cmd::NewSession => {
                if self.turn.is_some() {
                    self.stop().await;
                }
                self.forget_session();
                self.forget_parked();
                // Retain and summarize completed exchanges even when the user starts afresh. The chat shows no line
                // for it: the user just confirmed it.
                let _ = self.dreamer.send(memory::DreamEvent::Flush);
            }
            Cmd::SwitchBack => self.switch_back().await,
            Cmd::CallEnded { call } => {
                if self.turn_call.as_ref() == Some(&call) {
                    self.turn_call = None;
                }
                let _ = self.dreamer.send(memory::DreamEvent::Flush);
            }
            Cmd::Reconfigure(base) => {
                let model_changed = base.model != self.base.model;
                self.reconfigure(*base).await;
                // A bot can change its own model from inside a turn. Keep that turn on its old model:
                // the restart that applies the new one runs after it ends (triage-14455).
                if deferred_change(self.turn.is_some(), model_changed) == DeferredChange::Defer {
                    self.restart_after_turn = true;
                }
            }
            Cmd::Shutdown => return false,
        }
        true
    }

    /// Queues `item`, and starts it right away when the bot is free.
    async fn enqueue(&mut self, item: Queued, done_tx: &mpsc::UnboundedSender<Done>) {
        // A person's message reached the disk, so a turn whose end was lost (a full disk) can end
        // now: it ends as interrupted and the message goes on. openbot 0.84.0 (#22579).
        if matches!(item, Queued::User { .. }) {
            self.settle_unsaved_turn_end();
        }
        self.queue.push_back(item);
        if self.turn.is_none() {
            self.next_in_queue(done_tx).await;
        }
    }

    /// A sign-in/password/code card still waiting for the user in this chat (triage-15776).
    pub(super) fn card_open(&self, lane: &Lane) -> bool {
        self.hub
            .store
            .pending_sign_ins(&self.cfg.backend)
            .unwrap_or_default()
            .iter()
            .any(|card| card.bot_id == self.cfg.id && card.thread_id == lane.thread)
    }

    /// Holds a person's message on the open card. Joining its `entryIds` marks it
    /// `waitingForSignIn`; the card's existing answer path sends it again once they sign in. The
    /// card itself stays pending, so it can still be answered (triage-15776).
    pub(super) fn hold_for_card(&self, entry_id: &str, lane: &Lane) -> bool {
        let Some(h) = crate::agent::backends::harness(&self.cfg.backend) else { return false };
        let id = entry_id.to_owned();
        crate::market::agent_sign_in::invite(
            &self.hub,
            &self.cfg.id,
            lane,
            &self.cfg.backend,
            h.name,
            std::slice::from_ref(&id),
        )
        .inspect_err(|error| tracing::warn!(bot = %self.cfg.id, error = format!("{error:#}"), "couldn't hold message for sign-in"))
        .is_ok()
    }

    /// Where the waiting message `entry_id` sits in the queue.
    fn queued_position(&self, entry_id: &str) -> Option<usize> {
        self.queue.iter().position(|q| matches!(q, Queued::User { entry_id: id, .. } if id == entry_id))
    }

    /// Rewrites the waiting message's text; the agent reads it when its turn comes.
    fn edit_queued(&mut self, entry_id: &str, text: &str) -> Result<()> {
        let text = text.trim();
        if text.is_empty() {
            bail!("a message can't be empty");
        }
        let Some(position) = self.queued_position(entry_id) else {
            bail!("that message already went out");
        };
        let Some(mut entry) = self.hub.store.entry(entry_id) else { bail!("that message is gone") };
        entry.data["text"] = json!(text);
        self.hub.set_entry(entry_id, &entry.data);
        let prompt = crate::chat::prompt::of_entry(&self.hub, &self.cfg, &entry.data);
        if let Some(Queued::User { text, .. }) = self.queue.get_mut(position) {
            *text = prompt;
        }
        Ok(())
    }

    pub(super) async fn stop(&mut self) {
        self.deferred_steer = None;
        self.stop_owner_after_turn = self.cfg.backend == "hermes";
        self.hub.team.end_turn(&self.cfg.id);
        if let Err(error) = self.hub.routines.cancel_queued(&self.hub.store, &self.cfg.id) {
            tracing::error!(error = format!("{error:#}"), "couldn't cancel queued routines");
        }
        if self.active_routine.is_none() {
            self.hub.routines.release(&self.cfg.id);
        }
        // Queued messages are dropped too: Stop means "stop everything". A room's late turn stays: the room was
        // told this member answers there once free, and only the group's Stop drops it.
        for queued in std::mem::take(&mut self.queue) {
            match queued {
                Queued::Group(turn) if turn.late => self.queue.push_back(Queued::Group(turn)),
                Queued::User { entry_id, .. } => {
                    if let Some(mut e) = self.hub.store.entry(&entry_id) {
                        e.data["status"] = "cancelled".into();
                        self.hub.set_entry(&entry_id, &e.data);
                    }
                }
                _ => {}
            }
        }
        self.cancel_turn().await;
        if self.turn.is_none() {
            self.close_stopped_owner().await;
        }
    }

    async fn close_stopped_owner(&mut self) {
        if std::mem::take(&mut self.stop_owner_after_turn)
            && let Some(conn) = self.conn.take()
        {
            conn.acp.kill_and_wait().await;
        }
    }

    /// Stops the running turn only (queued ones stay).
    pub(super) async fn cancel_turn(&mut self) {
        if self.turn.is_none() {
            return;
        }
        self.stop_requested = true;
        self.cancel_deadline.get_or_insert_with(|| Instant::now() + CANCEL_GRACE);
        self.files.cancel();
        let ids: Vec<String> = self.perms.keys().cloned().collect();
        for id in ids {
            self.answer_permission(&id, None).await;
        }
        if let (Some(c), Some(sid)) = (&self.conn, &self.turn_session) {
            let _ = c.acp.notify("session/cancel", json!({"sessionId": sid})).await;
        }
    }

    /// Ends a turn whose tool never finished (OpenBot nightly triage-15551). Its cards are detached first,
    /// so the person can still answer them; the normal turn-end path then frees every waiting message.
    pub(super) async fn end_hung_turn(&mut self, done_tx: &mpsc::UnboundedSender<Done>, detach_cards: bool) {
        if detach_cards {
            self.detach_open_cards();
        }
        // Ask the agent to wind the turn down, without closing the cards we just detached.
        if let (Some(c), Some(sid)) = (&self.conn, &self.turn_session) {
            let _ = c.acp.notify("session/cancel", json!({"sessionId": sid})).await;
        }
        // No answer to a steer can arrive from a hung tool: drop the holds so the queue frees now.
        self.steers_in_flight.clear();
        self.held_done = None;
        self.deferred_steer = None;
        self.stop_requested = true;
        let done: Done = Ok(json!({"stopReason": "cancelled"}));
        self.turn_ended(done, done_tx).await;
    }

    /// OpenBot nightly triage-15555: after a process exit with live work, the recovery turn goes before
    /// anything else waiting in the queue.
    pub(super) fn queue_recovery(&mut self) {
        self.queue.push_front(Queued::Prompt { text: EXIT_RECOVERY_PROMPT.to_owned(), call: None });
    }

    /// Stops the running agent without forgetting its sessions: the next message starts a process
    /// that reads a provider saved since it started (OpenBot triage-16776). A resumable agent
    /// reopens the same conversation; one that cannot start fresh.
    pub(super) async fn stop_agent_process(&mut self) {
        if let Some(conn) = self.conn.take() {
            conn.acp.kill().await;
        }
    }

    /// A new agent, model, command, folder or memory: the agent starts again with a fresh context.
    pub(super) async fn restart_agent(&mut self) {
        self.files.cancel();
        if let Some(c) = self.conn.take() {
            c.acp.kill().await;
        }
        for slot in self.run_slots() {
            self.set_session(Some(&slot), None);
        }
        self.forget_session();
    }

    pub(super) async fn next_in_queue(&mut self, done_tx: &mpsc::UnboundedSender<Done>) {
        if self.turn.is_none() {
            self.close_stopped_owner().await;
        }
        if self.turn.is_none() && std::mem::take(&mut self.stop_process_after_turn) {
            self.stop_agent_process().await;
        }
        if self.turn.is_none() && std::mem::take(&mut self.restart_after_turn) {
            self.restart_agent().await;
        }
        let main = Lane::main(&self.cfg.id);
        while self.turn.is_none() && self.routine_completion.is_none() && !self.queue.is_empty() {
            match self.queue.front() {
                Some(Queued::Routine(_)) => {
                    let Some(Queued::Routine(id)) = self.queue.pop_front() else { unreachable!("front is a routine") };
                    self.active_routine = Some(id.clone());
                    self.routine_timed_out = false;
                    match self.hub.routines.begin(&self.hub, &self.cfg.id, &id) {
                        Ok(Some(prepared)) => {
                            self.routine_deadline = Some(Instant::now() + prepared.timeout);
                            let result = self.start_turn(prepared.lane, &[], &prepared.prompt, false, done_tx).await;
                            if let Err(error) = result {
                                self.start_error(error, done_tx).await;
                            }
                        }
                        Ok(None) => {
                            self.active_routine = None;
                            self.hub.routines.release(&self.cfg.id);
                        }
                        Err(error) => {
                            self.finish_routine(
                                crate::routines::Status::Failed,
                                Some(format!("Could not start routine: {error:#}")),
                                None,
                            );
                        }
                    }
                    continue;
                }
                Some(Queued::BotRequest(_)) => {
                    let Some(Queued::BotRequest(mut request)) = self.queue.pop_front() else {
                        unreachable!("front is a bot request")
                    };
                    if request.reply_closed() {
                        continue;
                    }
                    let ids = [request.entry_id.clone()];
                    let prompt = request.prompt.clone();
                    request.mark_started();
                    self.active_request = Some(request);
                    let result = self.start_turn(main.clone(), &ids, &prompt, false, done_tx).await;
                    if let Err(e) = result {
                        self.start_error(e, done_tx).await;
                    }
                    continue;
                }
                Some(Queued::BotReply(_)) => {
                    // Replies that came in while the bot worked are one turn, as the user's messages are.
                    let mut replies = Vec::new();
                    while let Some(Queued::BotReply(_)) = self.queue.front() {
                        if let Some(Queued::BotReply(reply)) = self.queue.pop_front() {
                            replies.push(reply);
                        }
                    }
                    self.reply_hops = replies.iter().map(crate::chat::team::BotReply::hops).max();
                    let prompt = crate::chat::team::reply_prompt(&replies);
                    if let Err(e) = self.start_turn(main.clone(), &[], &prompt, false, done_tx).await {
                        self.start_error(e, done_tx).await;
                    }
                    continue;
                }
                Some(Queued::Prompt { .. }) => {
                    let Some(Queued::Prompt { text, call }) = self.queue.pop_front() else {
                        unreachable!("front is a prompt")
                    };
                    self.active_prompt = true;
                    self.prompt_call = call;
                    if let Err(e) = self.start_turn(main.clone(), &[], &text, false, done_tx).await {
                        self.start_error(e, done_tx).await;
                    }
                    continue;
                }
                Some(Queued::Group(_)) => {
                    let Some(Queued::Group(mut turn)) = self.queue.pop_front() else {
                        unreachable!("front is a group turn")
                    };
                    // A newer message in the room (or Stop) ended the room turn that queued this; a late turn
                    // answers anyway (see `GroupTurn::late`).
                    if turn.reply.is_closed() || !(turn.late || self.hub.groups.current(&turn.lane, turn.epoch)) {
                        continue;
                    }
                    if let Err(error) = crate::chat::group::refresh(&self.hub, &mut turn, &self.cfg.id) {
                        tracing::warn!(bot = self.cfg.id, error = format!("{error:#}"), "room turn dropped");
                        continue;
                    }
                    let (lane, prompt) = (turn.lane.clone(), turn.prompt.clone());
                    self.active_group = Some(turn);
                    let result = self.start_turn(lane, &[], &prompt, false, done_tx).await;
                    if let Err(e) = result {
                        self.start_error(e, done_tx).await;
                    }
                    continue;
                }
                Some(Queued::Compact { .. }) => {
                    let Some(Queued::Compact { idle }) = self.queue.pop_front() else {
                        unreachable!("front is a compaction")
                    };
                    self.start_compaction(idle, done_tx).await;
                    continue;
                }
                _ => {}
            }
            if self.advance_user_input(&main, done_tx).await == super::user_input::Progress::Deferred {
                return;
            }
        }
    }

    /// A turn that stopped in every place that matters but is still counted active only holds the queue. End it as
    /// interrupted and let the waiting messages start, rather than leaving the bot working until a restart
    /// (triage-12968). A turn a provider or a detached child still runs stays, even before its start was seen.
    pub(super) async fn settle_stale_turn(&mut self, done_tx: &mpsc::UnboundedSender<Done>) {
        if self.turn.is_none() || self.routine_completion.is_some() {
            return;
        }
        let presence = super::turn_rules::TurnPresence {
            ended: self.held_done.is_some(),
            stopped: self.stop_requested,
            started_at: self.hub.runtime(&self.id()).started_at,
            // triage-15555: children of a process that already exited cannot hold this turn; the recovery
            // turn carries on their work instead of leaving the queue stuck behind a dead provider.
            running_children: self.cancel_deadline.is_some() && self.conn.is_some(),
        };
        if !presence.stale() {
            return;
        }
        tracing::warn!(bot = %self.cfg.id, "a stopped turn held the queue; ending it as interrupted");
        self.record_user_result("interrupted", None, "host_restart");
        self.close_attempt(true);
        self.held_done = None;
        self.steers_in_flight.clear();
        self.deferred_steer = None;
        let stopped = super::turn_rules::stopped_before_answer("");
        if self.active_routine.is_some() {
            self.finish_routine(crate::routines::Status::Interrupted, Some(stopped.clone()), None);
        }
        self.complete_request(Err(anyhow!("{stopped}")), false);
        self.complete_group(Err(anyhow!("{stopped}")));
        self.turn = None;
        self.reply_hops = None;
        self.active_prompt = false;
        self.stop_requested = false;
        self.cancel_deadline = None;
        if self.routine_completion.is_none() {
            self.set_inflight(false);
        }
        self.hub.team.end_turn(&self.cfg.id);
        memory::turns::drop_turn(&self.cfg.id);
        self.hub.set_runtime(&self.id(), |r| {
            r.status = BotStatus::Idle;
            r.activity = String::new();
            r.started_at = None;
            r.lane = None;
            r.message = None;
            r.session = None;
        });
        self.next_in_queue(done_tx).await;
    }

    /// A detached question's answer is a new message to the agent, not a reply into a turn that already ended.
    /// Whether `entry_id` was one of those cards.
    pub(super) async fn answer_detached(
        &mut self,
        entry_id: &str,
        option_id: Option<&str>,
        done_tx: &mpsc::UnboundedSender<Done>,
    ) -> bool {
        let Some(detached) = self.detached_questions.remove(entry_id) else { return false };
        let answer = option_id.unwrap_or("No answer");
        let text = format!("{} — {answer}", detached.question);
        if let Some(mut e) = self.hub.store.entry(entry_id) {
            e.data["status"] = "answered".into();
            e.data["selected"] = option_id.into();
            self.hub.set_entry(entry_id, &e.data);
        }
        self.enqueue(Queued::Prompt { text, call: None }, done_tx).await;
        true
    }

    pub(super) fn start_failed(&mut self, e: &anyhow::Error) {
        if self.turn.is_some() {
            self.report_turn(false, Some(e), "start_failed");
        }
        self.finish_routine(crate::routines::Status::Failed, Some(format!("Could not start routine: {e:#}")), None);
        self.complete_request(Err(anyhow!("couldn't start recipient: {e:#}")), false);
        self.complete_group(Err(anyhow!("couldn't start: {e:#}")));
        let invited = self.invite_sign_in(e);
        if !invited {
            // `{:#}` keeps the reason ("starting `npx …`: EACCES"), not just "agent process exited".
            let text = match e.downcast_ref::<crate::health::Refused>() {
                Some(refused) => refused.to_string(),
                None => format!("Couldn't start the agent: {e:#}"),
            };
            self.failure_notice(e, &text);
        }
        self.record_user_result(if invited { "waitingForSignIn" } else { "failed" }, None, "start_failed");
        // What the chain carried in (a recap, a takeover) was this turn's; the user's handoff waits for the next.
        self.relay.carried = None;
        self.turn = None;
        self.reply_hops = None;
        self.active_prompt = false;
        memory::turns::drop_turn(&self.cfg.id);
        if self.routine_completion.is_none() {
            self.set_inflight(false);
        }
        self.hub.set_runtime(&self.id(), |r| {
            r.status = BotStatus::Error;
            r.activity = "Couldn't start".into();
            r.started_at = None;
            r.lane = None;
            r.message = None;
            r.session = None;
        });
        self.hub.team.end_turn(&self.cfg.id);
    }

    /// When `e` asks for signing in: marks the harness signed out and puts a sign-in card in the
    /// chat, which sends this turn's messages again once the user has signed in. Whether it did.
    pub(super) fn invite_sign_in(&mut self, e: &anyhow::Error) -> bool {
        let backend = self.cfg.backend.clone();
        if crate::agent::backends::harness(&backend).is_none() || !acp::needs_sign_in(e) {
            return false;
        }
        let held = self.held_for_sign_in().to_vec();
        crate::agent::backends::set_signed_in(&backend, Some(false));
        // WorkBuddy can still report an account after this, which is not a working login.
        // Other agents' own checks are left alone, so a terminal or saved keys can sign them in.
        // WorkBuddy's current process was opened before that, so drop it.
        crate::agent::backends::note_prompt_refused(&backend);
        if !crate::agent::backends::session_proves_sign_in(&backend) {
            self.restart_after_turn = true;
        }
        self.sign_in_card(&backend, &held)
    }

    /// Agent `backend`'s sign-in card in the chat, holding `entries`. Whether it's there.
    pub(super) fn sign_in_card(&self, backend: &str, entries: &[String]) -> bool {
        let Some(h) = crate::agent::backends::harness(backend) else { return false };
        let invited = agent_sign_in::invite(&self.hub, &self.cfg.id, &self.lane, backend, h.name, entries);
        invited
            .inspect_err(
                |error| tracing::warn!(bot = %self.cfg.id, error = format!("{error:#}"), "couldn't ask to sign in"),
            )
            .is_ok()
    }

    /// The repeat and retry ledgers outlive a turn but not the bot's whole life: keep them bounded.
    fn bound_request_history(&mut self) {
        const MAX: usize = 64;
        while self.request_attempts.len() > MAX {
            let Some(oldest) = self.request_attempts.keys().next().cloned() else { break };
            self.request_attempts.remove(&oldest);
        }
        while self.request_last_result.len() > MAX {
            let Some(oldest) = self.request_last_result.keys().next().cloned() else { break };
            self.request_last_result.remove(&oldest);
        }
    }

    pub(super) fn complete_request(&mut self, result: Result<String>, cancelled: bool) {
        if let Some(request) = self.active_request.take() {
            // triage-14330: knowledge of an earlier answer survives a restart in `kv`, so a replay
            // that was already handled can be told from a first, still-open result.
            let previous = super::results::last_result(&self.hub, request.id());
            if result.is_err()
                && super::team_rules::replays_started_result(&super::team_rules::ReplayedResult {
                    restarted: self.turn_replayed_result,
                    had_provider_turn: true, // the marker is only written after session/prompt
                    answers_request: self.request_last_result.contains_key(request.id()) || previous.is_some(),
                })
            {
                // The requester already took this result before the restart and the agent had nothing new
                // to add. End quietly instead of failing every result with "no answer".
                tracing::info!(bot = %self.cfg.id, request = request.id(), "a restart-replayed teammate result ended quietly");
                return;
            }
            if let Ok(text) = &result {
                let fingerprint = super::team_rules::ResultFingerprint {
                    agent: self.cfg.id.clone(),
                    text: text.clone(),
                    files: Vec::new(),
                };
                if super::team_rules::repeats_result(self.request_last_result.get(request.id()), &fingerprint)
                    || previous.as_deref().is_some_and(|t| t.trim() == text.trim())
                {
                    // The teammate sent the same result again. End quietly: its message stays in the chat, but it
                    // must not wake the requester with a new answer and start the loop over (triage-13130).
                    tracing::info!(bot = %self.cfg.id, request = request.id(), "a teammate repeated a result; ending quietly");
                    return;
                }
                self.request_last_result.insert(request.id().to_owned(), fingerprint);
                super::results::save_last_result(&self.hub, request.id(), text);
                self.bound_request_history();
            }
            request.complete(result, cancelled);
        }
    }

    /// A teammate request whose turn failed because the provider briefly stopped answering goes out once more.
    /// Whether the request was taken and retried (the caller must not also report the failure).
    pub(super) async fn retry_teammate_request(
        &mut self,
        error: &anyhow::Error,
        done_tx: &mpsc::UnboundedSender<Done>,
    ) -> bool {
        let Some(request) = self.active_request.take() else { return false };
        let temporary = error.chain().any(|cause| {
            matches!(cause.downcast_ref::<crate::agent::acp::Failure>(), Some(failure)
                if matches!(failure.kind, crate::agent::acp::FailureKind::Timeout | crate::agent::acp::FailureKind::Exited))
        });
        let kind = if temporary {
            super::team_rules::FailureKind::Temporary
        } else {
            super::team_rules::FailureKind::Permanent
        };
        let attempts = self.request_attempts.get(request.id()).copied().unwrap_or(0);
        if !super::team_rules::retry_once(kind, attempts) {
            self.active_request = Some(request);
            return false;
        }
        self.request_attempts.insert(request.id().to_owned(), attempts + 1);
        self.bound_request_history();
        self.record_user_result("failed", None, "error");
        self.close_attempt(true);
        self.turn = None;
        self.reply_hops = None;
        if self.routine_completion.is_none() {
            self.set_inflight(false);
        }
        self.hub.team.end_turn(&self.cfg.id);
        memory::turns::drop_turn(&self.cfg.id);
        self.hub.set_runtime(&self.id(), |r| {
            r.status = BotStatus::Idle;
            r.activity = String::new();
            r.started_at = None;
            r.lane = None;
            r.message = None;
            r.session = None;
        });
        self.queue.push_front(Queued::BotRequest(request));
        self.next_in_queue(done_tx).await;
        true
    }

    pub(super) fn complete_group(&mut self, result: Result<Option<String>>) {
        if let Some(turn) = self.active_group.take() {
            let _ = turn.reply.send(result);
        }
    }

    /// Tells the routine how its run went: a run that ran no tool and said nothing counts toward pausing it
    /// (`routines::idle`), and one that reports work it didn't do is logged.
    pub(super) fn note_routine_outcome(&self, text: Option<&str>) {
        let Some(run) = &self.active_routine else { return };
        let outcome = self.watchdog.outcome();
        let said = text.is_some_and(|t| !t.trim().is_empty() && !crate::chat::group::is_pass(t));
        if super::outcome::claimed_without_action(outcome, text.unwrap_or_default()) {
            tracing::warn!(bot = %self.cfg.id, run = %run, "routine run reported finished work but ran no tool");
        }
        let worked = outcome != super::outcome::Outcome::Nothing || said;
        if let Err(error) = self.hub.routines.note_outcome(&self.hub, run, worked) {
            tracing::warn!(bot = %self.cfg.id, error = format!("{error:#}"), "couldn't note the routine run's outcome");
        }
    }

    pub(super) fn finish_routine(
        &mut self,
        status: crate::routines::Status,
        detail: Option<String>,
        text: Option<String>,
    ) {
        if let Some(id) = self.active_routine.take() {
            // The deadline also covers a session setup that ran out the clock before any turn began.
            let timed_out = self.routine_timed_out || self.routine_deadline.is_some_and(|d| Instant::now() >= d);
            self.routine_completion = Some(RoutineCompletion { id, status, detail, text, timed_out });
            self.routine_deadline = None;
            self.retry_routine_completion();
        }
    }

    /// If SQLite is temporarily unavailable, keep the result and block this
    /// actor's next turn until the durable completion has been saved.
    pub(super) fn retry_routine_completion(&mut self) -> bool {
        let Some(completion) = &self.routine_completion else {
            return true;
        };
        match self.hub.routines.complete(
            &self.hub,
            &completion.id,
            completion.status,
            completion.detail.clone(),
            completion.text.clone(),
            completion.timed_out,
        ) {
            Ok(()) => {
                // A finished run's session is never resumed.
                let slot = crate::routines::session_slot(&completion.id);
                self.routine_completion = None;
                self.set_session(Some(&slot), None);
                true
            }
            Err(error) => {
                tracing::error!(
                    error = format!("{error:#}"),
                    run = completion.id,
                    "couldn't save routine result; will retry"
                );
                false
            }
        }
    }

    /// Grok Bot's upgrade resume: the previous host process stopped mid-turn, so
    /// the agent is told, in the same session, to finish without redoing steps.
    pub(super) async fn resume_interrupted(&mut self, lane: Lane, done_tx: &mpsc::UnboundedSender<Done>) {
        if let Err(error) = self.interrupt_saved_results(&lane) {
            tracing::error!(%error,"Interrupted message identities could not be recovered; refusing automatic resume");
            return;
        }
        self.set_inflight(false);
        let slot = self.slot();
        if self.session_for(slot.as_deref()).is_none() {
            self.finish_routine(
                crate::routines::Status::Interrupted,
                Some("No saved agent session is available".into()),
                None,
            );
            return;
        }
        let prompt = if self.active_routine.is_some() {
            format!(
                "{RESUME_PROMPT} This is still a scheduled routine run. If its instruction permits silence and there is nothing to report, return exactly (pass)."
            )
        } else {
            RESUME_PROMPT.to_owned()
        };
        // OpenBot triage-17984: the draft or answer the interrupted turn already left in the chat,
        // so the resumed turn does not add the same answer again.
        let previous_answer = self
            .hub
            .store
            .last_of_kind(&lane, crate::store::EntryKind::Agent, 0)
            .filter(|e| e.data["final"] != true)
            .and_then(|e| {
                e.data["text"]
                    .as_str()
                    .filter(|text| !text.trim().is_empty())
                    .map(|text| (e.id.clone(), text.to_owned()))
            });
        if let Err(e) = self.start_turn(lane, &[], &prompt, true, done_tx).await {
            self.start_failed(&e);
        } else {
            self.resume_after_restart = true;
            self.resume_previous_answer = previous_answer;
        }
    }

    /// Marks a turn in the bot's own chat as running across host restarts (see [`Self::resume_interrupted`]).
    /// Whether the marker reached the disk: a full disk leaves a stale marker, and the turn that
    /// lost its end has to be settled later (openbot 0.84.0, #22579).
    pub(super) fn set_inflight(&self, on: bool) -> bool {
        // A background check-in is retried by its scheduler, never as a recovered user request.
        let on = on && !self.proactive_turn;
        let value = match (&self.lane.thread, on) {
            (_, false) => String::new(),
            (Some(root), true) => format!("{}\t{root}", now_ms()),
            (None, true) => now_ms().to_string(),
        };
        let sources = (on && !self.turn_entries.is_empty())
            .then(|| json!({"chat":self.lane.chat,"thread":self.lane.thread,"entries":self.turn_entries}));
        match self.hub.store.set_turn_marker(&self.cfg.id, &value, sources.as_ref()) {
            Ok(()) => true,
            Err(error) => {
                tracing::warn!(bot = %self.cfg.id, error = format!("{error:#}"), "couldn't record the running turn");
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_persons_message_waits_for_an_open_card() {
        assert_eq!(message_during_card(true, true), CardMessage::Hold);
        assert_eq!(message_during_card(true, false), CardMessage::Proceed, "routines and teammates go on");
        assert_eq!(message_during_card(false, true), CardMessage::Proceed);
        assert_eq!(message_during_card(false, false), CardMessage::Proceed);
    }

    #[test]
    fn a_model_change_is_deferred_only_while_a_turn_runs() {
        assert_eq!(deferred_change(true, true), DeferredChange::Defer);
        assert_eq!(deferred_change(false, true), DeferredChange::Apply);
        assert_eq!(deferred_change(true, false), DeferredChange::Apply);
        assert_eq!(deferred_change(false, false), DeferredChange::Apply);
    }
}
