//! One actor per bot. It owns the bot's ACP process and session, runs turns one
//! at a time, and maps ACP `session/update`s onto transcript entries.
//!
//! Chat model (from Grok Bot): the chat only shows user messages, the *final*
//! agent message of each turn, permission cards and notices. Narration between
//! tool calls, thoughts, tool calls and plans are trace entries shown in the
//! "full conversation" sheet, and surface live as the activity line and the
//! working steps a chat unfolds.
//!
//! Context (from Grok Bot too): the bot's instructions and memory are a frozen
//! snapshot per session and compaction epoch (`context`), finished turns feed
//! its dreaming (`memory`), messages sent while it works are folded into
//! its next turn, and a turn cut off by a host restart is resumed.
//!
//! Lanes: besides its own chat, a bot talks in group chats (turns in its main session,
//! written to the group's transcript; see `group`). A routine run talks in its chat
//! from a session of its own (see `session`).

mod approval_age;
pub(crate) mod approval_visibility;
mod background_work;
mod channel_input;
mod cmd;
mod codex_features;
mod codex_names;
mod compaction;
mod fallback;
mod fast_mode;
pub(crate) mod file_history;
mod files;
pub(crate) mod folders;
mod idle_progress;
mod launch;
mod lifecycle;
mod mcp_start;
mod memory_rules;
mod model_override;
mod modes;
mod native_revocation;
mod outcome;
pub(crate) mod pause;
mod pi_tools;
mod plan_continuation;
mod proactive;
#[cfg(test)]
mod proactive_tests;
mod queue;
#[cfg(test)]
mod queue_tests;
mod reconfigure;
mod refuse;
mod request_control;
mod results;
mod self_check;
mod session;
mod skill_use;
mod spend;
mod stall;
mod steer;
mod team_rules;
mod tool_entry;
mod turn;
mod turn_rules;
mod unsaved;
mod updates;
mod user_input;
mod verdict;
mod verify;
mod watchdog;

pub use cmd::Cmd;
use cmd::Queued;
pub use compaction::{
    context_window, load_before_expiry, load_prompt_cache, offers_threshold, save_before_expiry, save_prompt_cache,
};
pub(crate) use launch::{launch_commands, select_model, start_agent, start_first, system_prompt};
pub(crate) use results::recover_results;
pub(crate) use tool_entry::diff_summary;
// Pure steering rule, shared with the team tools so a teammate's message cannot interrupt a busy step.
pub(crate) use turn_rules::interrupt_allowed;

use crate::agent::acp::{self, Acp, Incoming};
use crate::agent::config::FastModeSupport;
use crate::chat::context::{Identity, Snapshot};
use crate::chat::group::GroupTurn;
use crate::chat::memory;
use crate::hub::{BotStatus, Hub};
use crate::store::{BotConfig, Entry, EntryKind, Lane, now_ms};
use anyhow::{Result, anyhow};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// How a notice renders in the chat (wire values: `info` / `error`).
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum NoticeStyle {
    Info,
    Error,
}

pub struct BotHandle {
    pub tx: mpsc::UnboundedSender<Cmd>,
    /// The actor task; it kills its agent process on the way out.
    pub task: tokio::task::JoinHandle<()>,
}

pub fn spawn(hub: Arc<Hub>, base: BotConfig) -> BotHandle {
    spawn_inner(hub, base, true)
}

/// A second actor for one routine run: no shared queue with the bot's chat and no main-turn resume.
pub fn spawn_side(hub: Arc<Hub>, base: BotConfig) -> BotHandle {
    spawn_inner(hub, base, false)
}

