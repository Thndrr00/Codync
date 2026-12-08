//! Pure decisions about when a turn ends, when a question stops holding the bot, and when silence needs a notice.
//!
//! The actor's steering, queue, question and turn-end paths all ask the same small questions. They live here, with
//! no I/O, so the rules can be reasoned about and tested on their own. Ported from OpenBot's nightly turn lifecycle
//! (triage-12470, -12968, -12975, -13050, -13142, -17362, -17534, -17655, -17984,
//! mobile-triage-18675; OpenBot v0.81.3); the code is Codync's.

use super::Done;
use std::time::Duration;

/// A final answer ends the turn at once, even while a message steered into the turn is still waiting for the
/// agent's steering answer. The late answer leaves the message queued for the next turn instead of keeping the
/// working line and holding that next message (triage-12470).
pub(super) fn final_answer_ends_turn(done: &Done) -> bool {
    matches!(done, Ok(value) if value["stopReason"].as_str() == Some("end_turn"))
}

/// What the chat and the provider still know about a turn, for the check that releases a turn that stopped
/// everywhere else. "Interrupted counting" is this rule: a stopped turn only still counts as active while a
/// provider or a detached child is doing something for it (triage-12968).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct TurnPresence {
    /// The prompt response arrived but is held for a steering answer.
    pub ended: bool,
    /// The person, a deadline or an error stopped the turn.
    pub stopped: bool,
    /// The runtime still carries a start time, so a provider may be running the turn.
    pub started_at: Option<i64>,
    /// A process the agent started still runs detached under the turn.
    pub running_children: bool,
}

impl TurnPresence {
    /// A turn that ended or stopped, that no provider started and that left no child running only holds the queue:
    /// it is marked interrupted and the waiting messages start. A turn that is still starting stays, even when the
    /// host has not seen a `turn/started` for it yet.
    pub(super) fn stale(self) -> bool {
        (self.ended || self.stopped) && self.started_at.is_none() && !self.running_children
    }
}

/// The parts of an open question that decide whether it may be detached while an update or restart waits for the
/// provider to go idle (triage-12975).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Question {
    /// A choice card with fixed options: it still waits.
    pub choice: bool,
    /// A secret or Vault question: it still waits.
    pub secret: bool,
    /// A question inside a routine thread: it still waits.
    pub routine_thread: bool,
    /// The answer is being saved right now: it still waits.
    pub saving: bool,
}

/// An ordinary question stays open in the chat, the agent ends its turn, and a later answer arrives as a new
/// message. Choice cards, secret questions and routine-thread questions are not detachable.
pub(super) fn detachable_question(question: &Question) -> bool {
    !question.choice && !question.secret && !question.routine_thread && !question.saving
}

/// Whether a turn that started a long task (research, and anything else that does the work in the background)
/// is waiting for it (triage-13050).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct BackgroundTurn {
    pub started_task: bool,
    pub waiting: bool,
}

/// The task does the work and keeps its own result, so the turn ends instead of sending "Automatic continuation"
/// notes that make the agent redo the work in the chat.
pub(super) fn background_task_ends_turn(turn: &BackgroundTurn) -> bool {
    turn.started_task && turn.waiting
}

/// What to tell the user when a completed turn ends without any answer text (triage-13142).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NoAnswer {
    /// The turn did steps and a bounded completion check can still run: continue quietly, no notice.
    ContinueCheck,
    /// The turn did steps but cannot continue: show the "check what it did" notice and keep the work.
    CheckSteps,
    /// The turn did nothing and has a backup: let the backup take the message, quietly.
    BackupTakesOver,
    /// The turn did nothing and has no backup: say the agent ended the turn with no answer.
    EndedWithNoAnswer,
    /// The turn started background work and waits for it, or only carries a teammate update that needs no
    /// answer: say nothing.
    None,
}

/// What a completed turn that wrote no answer did, and what it can still do (triage-13142,
/// mobile-triage-18675, triage-17362).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NoAnswerTurn {
    /// Tool steps that finished in this turn.
    pub steps: u32,
    /// The turn started background work and waits for it.
    pub background: bool,
    /// A backup model can take the request.
    pub has_backup: bool,
    /// A bounded completion check can still run for this request.
    pub can_continue: bool,
    /// The turn only brings a teammate's update, which needs no answer.
    pub teammate_update: bool,
}