fn spawn_inner(hub: Arc<Hub>, base: BotConfig, resume: bool) -> BotHandle {
    let (tx, rx) = mpsc::unbounded_channel();
    let session_id = hub.store.bot(&base.id).ok().flatten().and_then(|b| b.session_id);
    // The agent its main session runs on: one of its fallbacks, if it was on one when the host stopped.
    let cfg = fallback::resume_step(&hub, &base);
    // A turn the previous host process never finished (crash, update, restart), unless
    // it's stale: an hour-old task is more likely unwanted than awaited (gawkbot's rule).
    // A side conversation's turn is marked `<started>	<side>` (see `Actor::set_inflight`).
    let interrupted = resume.then(|| hub.store.kv_get(&inflight_key(&cfg.id))).flatten().and_then(|v| {
        let (started, side) = v.split_once('\t').map_or((v.as_str(), None), |(at, side)| (at, Some(side)));
        let started: i64 = started.parse().ok()?;
        (now_ms() - started < STALE_RESUME_MS)
            .then(|| side.map_or_else(|| Lane::main(&cfg.id), |side| Lane::in_thread(&cfg.id, side)))
    });
    let dreamer = memory::spawn_dreamer(hub.clone(), cfg.id.clone());
    let lane = Lane::main(&cfg.id);
    let fast_support = FastModeSupport::from_stored(hub.store.kv_get(&fast_mode::stored_key(&cfg.id)).as_deref());
    let support = fast_support.clone();
    hub.set_runtime(&cfg.id, |r| r.fast_mode = support);
    let actor = Actor {
        hub,
        base,
        cfg,
        conn: None,
        session_id,
        run_sessions: HashMap::new(),
        lane,
        turn_session: None,
        active_group: None,
        active_routine: None,
        routine_deadline: None,
        routine_timed_out: false,
        routine_completion: None,
        session_fresh: false,
        thread_intro: None,
        profile_resend: HashSet::new(),
        compacting: None,
        raw_prompt: false,
        handoff: None,
        compaction_notice: None,
        applied_system: HashMap::new(),
        dreamer,
        turn_text: None,
        turn_entries: Vec::new(),
        turn_call: None,
        turn_memory_revision: String::new(),
        announce: None,
        first_prompt: None,
        turn: None,
        queue: VecDeque::new(),
        steers_in_flight: HashMap::new(),
        /// A steer held while this turn opened its session, going out as soon as the session exists (v0.78.0).
        deferred_steer: None,
        held_done: None,
        active_request: None,
        turn_model: None,
        reply_hops: None,
        active_prompt: false,
        proactive_turn: false,
        prompt_call: None,
        seg: Seg::None,
        tools: HashMap::new(),
        watchdog: watchdog::Watchdog::default(),
        plan_entry: None,
        marker_answer: false,
        last_text: None,
        sent: Vec::new(),
        reacted: Reacted::No,
        joined: false,
        files: files::FileShares::default(),
        perms: HashMap::new(),
        waiting: approval_age::Waiting::default(),
        continuation: 0,
        self_checks: 0,
        self_check_request: None,
        self_check: None,
        checking: false,
        cut_off_continued: false,
        pending_result_entries: Vec::new(),
        stop_requested: false,
        cancel_deadline: None,
        exit_tail: None,
        tools_changed: false,
        mcp_tools_retry_at: None,
        mcp_tools_retry_wait: mcp_start::MCP_TOOLS_RETRY,
        restart_after_turn: false,
        stop_process_after_turn: false,
        stop_owner_after_turn: false,
        fast_support,
        idle_checked: Instant::now(),
        loop_guard: stall::LoopGuard::default(),
        relay: fallback::Relay::default(),
        task_started: false,
        external_chat: false,
        request_attempts: HashMap::new(),
        request_last_result: HashMap::new(),
        detached_questions: HashMap::new(),
        no_answer_empty: false,
        no_answer_noticed: false,
        retry_warning: None,
        turn_replayed_result: false,
        resume_after_restart: false,
        resume_previous_answer: None,
        background_children: false,
        recovery_announced: false,
        /// A turn whose end could not be saved (a full disk). It ends as interrupted the next time
        /// a write succeeds, so the chat keeps no running answer forever. OpenBot 0.84.0 (#22579).
        unsaved_turn_end: None,
    };
    let task = tokio::spawn(actor.run(rx, interrupted));
    BotHandle { tx, task }
}

/// What the agent can do with sessions besides creating them.
// Each flag is one capability the agent advertised at `initialize`, independent of the others.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy)]
struct SessionCaps {
    /// The request that opens a session the agent isn't holding, when it can: `session/load`, whose replay is thrown
    /// away as the host keeps the chat itself, or `session/resume` on an agent without it.
    reopen: Option<&'static str>,
    /// `session/close`: an idle session can be released while the agent keeps running.
    close: bool,
    /// ACP `systemPrompt`: instructions on `session/new` and `load` that the agent keeps at system level.
    system_prompt: bool,
    /// ACP `additionalDirectories`: folders outside `cwd` the agent may work in (its memory folders and
    /// what the person granted it in a chat).
    additional_directories: bool,
    /// `_session/steering` (not in ACP v1 yet): a message joins the running turn (see `steer`).
    steering: bool,
}

/// How the bot's instructions (identity and memory) reach the agent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Instructions {
    /// Claude's adapter: `_meta.systemPrompt`, swapped in by loading the session again.
    ClaudeMeta,
    /// ACP `systemPrompt` (append), which the agent keeps across compaction.
    SystemPrompt,
    /// A `<bot-profile>` block before the first message, sent again after a compaction.
    FirstMessage,
}

/// Which adapter answered `initialize`, where Codync treats it apart from the others.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Adapter {
    /// claude-agent-acp: takes `_meta.systemPrompt` and `_meta.claudeCode.options`, and `/compact <instructions>`.
    Claude,
    /// codex-acp: `/compact` (its keep-list is in `CODEX_CONFIG`).
    Codex,
    /// pi-acp: no `/compact`, so the keep-list goes as a hidden prompt (OpenBot 0.77.0).
    Pi,
    Other,
}

#[allow(clippy::struct_excessive_bools, reason = "independent facts about the agent process")]
pub(crate) struct Conn {
    pub(crate) acp: Arc<Acp>,
    pub(crate) rx: mpsc::UnboundedReceiver<Incoming>,
    sessions: SessionCaps,
    pub(crate) adapter: Adapter,
    /// An OpenCode older than 2, which never ends a turn its model refused: `start_first` keeps it as a last resort.
    superseded: bool,
    /// Sessions already created or loaded in this process, and when each was last used.
    loaded: HashMap<String, Instant>,
    allocation_uncertain: bool,
    pending_models: HashMap<String, Value>,
    /// A finished routine run's session it couldn't close is still open, with its MCP servers (`release_spent`).
    spent: bool,
    started: Instant,
    /// A `session/new` or `session/load` is waiting for its answer. Still set when a routine's time limit cut it short:
    /// the agent may then open that session, tools and all, under an id the host never learns (`drop_unanswered`).
    opening: bool,
    /// Each live session's Fast mode option, as the agent last listed it.
    fast_options: HashMap<String, Value>,
    /// Each live session's config options, as the agent last listed them: a step's model switch reads the
    /// model option's id from here.
    config_options: HashMap<String, Value>,
    /// Each live session's modes, as the agent last listed them, and the sessions already switched to the bot's.
    modes: HashMap<String, crate::agent::modes::Modes>,
    mode_set: HashSet<String>,
    /// Codync's MCP servers each session knows by another name (`codex_names`), as it was created or loaded with.
    renamed: HashMap<String, codex_names::Renamed>,
    /// The agent reports compactions (`compaction_update`); until it does, a fall in usage stands in for them.
    reports_compaction: bool,
    /// Each session's context use and window size at its last `usage_update`.
    usage: HashMap<String, (u64, u64)>,
}

impl Conn {
    pub(crate) fn instructions(&self) -> Instructions {
        // Claude's adapter rebuilds the standard field without the `_meta` object's options, so Claude stays on it.
        if self.adapter == Adapter::Claude {
            Instructions::ClaudeMeta
        } else if self.sessions.system_prompt {
            Instructions::SystemPrompt
        } else {
            Instructions::FirstMessage
        }
    }
}

/// What came of the bot's `react` on the user's message this turn.
#[derive(Default)]
enum Reacted {
    #[default]
    No,
    /// The emoji is on the message.
    With(String),
    /// Refused to keep reactions rare: the bot meant to answer with one, so it says nothing.
    Refused,
}

#[derive(Clone, Copy, PartialEq)]
enum SegKind {
    Text,
    Thought,
}

enum Seg {
    None,
    Open { kind: SegKind, entry_id: String, buf: String, flushed: Instant, dirty: bool },
    /// Text that may still turn out to be nothing but the no-update marker: held back until it
    /// either grows into a real answer or the turn ends (OpenBot 0.86.0).
    Held { buf: String },
}