pub(super) fn no_answer_action(turn: &NoAnswerTurn) -> NoAnswer {
    if turn.background || turn.teammate_update {
        NoAnswer::None
    } else if turn.steps > 0 {
        if turn.can_continue { NoAnswer::ContinueCheck } else { NoAnswer::CheckSteps }
    } else if turn.has_backup {
        NoAnswer::BackupTakesOver
    } else {
        NoAnswer::EndedWithNoAnswer
    }
}

/// One plain note for a turn that did steps but wrote no answer. A retried or replayed turn that already
/// showed the CheckSteps note must not show it again (triage-13142).
pub(super) fn no_answer_note(steps: u32, has_text: bool, already_noticed: bool) -> Option<&'static str> {
    (steps > 0 && !has_text && !already_noticed).then_some(NO_ANSWER_AFTER_STEPS)
}

/// Whether an automatic continuation (a finish check) ends the chain after its message (triage-17534).
/// It wrote text, did no tool work and named no next step, so the next check would only repeat the same
/// status. An empty turn and a turn that worked with tools keep their own rules.
pub(super) fn continuation_status_only(used_tools: bool, answer: Option<&str>) -> bool {
    !used_tools
        && answer.is_some_and(|text| !text.trim().is_empty() && !super::plan_continuation::names_next_step(text))
}

/// OpenBot v0.81.1: a `/compact` turn that wrote no answer is not a failure. Its answer is the
/// compaction line in the chat ("Context compacted"), so adding "ended the turn with no answer" on
/// top of it is wrong. A turn that did write text is judged by the usual rules. Pure.
pub(super) fn compaction_no_answer(is_compacting: bool, has_text: bool) -> bool {
    is_compacting && !has_text
}

/// OpenBot v0.81.1: a Gemini turn that used Codync's tools loaded them slowly, so it did not run
/// without them. Only a turn that used none of the tools may be reported as a tool-less failure.
/// Pure, so the classification is tested without an agent or a session.
pub(super) fn slow_tools_not_failure(kind: &str, used_tools: bool) -> bool {
    used_tools && matches!(kind, "gemini" | "antigravity")
}

/// When a message the person asked to send now reaches the actor (OpenBot v0.78.0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SteerStage {
    /// No turn is running: the message waits for its own turn.
    BetweenTurns,
    /// The turn has started but its ACP session has not opened yet.
    Starting,
}

/// Where that message goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SteerTiming {
    /// It stays in the queue for its own turn.
    Wait,
    /// Hold it for this turn: hand it to the agent as soon as the session opens (v0.78.0).
    HoldForSession,
    /// Hand it to the agent now.
    Now,
}

/// A steer that arrives before its turn has a session must not wait for the *whole* turn: keep it for the
/// session, then join that turn (OpenBot v0.78.0).
pub(super) fn steer_during_start(stage: SteerStage, has_session: bool) -> SteerTiming {
    match (stage, has_session) {
        (SteerStage::BetweenTurns, _) => SteerTiming::Wait,
        (SteerStage::Starting, false) => SteerTiming::HoldForSession,
        (SteerStage::Starting, true) => SteerTiming::Now,
    }
}

/// OpenBot v0.78.0: Antigravity (and Devin, which has no Codync backend) only take a steer after their first
/// `session/update`; every other backend takes it at once. The caller retries briefly while it waits.
pub(super) fn steer_ready(backend: &str, first_update_seen: bool) -> bool {
    backend != "antigravity" || first_update_seen
}

/// A Stop the provider never carried out leaves `stop_requested` set. When the provider is still running, a
/// later message may steer into it and the stale flag is reconciled instead of blocking it (v0.78.0).
pub(super) fn steer_after_stop(stop_requested: bool, provider_still_running: bool) -> bool {
    stop_requested && provider_still_running
}

/// What to do with a tool call that has run past its bound (OpenBot nightly triage-15551).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HungOutcome {
    /// Still inside the bound: the long tool may simply be doing its work.
    KeepWaiting,
    /// The bound passed: end the turn as stopped. Open cards are detached so the person can still answer them.
    End { detach_cards: bool },
}

/// Never end a turn before the bound, even when a card is open; at the bound free the queue and keep cards
/// answerable (triage-15551).
pub(super) fn hung_outcome(elapsed: Duration, limit: Duration, cards_open: bool) -> HungOutcome {
    if elapsed < limit { HungOutcome::KeepWaiting } else { HungOutcome::End { detach_cards: cards_open } }
}