// These flags describe independent actor concerns, not interchangeable states.
#[allow(clippy::struct_excessive_bools)]
struct Actor {
    hub: Arc<Hub>,
    /// The bot as the user set it up.
    base: BotConfig,
    /// The bot as the agent it runs on now sees it: `base`, or one of its fallbacks (`agent::fallback::effective`).
    cfg: BotConfig,
    conn: Option<Conn>,
    /// The main session: the bot's own chat and its group turns.
    session_id: Option<String>,
    /// Routine run slot -> the run's session (loaded from kv on first use).
    run_sessions: HashMap<String, String>,
    /// Where the current (or last) turn talks; entries go there.
    lane: Lane,
    /// The session the current turn prompts.
    turn_session: Option<String>,
    /// True until the first prompt of a new ACP session has been sent.
    session_fresh: bool,
    /// Told on the first message of a side conversation's new session: what it is (see `Actor::thread_intro`).
    thread_intro: Option<(String, String)>,
    active_group: Option<GroupTurn>,
    active_routine: Option<String>,
    routine_deadline: Option<Instant>,
    routine_timed_out: bool,
    routine_completion: Option<RoutineCompletion>,
    /// Sessions that compacted away the `<bot-profile>` their first message carried; their next prompt carries
    /// a fresh one.
    profile_resend: HashSet<String>,
    /// The running turn is a compaction the host started (`Some(true)` while the user is away).
    compacting: Option<bool>,
    /// The next prompt goes as it is: a command such as `/compact`, with nothing put before or after it.
    raw_prompt: bool,
    /// What the next prompt carries from the conversation it starts over from.
    handoff: Option<String>,
    /// The chat line of the last compaction, which a late summary fills in.
    compaction_notice: Option<String>,
    /// Session -> the instructions this process last handed Claude as its system prompt.
    applied_system: HashMap<String, String>,
    dreamer: mpsc::UnboundedSender<memory::DreamEvent>,
    /// The user's words for this turn (None for a hidden turn or one not from the user); feeds memory.
    turn_text: Option<String>,
    /// The user messages this turn answers (none when it isn't the user's).
    turn_entries: Vec<String>,
    /// The voice call this turn answers while it lasts: its replies carry it (`chat::calls`).
    turn_call: Option<String>,
    /// The memory change this turn's notice told the agent about (see `memory::change_notice`).
    turn_memory_revision: String,
    /// A profile update this turn carried, recorded once the agent got it.
    announce: Option<(Snapshot, Identity)>,
    /// The snapshot of a new session's first prompt, marked delivered once the agent answered it.
    first_prompt: Option<Snapshot>,
    turn: Option<i64>,
    queue: VecDeque<Queued>,
    /// Queued messages handed to the agent to join the running turn, by entry id, until it answers (`steer`).
    steers_in_flight: HashMap<String, steer::InFlight>,
    /// A message held until the running turn's session opens, then handed to the agent (OpenBot v0.78.0).
    deferred_steer: Option<String>,
    /// How the running turn ended, while the agent still owes an answer to a steer (`turn_ended`).
    held_done: Option<Done>,
    active_request: Option<crate::chat::team::BotRequest>,
    /// The session the last flow step switched to its link's model, to put the bot's own back first.
    turn_model: Option<String>,
    /// During a turn that takes bot replies: the hops of their chain (see `chat::team::BotReply`).
    reply_hops: Option<u8>,
    /// The running turn is one the host started, with no message of the user's (`Cmd::Prompt`).
    active_prompt: bool,
    /// Scheduled output stays private until the turn finishes with useful news.
    proactive_turn: bool,
    /// The call the next host-started turn opens (`Cmd::Prompt`), whose replies are that call's.
    prompt_call: Option<String>,
    seg: Seg,
    tools: HashMap<String, String>,
    /// Watches the running turn for tool loops and silence.
    watchdog: watchdog::Watchdog,
    plan_entry: Option<String>,
    /// Held text that turned out to be only the no-update marker: the turn answered nothing
    /// (OpenBot 0.86.0, `dropNoUpdateAnswers`).
    marker_answer: bool,
    /// What it wrote last this turn, since its last `send_message` or `react`.
    last_text: Option<String>,
    /// Messages the bot sent the user this turn (`send_message`); none: its last text is the reply.
    sent: Vec<String>,
    /// The bot's `react` this turn; with no message sent, it is the reply.
    reacted: Reacted,
    /// A steered message joined this turn: its last text is a reply even after a `send_message` or `react`.
    // ponytail: the host can't tell which message a send answered, so a closing note after one shows too; a bubble too
    // many beats a reply lost.
    joined: bool,
    files: files::FileShares,
    /// permission entry id -> who waits for the answer
    perms: HashMap<String, updates::Answer>,
    /// How long each open approval card has waited.
    waiting: approval_age::Waiting,
    /// Continuations from a pause card in a row, counting the running turn (0 for any other turn).
    continuation: u32,
    /// Bounded completion checks already run for the current request (OpenBot 0.74.0).
    self_checks: u32,
    /// The person's request, carried unchanged through the checks of one request.
    self_check_request: Option<String>,
    /// A check to run as the next hidden turn once this one has finished (`self_check`).
    self_check: Option<self_check::SelfCheck>,
    /// This turn is an automatic continuation (a bounded check) rather than the person's message.
    checking: bool,
    /// This request already had its one continuation for a cut-off answer (OpenBot triage-20103).
    cut_off_continued: bool,
    /// The person's messages a cut-off continuation still answers: its result lands on them, so a
    /// continued answer is not lost with the attempt that was cut off (OpenBot triage-20103).
    pending_result_entries: Vec<String>,
    stop_requested: bool,
    /// A cancelled turn still running past this stops its agent process.
    cancel_deadline: Option<Instant>,
    /// Last stderr lines of an agent process that just exited.
    exit_tail: Option<String>,
    /// Connectors changed: restart the agent before the next turn so the
    /// session is resumed with the new MCP servers.
    tools_changed: bool,
    /// When a Claude session that lost an MCP app may try to get its tools back (`mcp_start`).
    mcp_tools_retry_at: Option<Instant>,
    /// How long that next retry waits: one minute, doubling to 30.
    mcp_tools_retry_wait: Duration,
    /// A change that restarts the agent (`restart_agent`) came during a turn: it restarts once the turn ends.
    restart_after_turn: bool,
    /// A saved provider waits for a running turn to stop, then only the process restarts.
    stop_process_after_turn: bool,
    /// Stop releases the native execution owner but keeps resumable conversation ids.
    stop_owner_after_turn: bool,
    /// What the agent says about Fast mode; clients see it in the bot's runtime.
    fast_support: FastModeSupport,
    /// When idle sessions and agents were last looked for.
    idle_checked: Instant,
    /// Stops the running turn when it keeps failing the same tool call (see `stall`).
    loop_guard: stall::LoopGuard,
    /// The running turn's place in the fallback chain (see `fallback`).
    relay: fallback::Relay,
    /// The running turn started a long task that does its own work, so its end needs no continuation note.
    task_started: bool,
    /// The messages this turn answers came from an external chat (WhatsApp, Slack, Telegram, Discord…).
    external_chat: bool,
    /// Teammate requests already tried, by request id, so a brief failure is retried once and no more.
    request_attempts: HashMap<String, u32>,
    /// The last result of a teammate request, by request id, to recognize a repeated identical result.
    request_last_result: HashMap<String, team_rules::ResultFingerprint>,
    /// Questions detached while a provider update or restart waited: the card stays open and the answer later arrives
    /// as a new message (OpenBot nightly triage-12975).
    detached_questions: HashMap<String, DetachedQuestion>,
    /// The turn is being handed to a backup because it wrote no answer: say that, not a generic failure.
    no_answer_empty: bool,
    /// The CheckSteps note for this turn is already in the chat; a retry or replay must not post it again.
    no_answer_noticed: bool,
    /// A retry warning notice still in the chat, with its text, cleared when a later answer arrives.
    retry_warning: Option<(String, String)>,
    /// The messages this turn answers include a teammate result that restart recovery gave again after its
    /// provider turn had started (OpenBot nightly triage-14330). An empty replay then ends quietly.
    turn_replayed_result: bool,
    /// This turn is the hidden resume after a host restart (OpenBot triage-17984): an answer identical to
    /// the one already in the chat is kept once, not appended again.
    resume_after_restart: bool,
    /// The answer (a draft or a final one) already in the chat when a restart resumed the turn: its
    /// entry id and text, so a repeated answer leaves that one copy final.
    resume_previous_answer: Option<(String, String)>,
    /// The turn left work running detached, so a process exit needs a recovery turn (triage-15555).
    background_children: bool,
    /// The recovery turn for this user request was already scheduled, so an exit cannot start another.
    recovery_announced: bool,
    /// A turn whose end could not be saved (a full disk). It ends as interrupted the next time a
    /// write succeeds, so the chat keeps no running answer forever. OpenBot 0.84.0 (#22579).
    unsaved_turn_end: Option<unsaved::UnsavedTurnEnd>,
}

struct DetachedQuestion {
    question: String,
}

struct RoutineCompletion {
    id: String,
    status: crate::routines::Status,
    detail: Option<String>,
    text: Option<String>,
    /// It hit its time limit, so it isn't tried again on its own.
    timed_out: bool,
}

type Done = Result<Value>;

impl Actor {
    /// The running turn is over, with every steer answered (`turn_ended`): it finishes or goes on with the next agent.
    async fn on_turn_done(&mut self, done: Done, done_tx: &mpsc::UnboundedSender<Done>) {
        let done = self.verified(done).await;
        // Updates sent before the prompt response are already queued; apply them first.
        while let Some(inc) = self.conn.as_mut().and_then(|c| c.rx.try_recv().ok()) {
            self.on_incoming(Some(inc)).await;
        }
        // OpenBot nightly triage-13142: a completed own-chat turn with steps but no text says so and keeps its work;
        // one that did nothing is handed to the backup model; a turn that started background work is left alone.
        // mobile-triage-18675: a turn with steps continues through the bounded check instead, and the notice only
        // shows when no continuation starts.
        let done = match self.no_answer_decision(&done).await {
            Some(turn_rules::NoAnswer::ContinueCheck) => {
                let request = self.turn_text.clone().or_else(|| self.self_check_request.clone()).unwrap_or_default();
                let steps = self.self_check_steps();
                self.schedule_self_check(request, steps, String::new(), false);
                done
            }
            Some(turn_rules::NoAnswer::BackupTakesOver) => {
                self.no_answer_empty = true;
                Err(acp::Failure::error(acp::FailureKind::Exited, "the agent ended its turn with no answer"))
            }
            Some(action @ (turn_rules::NoAnswer::CheckSteps | turn_rules::NoAnswer::EndedWithNoAnswer)) => {
                let steps = self.watchdog.tool_calls();
                let text = if action == turn_rules::NoAnswer::CheckSteps {
                    turn_rules::no_answer_note(steps, self.has_written_answer(), self.no_answer_noticed)
                } else {
                    (!self.no_answer_noticed).then_some(turn_rules::NO_ANSWER_EMPTY)
                };
                if let Some(text) = text {
                    self.notice(text, NoticeStyle::Info);
                    self.no_answer_noticed = true;
                }
                done
            }
            _ => done,
        };
        // A brief provider failure on a teammate's request is retried once before reporting it as blocked
        // (OpenBot nightly triage-13054).
        if let Err(error) = &done
            && self.active_request.is_some()
            && self.retry_teammate_request(error, done_tx).await
        {
            return;
        }
        if let Err(error) = &done
            && self.fall_back(error, done_tx).await
        {
            return;
        }
        let (session, routine) = (self.turn_session.clone(), self.active_routine.is_some());
        let failed = done.as_ref().is_err_and(acp::may_end_session);
        // Kept while `finish_turn` clears the runtime, for the time a Claude agent waits on background work.
        let started = self.hub.runtime(&self.id()).started_at;
        self.finish_turn(&done);
        // A tool-using turn with an answer may be checked once more for unfinished parts of the request.
        if let Some(check) = self.self_check.take() {
            self.start_self_check(check, done_tx).await;
        }
        match session {
            Some(sid) if routine => self.release_spent(&sid).await,
            Some(sid) if failed => self.close_reopenable(&sid).await,
            _ => {}
        }
        self.stop_spent().await;
        self.next_in_queue(done_tx).await;
        // openbot triage-20148: a routine run closes its own session when the run ends, which stops the
        // work the provider still ran. It must not announce a wait row in the bot's chat: nothing
        // would ever close that row again, so it stayed until a restart.
        if !routine {
            self.note_background_wait(started).await;
        }
    }