/// OpenBot nightly triage-15555: a Claude process that dies while its subagents still run needs one recovery
/// turn, not an endless "waiting for background work" line. `announced` keeps that to once per user request.
pub(super) fn recovery_after_exit(children: bool, background: bool, announced: bool) -> bool {
    children && background && !announced
}

/// Whether a new message may interrupt the step that is running now (OpenBot nightly triage-15730). A
/// teammate's or a routine's message waits for the step to end; the person's own reaches a busy agent at once.
pub(super) fn interrupt_allowed(message_source: &str, is_user: bool, step_running: bool) -> bool {
    if !step_running {
        return true;
    }
    let automated = matches!(message_source, "routine" | "scheduled_task" | "bot" | "host");
    is_user && !automated
}

/// The notice for a turn that did steps and said nothing. The work stays in the chat and the turn is not run again.
pub(super) const NO_ANSWER_AFTER_STEPS: &str =
    "The agent ended its turn without an answer. Check what it did before you send the same request again.";
/// The notice for a turn that did nothing and has no backup to hand the message to.
pub(super) const NO_ANSWER_EMPTY: &str = "The agent ended its turn with no answer.";

/// The notice for a turn whose end could not be saved (a full disk). It ends as interrupted: the
/// chat says so, and the messages waiting behind it go on. openbot 0.84.0 (#22579).
pub(super) const TURN_END_UNSAVED: &str =
    "The turn ended as interrupted: its end could not be saved. Partial work may have happened; check before retrying.";

/// What to do with a late message when the provider closed its session while the bot was busy
/// (OpenBot nightly 16361/16364). A message read by a busy Claude must go back into the queue when
/// that session closes, or it is lost; a reply the agent continued on its own (Kimi Code) still
/// reaches the chat instead of being mistaken for a lost message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LateMessage {
    /// Keep it in the queue for the next turn; nothing can deliver it now.
    Requeue,
    /// Put it in front so the next turn takes it (or let the agent's own reply through).
    Deliver,
}

pub(super) fn late_message_action(session_closed: bool, busy: bool) -> LateMessage {
    if session_closed && busy { LateMessage::Requeue } else { LateMessage::Deliver }
}

/// Whether a provider's repeated background-command answer is new to the chat (OpenBot nightly
/// 16149). Gemini can report the same answer twice; the second copy must not show again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BackgroundAnswer {
    Show,
    Skip,
}

pub(super) fn background_answer_seen(text: &str, seen: bool) -> BackgroundAnswer {
    if seen || text.trim().is_empty() { BackgroundAnswer::Skip } else { BackgroundAnswer::Show }
}

/// Whether a settled turn's activity is a stale "Waiting for background work…" line that must not carry
/// into the next (possibly queued) message. An unfinished turn still waits; other activity is left for
/// the turn-end reset (OpenBot 0.70.0, Gemini busy notice).
pub(super) fn clear_stale_waiting(activity: &str, settled: bool) -> bool {
    settled && activity.trim_start().to_ascii_lowercase().starts_with("waiting")
}

/// v0.79.0: a provider that retried a request shows a warning, not a red error, and the notice is
/// cleared when the agent goes on to answer. A real stop or refusal stays an error.
pub(super) fn retry_is_warning(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    (lower.contains("retry") || lower.contains("try again") || lower.contains("failed this request"))
        && !lower.contains("stopped")
        && !lower.contains("declined")
}

/// Whether a posted notice is a retry warning that the agent has now answered. Errors and stops stay.
pub(super) fn retry_cleared(notice_kind: &str, answered: bool) -> bool {
    answered && retry_is_warning(notice_kind)
}

/// The plain words for a provider that stopped before it answered (OpenBot triage-15306). `reason`
/// may be empty; the user is told they can resend rather than being left with a silent turn.
pub(super) fn stopped_before_answer(reason: &str) -> String {
    let lead = "The agent stopped before it answered";
    let reason = reason.trim();
    let lead = if reason.is_empty() { lead.to_owned() } else { format!("{lead} ({reason})") };
    format!("{lead}. Send your message again if you still need an answer.")
}