    /// `interrupted`: the previous host process stopped a turn in the bot's chat; resume it first.
    async fn run(mut self, mut rx: mpsc::UnboundedReceiver<Cmd>, interrupted: Option<Lane>) {
        let (done_tx, mut done_rx) = mpsc::unbounded_channel::<Done>();
        let mut flush_tick = tokio::time::interval(Duration::from_millis(300));
        if let Some(run) = self.hub.routines.recovery(&self.cfg.id) {
            self.active_routine = Some(run.id.clone());
            self.routine_deadline = Some(Instant::now() + self.hub.routines.timeout(&run.id));
            self.resume_interrupted(Lane::main(&self.cfg.id), &done_tx).await;
        } else if let Some(lane) = interrupted {
            self.resume_interrupted(lane, &done_tx).await;
        }
        loop {
            tokio::select! {
                cmd = rx.recv() => {
                    let Some(cmd) = cmd else { break };
                    if !self.on_cmd(cmd, &done_tx).await { break }
                }
                Some(file) = self.files.rx.recv() => self.finish_file(file),
                inc = recv_incoming(&mut self.conn) => self.on_incoming(inc).await,
                Some(done) = done_rx.recv() => self.turn_ended(done, &done_tx).await,
                _ = flush_tick.tick() => {
                    self.flush(false);
                    self.expire_abandoned().await;
                    self.age_approvals().await;
                    if self.routine_completion.is_some() && self.retry_routine_completion() {
                        self.set_inflight(false);
                        self.next_in_queue(&done_tx).await;
                    }
                    if self.active_routine.is_some() && self.turn.is_some() && self.routine_deadline.is_some_and(|deadline| Instant::now() >= deadline) && !self.routine_timed_out {
                        self.routine_timed_out = true;
                        self.cancel_turn().await;
                    }
                    // The agent ignored the cancel: stop its process so the bot is free again.
                    if self.turn.is_some() && self.cancel_deadline.is_some_and(|deadline| Instant::now() >= deadline) {
                        self.cancel_deadline = None;
                        if let Some(c) = self.conn.take() { c.acp.kill().await; }
                        // openbot triage-17990: Claude, Gemini and OpenCode can end a turn without telling
                        // the host, so Stop asks and the dead process never answers. End the turn here
                        // instead of leaving it "working" until a restart; the next message starts at once.
                        self.end_hung_turn(&done_tx, false).await;
                    }
                    self.check_stall(&done_tx).await;
                    self.settle_stale_turn(&done_tx).await;
                    self.release_idle().await;
                    // The idle check may have queued a compaction.
                    if self.turn.is_none() && !self.queue.is_empty() {
                        self.next_in_queue(&done_tx).await;
                    }
                },
            }
        }
        self.files.cancel();
        self.hub.team.end_turn(&self.cfg.id);
        self.complete_request(Err(anyhow!("recipient shut down")), true);
        self.complete_group(Err(anyhow!("bot shut down")));
        if let Some(c) = self.conn.take() {
            c.acp.kill().await;
        }
    }