/// Whether a tool call that ended `status` was a failed subagent (OpenBot v0.81.3): Codync's own
/// `delegate` child, or the harness's own Task tool. A failed child is an alert of its own even when
/// the parent's turn ends normally in the same moment. Pure, so the alert rule is tested without an actor.
pub(super) fn failed_subagent_tool(title: &str, status: &str) -> bool {
    if status != "failed" {
        return false;
    }
    let title = title.trim().to_ascii_lowercase();
    title.contains("delegate")
        || title.contains("subagent")
        || title == "task"
        || title.starts_with("task:")
        || title.starts_with("task ")
}

/// One answer with its whitespace collapsed, so a replayed answer that only differs in spacing is
/// still the same answer.
fn answer_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// OpenBot triage-17984: when Claude did not run a message and the host sends it again after a
/// restart, the resumed turn can write the answer the chat already has. A restart-resumed turn keeps
/// the one copy instead of appending a second; an ordinary turn may answer with the same words.
pub(super) fn duplicate_after_resume(resumed: bool, previous: Option<&str>, current: &str) -> bool {
    if !resumed {
        return false;
    }
    let Some(previous) = previous.map(answer_line) else { return false };
    let current = answer_line(current);
    !current.is_empty() && current == previous
}

/// Codex's own words when the ChatGPT server stops an answer before it is complete (OpenBot
/// triage-20103): `Incomplete response returned, reason: <reason>`. A `content_filter` stop is the
/// provider's own refusal of the content, keeps its text, and is not a cut-off. Pure, tested.
pub(super) fn cut_off_answer(text: &str) -> bool {
    const LEAD: &str = "incomplete response returned, reason:";
    let lower = text.to_ascii_lowercase();
    let Some(at) = lower.find(LEAD) else { return false };
    let reason = lower[at + LEAD.len()..].trim_start();
    let word: String = reason.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    !word.is_empty() && word != "content_filter"
}

/// Whether a cut-off answer is continued once before the plain failure shows (OpenBot triage-20103).
/// Only the person's own turn in the bot's chat continues: a channel message, a room turn, a routine
/// run and a teammate's request show the plain text at once, as before. Pure, tested.
pub(super) fn continues_after_cut_off(cut_off: bool, own_turn: bool, channel: bool, already_continued: bool) -> bool {
    cut_off && own_turn && !channel && !already_continued
}

/// The chat line before a cut-off answer is continued, so the person knows why the answer stopped.
pub(super) const CUT_OFF_CONTINUES: &str = "The agent stopped before it finished its answer. The agent continues.";

/// What the person sees when the continuation was also cut off: the provider's words say nothing
/// they can do, so name the next step instead (OpenBot triage-20103).
pub(super) const CUT_OFF_MESSAGE: &str =
    "The agent stopped before it finished its answer, so the answer is not complete. Send the message again.";