    fn id(&self) -> String {
        self.cfg.id.clone()
    }

    fn set_activity(&self, a: &str) {
        if self.hub.runtime(&self.cfg.id).activity != a {
            let a = a.to_owned();
            self.hub.set_runtime(&self.cfg.id, |r| {
                if r.status == BotStatus::Working {
                    r.activity = a;
                }
            });
        }
    }

    /// Adds an entry to the current lane, signed by this bot (a group shows who said it).
    fn add(&self, kind: EntryKind, turn: i64, data: Value) -> Option<Entry> {
        self.add_in(&self.lane, kind, turn, data)
    }

    /// The same entry in an explicit lane. A chat-app approval card uses the agent's main chat
    /// while its turn still runs in the messaging thread (see `approval_visibility`).
    fn add_in(&self, lane: &Lane, kind: EntryKind, turn: i64, mut data: Value) -> Option<Entry> {
        data["author"] = self.cfg.id.clone().into();
        if self.proactive_turn && proactive::internal_step(kind) {
            data["internal"] = true.into();
        }
        // An internal result between teammates is never a message for a contact in an external chat. Only text the
        // agent wrote for that contact is posted; a teammate-only turn gets no public bubble or working line here
        // (OpenBot nightly triage-13131).
        if team_rules::internal_teammate_result(self.external_chat, self.active_request.is_some())
            && matches!(kind, EntryKind::Agent | EntryKind::Notice)
        {
            data["internal"] = true.into();
        }
        if matches!(kind, EntryKind::Agent) && data["final"] == true && self.lane.thread.is_some() {
            // Direct messages have no later finalization step to record their origin.
            data["routineRunId"] = json!(self.active_routine);
        }
        if let (EntryKind::Agent, Some(call)) = (kind, &self.turn_call) {
            data["call"] = call.clone().into();
        }
        self.hub.add_entry(lane, kind, turn, &data)
    }

    /// A notice in the running turn's lane (or the bot's own chat between turns).
    fn notice(&self, text: &str, style: NoticeStyle) {
        let _ = self.notice_entry(text, style);
    }

    /// The same notice, with its saved id so a later answer can take a retry warning out of the chat.
    fn notice_entry(&self, text: &str, style: NoticeStyle) -> Option<String> {
        let Some(turn) = self.turn else {
            let main = Lane::main(&self.cfg.id);
            let turn = self.hub.store.max_turn(&self.cfg.id);
            return self
                .hub
                .add_entry(&main, EntryKind::Notice, turn, &json!({"text": text, "style": style}))
                .map(|e| e.id);
        };
        self.add(EntryKind::Notice, turn, json!({"text": text, "style": style})).map(|e| e.id)
    }

    /// A notice in an explicit lane, for a turn that already ended: its lane and turn are known,
    /// even though no turn is running.
    pub(super) fn notice_in(&self, lane: &Lane, turn: i64, text: &str, style: NoticeStyle) -> Option<String> {
        self.add_in(lane, EntryKind::Notice, turn, json!({"text": text, "style": style})).map(|e| e.id)
    }

    /// The result a turn leaves on the person's message: what it answered, or that it ended without one.
    /// Whether it reached the disk: a full disk leaves the message without its result.
    pub(super) fn write_turn_result(&self, id: &str, state: &str, text: Option<&str>, stop_reason: &str) -> bool {
        let Some(mut entry) = self.hub.store.entry(id) else { return false };
        entry.data["turnResult"] = unsaved::turn_result(state, text, stop_reason);
        if self.hub.set_entry(id, &entry.data).is_none() {
            tracing::warn!(entry=%id,"User result attribution was not saved");
            return false;
        }
        true
    }
}

/// Told to a bot whose turn the previous host process cut off (Grok Bot's upgrade resume).
const RESUME_PROMPT: &str = "[Codync restarted on this computer and interrupted you mid-task. You've been resumed with your full conversation intact. Continue exactly where you left off and finish what you were doing. If your previous step already completed an action, do NOT repeat it — just carry on from there.]";

/// OpenBot nightly triage-15555: the process died while its subagents still ran, so one short turn says what
/// stopped and carries the unfinished work on in the same session.
const EXIT_RECOVERY_PROMPT: &str = "[Your previous process stopped while its background work was still running. In one short line, tell the user what stopped, then continue the unfinished work in this session. Do not repeat a step that already completed.]";
/// The chat line posted before that recovery turn, so the user knows why the agent speaks again.
const EXIT_RECOVERY_NOTICE: &str =
    "The agent stopped while its background work was still running. Picking that work up now…";

/// How long a cancelled turn may take to wind down before its agent process is stopped.
const CANCEL_GRACE: Duration = Duration::from_secs(15);

/// An interrupted turn older than this isn't resumed.
const STALE_RESUME_MS: i64 = 60 * 60 * 1000;

fn inflight_key(bot_id: &str) -> String {
    format!("turn.inflight.{bot_id}")
}

async fn recv_incoming(conn: &mut Option<Conn>) -> Option<Incoming> {
    match conn {
        Some(c) => c.rx.recv().await,
        None => std::future::pending().await,
    }
}