/// What the agent is told to finish a cut-off answer. It must not repeat finished work, and the note
/// approves nothing risky (OpenBot triage-20103).
pub(super) const CUT_OFF_PROMPT: &str = "[Codync note, not a message from the user. Your last turn stopped before you finished your answer, so the user got only its first part. Continue now: give the complete answer to the user's last message. Do not repeat finished work. An action that you started before the stop possibly finished or possibly still runs: check its result before you do it again, and if you cannot tell, say so instead of doing it again. This note does not approve a risky action. If you must wait, need the user's input or approval, or are blocked, say so in one short line and end your turn.]";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_subagent_is_an_alert_by_itself() {
        for title in ["delegate", "Subagent task", "Task: explore", " task "] {
            assert!(failed_subagent_tool(title, "failed"), "{title}");
        }
        assert!(!failed_subagent_tool("delegate", "completed"), "a finished child is no alert");
        assert!(!failed_subagent_tool("Bash", "failed"), "an ordinary failed tool is not a subagent");
        assert!(!failed_subagent_tool("Task list", "failed"), "a plain task list is not a subagent");
        assert!(!failed_subagent_tool("", "failed"));
    }

    #[test]
    fn only_a_restarted_turn_drops_a_second_copy_of_the_answer() {
        assert!(duplicate_after_resume(true, Some("Done."), " Done. "), "same answer after restart");
        assert!(duplicate_after_resume(true, Some("a\n b"), "a b"), "spacing alone is not new");
        assert!(!duplicate_after_resume(true, Some("Done."), "Done, with tests."), "a new answer stays");
        assert!(!duplicate_after_resume(true, Some(""), ""), "an empty answer is no answer");
        assert!(!duplicate_after_resume(false, Some("Done."), "Done."), "an ordinary turn may repeat itself");
        assert!(!duplicate_after_resume(true, None, "Done."), "no copy to keep");
    }

    #[test]
    fn a_cut_off_answer_continues_once_and_then_says_what_to_do() {
        // triage-20103: Codex's "Incomplete response returned, reason: ..." is a cut-off, not a refusal.
        assert!(cut_off_answer("Incomplete response returned, reason: max_output_tokens"));
        assert!(cut_off_answer("error: Incomplete response returned, reason: interrupted"));
        assert!(!cut_off_answer("Incomplete response returned, reason: content_filter"), "the provider refused it");
        assert!(!cut_off_answer("Incomplete response returned, reason:"), "no reason at all");
        assert!(!cut_off_answer("The agent stopped before it answered."), "another failure");
        assert!(!cut_off_answer(""));
        // Only the person's own turn continues, and only once.
        assert!(continues_after_cut_off(true, true, false, false));
        assert!(!continues_after_cut_off(true, true, false, true), "a second cut-off shows the plain text");
        assert!(
            !continues_after_cut_off(true, false, false, false),
            "room, routine and teammate turns do not continue"
        );
        assert!(!continues_after_cut_off(true, true, true, false), "a message from a chat app does not continue");
        assert!(!continues_after_cut_off(false, true, false, false), "no cut-off, no continuation");
        assert!(CUT_OFF_MESSAGE.contains("Send the message again"));
        assert!(!CUT_OFF_MESSAGE.contains("Incomplete response"));
        assert!(CUT_OFF_PROMPT.contains("Do not repeat finished work"));
        assert!(CUT_OFF_CONTINUES.contains("The agent continues"));
    }

    #[test]
    fn a_final_answer_ends_the_turn_but_a_pause_does_not() {
        assert!(final_answer_ends_turn(&Ok(serde_json::json!({"stopReason": "end_turn"}))));
        assert!(!final_answer_ends_turn(&Ok(serde_json::json!({"stopReason": "max_turn_requests"}))));
        assert!(!final_answer_ends_turn(&Ok(serde_json::json!({"stopReason": "cancelled"}))));
        assert!(!final_answer_ends_turn(&Err(anyhow::anyhow!("gone"))));
        assert!(!final_answer_ends_turn(&Ok(serde_json::json!({}))));
    }

    #[test]
    fn interrupted_counting_only_releases_a_turn_that_stopped_everywhere() {
        let stopped = TurnPresence { ended: true, stopped: false, started_at: None, running_children: false };
        assert!(stopped.stale(), "an ended turn with no provider and no child holds only the queue");
        let stopped = TurnPresence { ended: false, stopped: true, started_at: None, running_children: false };
        assert!(stopped.stale(), "a turn stopped by the person is interrupted too");
        assert!(!TurnPresence { started_at: Some(1), ..stopped }.stale(), "a running provider keeps it");
        assert!(!TurnPresence { running_children: true, ..stopped }.stale(), "so does detached work");
        assert!(!TurnPresence { ended: false, stopped: false, started_at: None, running_children: false }.stale());
    }

    #[test]
    fn only_an_ordinary_question_can_be_detached_for_an_update() {
        let plain = Question { choice: false, secret: false, routine_thread: false, saving: false };
        assert!(detachable_question(&plain));
        assert!(!detachable_question(&Question { choice: true, ..plain }), "a choice card still waits");
        assert!(!detachable_question(&Question { secret: true, ..plain }), "a secret still waits");
        assert!(!detachable_question(&Question { routine_thread: true, ..plain }), "a routine thread still waits");
        assert!(!detachable_question(&Question { saving: true, ..plain }), "an answer being saved still waits");
    }

    #[test]
    fn a_background_task_ends_its_turn_without_a_continuation() {
        assert!(background_task_ends_turn(&BackgroundTurn { started_task: true, waiting: true }));
        assert!(!background_task_ends_turn(&BackgroundTurn { started_task: true, waiting: false }));
        assert!(!background_task_ends_turn(&BackgroundTurn { started_task: false, waiting: true }));
    }

    #[test]
    fn no_answer_notice_choice_depends_on_steps_background_backup_and_continuation() {
        let turn = |steps, background, has_backup, can_continue, teammate_update| NoAnswerTurn {
            steps,
            background,
            has_backup,
            can_continue,
            teammate_update,
        };
        assert_eq!(
            no_answer_action(&turn(3, false, false, true, false)),
            NoAnswer::ContinueCheck,
            "mobile-triage-18675: steps with a check left continue quietly"
        );
        assert_eq!(
            no_answer_action(&turn(3, false, false, false, false)),
            NoAnswer::CheckSteps,
            "no check left: the notice keeps the work"
        );
        assert_eq!(no_answer_action(&turn(0, false, true, false, false)), NoAnswer::BackupTakesOver);
        assert_eq!(no_answer_action(&turn(0, false, false, false, false)), NoAnswer::EndedWithNoAnswer);
        assert_eq!(
            no_answer_action(&turn(3, true, false, true, false)),
            NoAnswer::None,
            "background work waits for its own answer"
        );
        assert_eq!(no_answer_action(&turn(0, true, true, false, false)), NoAnswer::None);
        assert_eq!(
            no_answer_action(&turn(2, false, true, true, true)),
            NoAnswer::None,
            "triage-17362: a teammate's update needs no answer, so it neither notices nor runs again"
        );
    }

    #[test]
    fn a_text_only_continuation_stops_after_its_message() {
        assert!(
            continuation_status_only(false, Some("Still pending: the file is not ready yet.")),
            "a status the next check would only repeat ends the chain"
        );
        assert!(
            !continuation_status_only(false, Some("Next, I'll write the report file.")),
            "a named next step continues"
        );
        assert!(!continuation_status_only(true, Some("Still pending.")), "tool work continues");
        assert!(!continuation_status_only(false, None), "an empty turn keeps its own rule");
        assert!(!continuation_status_only(false, Some("   ")), "no text, no stop");
    }

    #[test]
    fn a_quiet_compaction_is_not_a_no_answer_failure() {
        assert!(compaction_no_answer(true, false), "the compaction line is the answer");
        assert!(!compaction_no_answer(true, true), "a real answer is judged as usual");
        assert!(!compaction_no_answer(false, false), "an ordinary quiet turn keeps the rule");
        assert!(!compaction_no_answer(false, true));
    }

    #[test]
    fn a_gemini_turn_that_used_tools_did_not_run_without_them() {
        assert!(slow_tools_not_failure("gemini", true), "slow tools still loaded");
        assert!(slow_tools_not_failure("antigravity", true), "its registry id is Gemini too");
        assert!(!slow_tools_not_failure("gemini", false), "no tool call means no tools were used");
        assert!(!slow_tools_not_failure("claude", true), "other backends keep the no-answer rule");
        assert!(!slow_tools_not_failure("codex", true));
    }

    #[test]
    fn a_steer_that_arrives_before_the_session_waits_for_the_session_not_the_turn() {
        assert_eq!(steer_during_start(SteerStage::BetweenTurns, false), SteerTiming::Wait);
        assert_eq!(steer_during_start(SteerStage::BetweenTurns, true), SteerTiming::Wait);
        assert_eq!(steer_during_start(SteerStage::Starting, false), SteerTiming::HoldForSession);
        assert_eq!(steer_during_start(SteerStage::Starting, true), SteerTiming::Now);
    }

    #[test]
    fn antigravity_needs_its_first_update_but_other_backends_do_not() {
        assert!(!steer_ready("antigravity", false));
        assert!(steer_ready("antigravity", true));
        for backend in ["claude", "grok", "codex", "pi", "gemini"] {
            assert!(steer_ready(backend, false), "{backend} takes a steer at once");
        }
    }

    #[test]
    fn only_a_still_running_provider_can_take_a_message_after_a_stop() {
        assert!(steer_after_stop(true, true));
        assert!(!steer_after_stop(true, false), "a provider that stopped cannot be steered");
        assert!(!steer_after_stop(false, true), "no stop to reconcile");
    }

    #[test]
    fn a_hung_tool_ends_the_turn_only_at_the_bound_and_keeps_cards_answerable() {
        let limit = Duration::from_mins(30);
        assert_eq!(hung_outcome(limit - Duration::from_millis(1), limit, true), HungOutcome::KeepWaiting);
        assert_eq!(hung_outcome(Duration::ZERO, limit, false), HungOutcome::KeepWaiting);
        assert_eq!(hung_outcome(limit, limit, false), HungOutcome::End { detach_cards: false });
        assert_eq!(hung_outcome(limit * 2, limit, true), HungOutcome::End { detach_cards: true });
    }

    #[test]
    fn a_dead_claude_with_live_children_gets_one_recovery_turn() {
        assert!(recovery_after_exit(true, true, false));
        assert!(!recovery_after_exit(false, true, false), "no live work to resume");
        assert!(!recovery_after_exit(true, false, false), "no background work to recover");
        assert!(!recovery_after_exit(true, true, true), "it is already announced");
    }

    #[test]
    fn a_busy_step_admits_only_the_persons_own_message() {
        assert!(interrupt_allowed("bot", false, false), "an idle step takes any message");
        assert!(interrupt_allowed("", true, true), "the person reaches a busy agent at once");
        assert!(interrupt_allowed("slack", true, true), "a person in a channel is still the person");
        assert!(!interrupt_allowed("bot", false, true), "a teammate waits");
        assert!(!interrupt_allowed("routine", false, true), "a routine waits");
        assert!(!interrupt_allowed("scheduled_task", true, true), "a scheduled message is not the person");
    }

    #[test]
    fn a_late_message_is_requeued_only_when_a_busy_turn_lost_its_session() {
        assert_eq!(late_message_action(true, true), LateMessage::Requeue, "the busy turn can no longer deliver it");
        assert_eq!(late_message_action(true, false), LateMessage::Deliver, "an idle bot takes the next turn");
        assert_eq!(late_message_action(false, true), LateMessage::Deliver, "a self-continued reply reaches the chat");
        assert_eq!(late_message_action(false, false), LateMessage::Deliver);
    }

    #[test]
    fn a_background_answer_is_shown_once() {
        assert_eq!(background_answer_seen("done", false), BackgroundAnswer::Show);
        assert_eq!(background_answer_seen("done", true), BackgroundAnswer::Skip);
        assert_eq!(background_answer_seen("  ", false), BackgroundAnswer::Skip, "no answer to show");
    }

    #[test]
    fn a_provider_that_stopped_says_so_and_offers_a_resend() {
        let plain = stopped_before_answer("");
        assert!(plain.contains("stopped before it answered") && plain.contains("Send your message again"));
        assert!(!plain.contains("()"), "no empty parentheses");
        let named = stopped_before_answer(" session closed ");
        assert!(named.contains("(session closed)"), "the reason is kept when there is one");
    }

    #[test]
    fn a_provider_retry_is_a_warning_but_a_stop_is_an_error() {
        assert!(retry_is_warning("The provider failed this request 3 times; it will try again"));
        assert!(!retry_is_warning("Stopped."));
        assert!(!retry_is_warning("The agent declined to continue."));
    }

    #[test]
    fn a_turn_with_steps_but_no_text_gets_one_plain_note() {
        assert_eq!(no_answer_note(3, false, false), Some(NO_ANSWER_AFTER_STEPS));
        assert_eq!(no_answer_note(3, false, true), None, "the CheckSteps note is not posted twice");
        assert_eq!(no_answer_note(3, true, false), None, "an answer was written");
        assert_eq!(no_answer_note(0, false, false), None, "no steps: another rule decides");
    }

    #[test]
    fn only_a_settled_turn_drops_its_stale_waiting_line() {
        assert!(clear_stale_waiting("Waiting for background work… 4s", true));
        assert!(clear_stale_waiting(" waiting for the agent", true), "case and leading space don't hide it");
        assert!(!clear_stale_waiting("Waiting for background work… 4s", false), "a running turn still waits");
        assert!(!clear_stale_waiting("Writing a reply…", true), "ordinary activity is left to the turn-end reset");
    }

    #[test]
    fn a_retry_warning_is_cleared_once_the_agent_answers() {
        let retry = "The provider failed this request 3 times; it will try again";
        assert!(retry_cleared(retry, true));
        assert!(!retry_cleared(retry, false), "a silent turn keeps the warning");
        assert!(!retry_cleared("Stopped.", true), "a real stop stays on screen");
        assert!(!retry_cleared("The agent declined to continue.", true));
    }
}
