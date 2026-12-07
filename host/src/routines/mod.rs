//! Durable bot routines, shared by API clients and the built-in MCP server.
mod calendar;
mod check;
pub mod compare;
pub mod pipeline;
mod planner;
mod templates;
pub mod webhook_log;
pub mod workbench;
mod workbench_pages;
pub use check::Checked;
mod editor;
pub mod events;
mod failed;
pub mod flow;
mod idle;
pub(crate) use editor::days_in_month;
pub use editor::{ScheduleDraft, preview as schedule_preview};
pub mod hooks;
use hooks::Refused;
mod mcp;
pub use mcp::{INSTRUCTIONS, call, tools};
mod outputs;
pub use outputs::Output;
mod retry;
mod runner;
mod schedule;
mod watch;
pub use runner::start;
pub use schedule::{Trigger, local_zone};

use crate::{
    LockExt,
    hub::Hub,
    store::{EntryKind, Lane, Store, now_ms},
};
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

const STATE_KEY: &str = "routines.v1";
const MAX_FINISHED_RUNS: usize = 1000;
/// What a routine does with the occurrences that came due while the host was away: record them
/// and drop them (`skip`), or run the newest one when the host comes back (`runOnce`).
pub const MISSED_POLICIES: [&str; 2] = ["skip", "runOnce"];
/// What a due run does while the daily token limit is used up: hold until it resets (`wait`),
/// or drop it (`skip`).
pub const LIMIT_POLICIES: [&str; 2] = ["wait", "skip"];
fn default_timeout() -> u64 {
    3600
}
fn default_missed_policy() -> String {
    "skip".into()
}
fn default_limit_policy() -> String {
    "wait".into()
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Routine {
    pub id: String,
    pub bot_id: String,
    pub name: String,
    pub instruction: String,
    pub triggers: Vec<Trigger>,
    pub enabled: bool,
    pub created_at: i64,
    pub updated_at: i64,
    pub next_runs: Vec<Option<i64>>,
    pub webhook_key: String,
    pub deleted: bool,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
    #[serde(default)]
    pub last_error: Option<String>,
    /// What each `watch` trigger last saw, by trigger position.
    #[serde(default)]
    pub watch: Vec<watch::WatchState>,
    /// Finished runs in a row that ran nothing that changes anything (`idle.rs`).
    #[serde(default)]
    pub idle_runs: u32,
    #[serde(default = "default_missed_policy")]
    pub missed_policy: String,
    #[serde(default = "default_limit_policy")]
    pub limit_policy: String,
    /// Where a workflow's last reply goes, if anywhere.
    #[serde(default)]
    pub outputs: Vec<Output>,
    /// Runs post in a thread of the bot's chat instead of its main one.
    #[serde(default)]
    pub thread: bool,
    /// The model this routine's runs use instead of the bot's (a template's parameter).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The routines this one starts when a run of it ends (`pipeline`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pipeline: Vec<pipeline::Link>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Pending,
    Starting,
    Running,
    Recovering,
    Succeeded,
    Failed,
    Interrupted,
    Cancelled,
}

impl Status {
    fn active(self) -> bool {
        matches!(self, Self::Pending | Self::Starting | Self::Running | Self::Recovering)
    }
    /// The run holds the bot's turn: starting, running, or resuming after a restart.
    fn in_turn(self) -> bool {
        matches!(self, Self::Starting | Self::Running | Self::Recovering)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    pub id: String,
    pub routine_id: String,
    pub bot_id: String,
    pub status: Status,
    pub created_at: i64,
    pub finished_at: Option<i64>,
    pub detail: Option<String>,
    pub event: Value,
    pub delivery_id: Option<String>,
    #[serde(default)]
    pub started_at: Option<i64>,
    /// The thread this run posts in, when its routine asked for one.
    #[serde(default)]
    pub thread_root: Option<String>,
    #[serde(default)]
    report_pending: bool,
    #[serde(default)]
    result: Option<String>,
    /// How many earlier tries of the same work failed before acting (`retry.rs`).
    #[serde(default)]
    pub attempt: u32,
    /// A queued retry waits until then.
    #[serde(default)]
    pub not_before: Option<i64>,
    /// This failed run is tried again automatically then.
    #[serde(default)]
    pub retry_at: Option<i64>,
    /// This failed run can be retried by the user, so it keeps its event until then.
    #[serde(default)]
    pub retryable: bool,
    /// A stable reason for a failure (`timeout`, `usage_limit`, `memory`…), for the history and its filters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure_code: Option<String>,
    /// The occurrence this run stands for, when its schedule named one: a run that started well
    /// after it ran late, and a skipped one names the occurrences it dropped.
    #[serde(default)]
    pub scheduled_for: Option<i64>,
    /// Occurrences that came due and did not run; the run's `status` says what happened to them.
    #[serde(default)]
    pub missed: Option<schedule::Missed>,
    /// The run's final reply, kept (bounded) for comparing runs; the chat has the full one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// Tokens the run's turns used, as the agent reported them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens: Option<u64>,
    /// What the run cost, when the agent reported a cost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_currency: Option<String>,
    /// The artifacts the bot created or changed while the run ran.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artifacts: Vec<compare::RunArtifact>,
    /// The upstream run of a pipeline that started this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pipeline: Option<pipeline::Origin>,
    /// The step this run is on, as its Live Activity shows it: 0-based, of `total`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<RunStep>,
    /// The person stopped this run from the app or notification: its outcome is a
    /// cancellation, and it is never retried automatically.
    #[serde(default)]
    pub cancelled: bool,
}

/// A run's measured progress through its steps, for the Live Activity's per-step bar.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RunStep {
    /// Steps finished (or under way), 0-based.
    pub index: u32,
    /// How many steps the run expects; 0 when it can't tell yet.
    pub total: u32,
    /// A short label of what the step is, or empty.
    #[serde(default)]
    pub label: String,
}

impl RunStep {
    /// 0…1 for the bar: the finished steps over the total, or a bounded approach while the
    /// total is still unknown, so the bar moves without ever claiming completion.
    pub fn progress(&self) -> f64 {
        if self.total > 0 {
            (f64::from(self.index) / f64::from(self.total)).clamp(0.0, 1.0)
        } else {
            0.15 + 0.75 * (f64::from(self.index) / (f64::from(self.index) + 3.0))
        }
    }

    /// The step a 0-based count of tools started stands for; total is 0 (unknown) until a run
    /// can say. `progress()` then approaches 0.9, and the end fills it.
    pub fn after_steps(steps: usize, label: &str) -> Self {
        #[allow(clippy::cast_possible_truncation)]
        Self { index: steps as u32, total: 0, label: label.to_owned() }
    }
}

impl Run {
    /// A retry still waiting for its time: it holds nothing up and nothing takes it yet.
    fn waiting(&self, now: i64) -> bool {
        self.status == Status::Pending && self.not_before.is_some_and(|at| at > now)
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
struct State {
    routines: Vec<Routine>,
    runs: Vec<Run>,
    /// Running pipeline steps whose pipeline was cancelled: their links skip when they end.
    #[serde(default)]
    cancelled_pipelines: Vec<String>,
}

pub struct Routines {
    state: Mutex<State>,
    /// How many runs each bot has in flight (at most `Hub::MAX_SIDE`).
    active: Mutex<std::collections::HashMap<String, usize>>,
    scheduler: Mutex<Option<tokio::task::JoinHandle<()>>>,
    stopping: std::sync::atomic::AtomicBool,
    /// Bumped whenever the webhook set the relay registers (`hooks()`) changes.
    hooks_rev: tokio::sync::watch::Sender<u64>,
    /// The routine flows running now (`flow`).
    flows: flow::Registry,
}

impl Default for Routines {
    fn default() -> Self {
        Self {
            state: Mutex::default(),
            active: Mutex::default(),
            scheduler: Mutex::default(),
            stopping: std::sync::atomic::AtomicBool::default(),
            hooks_rev: tokio::sync::watch::channel(0).0,
            flows: flow::Registry::default(),
        }
    }
}

/// One routine's public webhook as the cloud stores it.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Hook {
    pub id: String,
    pub key: String,
    pub enabled: bool,
}

fn hook_set(state: &State) -> Vec<Hook> {
    state
        .routines
        .iter()
        .filter(|r| !r.deleted && r.triggers.iter().any(|t| matches!(t, Trigger::Webhook | Trigger::Event { .. })))
        .map(|r| Hook { id: r.id.clone(), key: r.webhook_key.clone(), enabled: r.enabled })
        .collect()
}

fn webhook_key() -> String {
    format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple())
}

impl Routines {
    pub fn restore(&self, store: &Store) -> Result<()> {
        let mut state = match store.kv_read(STATE_KEY)? {
            Some(raw) => serde_json::from_str::<State>(&raw).context("reading routines")?,
            None => State::default(),
        };
        let mut active = self.active.locked();
        active.clear();
        for run in &mut state.runs {
            match run.status {
                Status::Starting => run.status = Status::Pending,
                Status::Running | Status::Recovering => {
                    run.status = Status::Recovering;
                    run.finished_at = None;
                    *active.entry(run.bot_id.clone()).or_default() += 1;
                }
                _ => {}
            }
        }
        store.kv_set(STATE_KEY, &serde_json::to_string(&state)?)?;
        *self.state.locked() = state;
        self.hooks_rev.send_modify(|v| *v += 1);
        Ok(())
    }

    /// The webhook routines the relay registers with the cloud.
    pub fn hooks(&self) -> Vec<Hook> {
        hook_set(&self.state.locked())
    }

    pub fn subscribe_hooks(&self) -> tokio::sync::watch::Receiver<u64> {
        self.hooks_rev.subscribe()
    }

    fn change<T>(&self, store: &Store, update: impl FnOnce(&mut State) -> Result<T>) -> Result<T> {
        let mut guard = self.state.locked();
        let mut next = guard.clone();
        let result = update(&mut next)?;
        let mut kept = 0;
        next.runs.reverse();
        next.runs.retain(|run| {
            // A failure the user can still retry keeps its event (at most one per routine).
            if run.status.active() || run.report_pending || run.retryable {
                return true;
            }
            kept += 1;
            kept <= MAX_FINISHED_RUNS
        });
        next.runs.reverse();
        next.routines
            .retain(|r| !r.deleted || next.runs.iter().any(|run| run.routine_id == r.id && run.status.active()));
        store.kv_set(STATE_KEY, &serde_json::to_string(&next)?)?;
        let hooks_changed = hook_set(&guard) != hook_set(&next);
        *guard = next;
        drop(guard);
        if hooks_changed {
            self.hooks_rev.send_modify(|v| *v += 1);
        }
        Ok(result)
    }

    pub fn list(&self, bot: &str, attention: impl Fn(&str) -> bool) -> Value {
        let state = self.state.locked();
        let runs = state
            .runs
            .iter()
            .rev()
            .filter(|r| r.bot_id == bot)
            .take(200)
            .map(|run| {
                let in_turn = run.status.in_turn();
                let mut run = serde_json::to_value(run).unwrap_or(Value::Null);
                // The bot asks a question mid-run: the run waits on the user until it answers.
                run["needsAttention"] = json!(in_turn && attention(bot));
                run
            })
            .collect::<Vec<_>>();
        json!({"routines": state.routines.iter().filter(|r| r.bot_id == bot && !r.deleted).map(public).collect::<Vec<_>>(),
            "runs": runs})
    }

    pub fn owns(&self, bot: &str, id: &str) -> bool {
        self.state.locked().routines.iter().any(|r| r.id == id && r.bot_id == bot && !r.deleted)
    }

    pub fn save(&self, hub: &Hub, bot: &str, body: &Value) -> Result<Value> {
        let row = hub
            .store
            .bot(bot)?
            .filter(|b| !b.deleted && !b.config.is_group())
            .context("routine requires an existing agent bot")?;
        let Checked { name, instruction, mut triggers, timeout } = Checked::parse(body)?;
        let wanted_outputs = body.get("outputs").map(|value| outputs::parse(Some(value))).transpose()?;
        // "Keep" means the saved triggers, not the client's copy of them, which an older app
        // may have decoded without the fields of a trigger type it doesn't know.
        if body["schedule"]["kind"] == "keep"
            && let Some(id) = body["id"].as_str()
        {
            let s = self.state.locked();
            if let Some(saved) = s.routines.iter().find(|r| r.id == id && r.bot_id == bot && !r.deleted) {
                triggers.clone_from(&saved.triggers);
            }
        }
        let now = now_ms();
        let id = body["id"].as_str().map_or_else(|| uuid::Uuid::new_v4().to_string(), str::to_owned);
        let updated = body["id"].is_string();
        let routine = self.change(&hub.store, |s| {
            let old = check::replaced(s, bot, body, &triggers, now)?;
            if !updated && s.routines.iter().filter(|r| !r.deleted).count() >= 1000 {
                bail!("routine limit reached");
            }
            let r = Routine {
                id: id.clone(),
                bot_id: row.config.id.clone(),
                name: name.clone(),
                instruction,
                enabled: body["enabled"].as_bool().unwrap_or_else(|| old.as_ref().is_none_or(|r| r.enabled)),
                created_at: old.as_ref().map_or(now, |r| r.created_at),
                updated_at: now,
                next_runs: if let Some(old) = &old
                    && old.triggers == triggers
                    && (body["enabled"] != true || old.enabled)
                {
                    old.next_runs.clone()
                } else {
                    triggers.iter().map(|t| t.next(now)).collect::<Result<_>>()?
                },
                // Same triggers keep what their watches saw; new ones start a fresh baseline.
                watch: old.as_ref().filter(|o| o.triggers == triggers).map(|o| o.watch.clone()).unwrap_or_default(),
                idle_runs: 0,
                triggers,
                webhook_key: old.as_ref().map_or_else(webhook_key, |r| r.webhook_key.clone()),
                deleted: false,
                timeout_seconds: timeout
                    .unwrap_or_else(|| old.as_ref().map_or_else(default_timeout, |r| r.timeout_seconds)),
                last_error: None,
                missed_policy: policy(
                    body["missedPolicy"].as_str(),
                    &MISSED_POLICIES,
                    old.as_ref(),
                    |r| r.missed_policy.as_str(),
                    "skip",
                ),
                limit_policy: policy(
                    body["limitPolicy"].as_str(),
                    &LIMIT_POLICIES,
                    old.as_ref(),
                    |r| r.limit_policy.as_str(),
                    "wait",
                ),
                outputs: wanted_outputs.or_else(|| old.as_ref().map(|r| r.outputs.clone())).unwrap_or_default(),
                thread: body["thread"].as_bool().unwrap_or_else(|| old.as_ref().is_some_and(|r| r.thread)),
                model: match body.get("model") {
                    Some(Value::String(m)) if !m.trim().is_empty() => Some(m.trim().to_owned()),
                    Some(Value::String(_) | Value::Null) => None,
                    _ => old.as_ref().and_then(|r| r.model.clone()),
                },
                pipeline: old.as_ref().map(|r| r.pipeline.clone()).unwrap_or_default(),
            };
            if !(1..=86_400).contains(&r.timeout_seconds) {
                bail!("timeoutSeconds must be between 1 and 86400");
            }
            if !r.enabled {
                cancel_pending(s, &id);
            }
            s.routines.retain(|r| r.id != id);
            s.routines.push(r.clone());
            Ok(r)
        })?;
        hub.add_entry(&Lane::main(bot), EntryKind::Notice, 0, &json!({"text":format!("{} routine: {name}", if updated {"Updated"} else {"Created"}), "routineId": id, "style":"info"}));
        Ok(json!({"routine":public(&routine)}))
    }

    pub fn set_enabled(&self, store: &Store, bot: &str, id: &str, enabled: bool) -> Result<Value> {
        self.change(store, |s| {
            let r = s
                .routines
                .iter_mut()
                .find(|r| r.id == id && r.bot_id == bot && !r.deleted)
                .context("routine not found")?;
            if enabled && !r.enabled {
                r.next_runs = r.triggers.iter().map(|t| t.next(now_ms())).collect::<Result<_>>()?;
                // A watch paused for failing checks gets its full allowance again.
                r.watch.iter_mut().for_each(|w| w.failures = 0);
            }
            r.enabled = enabled;
            r.updated_at = now_ms();
            if !enabled {
                for run in &mut s.runs {
                    if run.routine_id == id && run.status == Status::Pending {
                        cancel_run(run);
                    }
                }
            }
            Ok(json!({"routine":public(r)}))
        })
    }

    pub fn remove(&self, hub: &Hub, bot: &str, id: &str) -> Result<Value> {
        let withdrawn = self.change(&hub.store, |s| {
            let r = s
                .routines
                .iter_mut()
                .find(|r| r.id == id && r.bot_id == bot && !r.deleted)
                .context("routine not found")?;
            r.deleted = true;
            r.enabled = false;
            r.webhook_key.clear();
            cancel_pending(s, id);
            // Links that pointed at it go with it, so no pipeline keeps a dead step.
            for other in &mut s.routines {
                other.pipeline.retain(|link| link.routine_id.as_str() != id);
            }
            Ok(retry::forget(s, |run| run.routine_id == id))
        })?;
        retry::withdraw(hub, &withdrawn);
        flow::forget_routine(hub, id, bot);
        Ok(json!({"ok":true}))
    }

    pub fn enqueue(
        &self,
        store: &Store,
        bot: &str,
        id: &str,
        event: Value,
        delivery: Option<String>,
        test: bool,
    ) -> Result<Value> {
        self.change(store, |s| {
            let r =
                s.routines.iter().find(|r| r.id == id && r.bot_id == bot && !r.deleted).context("routine not found")?;
            if !r.enabled && !test {
                bail!(Refused::Paused);
            }
            if let Some(key) = &delivery
                && let Some(run) =
                    s.runs.iter().find(|run| run.routine_id == id && run.delivery_id.as_ref() == Some(key))
            {
                return Ok(json!({"run":run}));
            }
            // Asked to run now while a retry waits: that retry runs now.
            if test
                && let Some(waiting) = s
                    .runs
                    .iter_mut()
                    .find(|run| run.routine_id == id && run.status == Status::Pending && run.not_before.is_some())
            {
                waiting.not_before = None;
                return Ok(json!({"run":waiting}));
            }
            if busy(s, id) {
                bail!(Refused::Busy);
            }
            let run = new_run(r, event, delivery);
            let result = json!({"run":run});
            s.runs.push(run);
            Ok(result)
        })
    }

    /// The routine's webhook: the public URL through the Codync cloud (when it's on; a private
    /// relay doesn't deliver them), the local one, and the key. `rotate` replaces the key first,
    /// cutting off the old one.
    pub fn credentials(&self, hub: &Hub, bot: &str, id: &str, rotate: bool) -> Result<Value> {
        if rotate {
            self.change(&hub.store, |s| {
                let r = s
                    .routines
                    .iter_mut()
                    .find(|r| r.id == id && r.bot_id == bot && !r.deleted)
                    .context("routine not found")?;
                r.webhook_key = webhook_key();
                r.updated_at = now_ms();
                Ok(())
            })?;
        }
        let key = {
            let s = self.state.locked();
            s.routines
                .iter()
                .find(|r| r.id == id && r.bot_id == bot && !r.deleted)
                .context("routine not found")?
                .webhook_key
                .clone()
        };
        let cloud = hub.cloud.status();
        let url = crate::remote::cloud::codync_url(hub)
            .ok()
            .map(|base| format!("{}/v1/hooks/{}/{id}", base.trim_end_matches('/'), hub.identity.computer_id()));
        Ok(json!({
            "url": url,
            "localUrl": format!("http://127.0.0.1:{}/hooks/routines/{id}", hub.port),
            "key": key,
            "connected": url.is_some() && cloud.connected,
        }))
    }

    /// An event from a channel (a Slack or Telegram mention): queues every enabled routine whose event
    /// trigger matches. Returns the routine ids it queued.
    #[allow(clippy::needless_pass_by_value, reason = "cloned for each queued routine")]
    pub fn receive_event(&self, store: &Store, event: &Value, delivery: Option<String>) -> Vec<String> {
        let matches: Vec<(String, String)> = self
            .state
            .locked()
            .routines
            .iter()
            .filter(|r| !r.deleted && r.enabled && r.triggers.iter().any(|t| t.matches(event)))
            .map(|r| (r.id.clone(), r.bot_id.clone()))
            .collect();
        let mut queued = vec![];
        for (id, bot) in matches {
            if self.enqueue(store, &bot, &id, event.clone(), delivery.clone(), false).is_ok() {
                queued.push(id);
            }
        }
        queued
    }

    /// One delivery from the local endpoint or the cloud: checks the key or signature, then
    /// queues a run when the event matches. Retries of a delivery id return its first run.
    /// Every call to a known routine is kept for the webhook inspector (`webhook_log`).
    pub fn receive(&self, hub: &Hub, id: &str, headers: &hooks::Headers, body: &[u8]) -> Result<Value, Refused> {
        let started = std::time::Instant::now();
        let authorized = self
            .state
            .locked()
            .routines
            .iter()
            .any(|r| r.id == id && !r.deleted && hooks::authorized(&r.webhook_key, headers, body));
        let result = if authorized { self.deliver(hub, id, headers, body) } else { Err(Refused::Unauthorized) };
        webhook_log::record(hub, id, webhook_log::Source::Delivery, headers, body, &result, started.elapsed());
        result
    }

    /// A delivery whose sender is known to be allowed: queues a run when the event matches.
    fn deliver(&self, hub: &Hub, id: &str, headers: &hooks::Headers, body: &[u8]) -> Result<Value, Refused> {
        let r = self.state.locked().routines.iter().find(|r| r.id == id && !r.deleted).cloned();
        let Some(r) = r else {
            return Err(Refused::Unauthorized);
        };
        let delivery = hooks::delivery_id(headers)?;
        let Some(event) = hooks::event(headers, body)? else {
            return Ok(json!({"ping": true}));
        };
        if !r.enabled {
            return Err(Refused::Paused);
        }
        if !r.triggers.iter().any(|t| matches!(t, Trigger::Webhook) || t.matches(&event)) {
            return Ok(json!({"ignored": "event does not match this routine"}));
        }
        self.enqueue(&hub.store, &r.bot_id, id, event, delivery, false).map_err(|e| match e.downcast::<Refused>() {
            Ok(refused) => refused,
            Err(e) => Refused::Invalid(format!("{e:#}")),
        })
    }
}

fn required<'a>(body: &'a Value, key: &str) -> Result<&'a str> {
    body[key].as_str().with_context(|| format!("{key} is required"))
}
/// A routine policy as the save body names it: the valid name it gives, else the routine's own,
/// else the default for a new one.
fn policy(
    value: Option<&str>,
    valid: &[&str],
    old: Option<&Routine>,
    of: impl Fn(&Routine) -> &str,
    default: &str,
) -> String {
    match value.filter(|p| valid.contains(p)) {
        Some(name) => name.to_owned(),
        None => old.map_or_else(|| default.to_owned(), |r| of(r).to_owned()),
    }
}
pub(crate) fn public(r: &Routine) -> Value {
    json!({"id":r.id,"botId":r.bot_id,"name":r.name,"instruction":r.instruction,"triggers":r.triggers,"enabled":r.enabled,"createdAt":r.created_at,"updatedAt":r.updated_at,
        "timeoutSeconds":r.timeout_seconds,"lastError":r.last_error,"missedPolicy":r.missed_policy,"limitPolicy":r.limit_policy,
        "outputs":r.outputs,"outputDescriptions":r.outputs.iter().map(outputs::describe).collect::<Vec<_>>(),
        "thread":r.thread,"model":r.model,"pipeline":r.pipeline,
        "triggerDescriptions":r.triggers.iter().map(Trigger::description).collect::<Vec<_>>(),"nextRunAt": if r.enabled {r.next_runs.iter().flatten().min().copied()} else {None}})
}
fn new_run(r: &Routine, event: Value, delivery_id: Option<String>) -> Run {
    Run {
        id: uuid::Uuid::new_v4().to_string(),
        routine_id: r.id.clone(),
        bot_id: r.bot_id.clone(),
        status: Status::Pending,
        created_at: now_ms(),
        finished_at: None,
        detail: None,
        event,
        delivery_id,
        started_at: None,
        thread_root: None,
        report_pending: false,
        result: None,
        attempt: 0,
        not_before: None,
        retry_at: None,
        retryable: false,
        failure_code: None,
        scheduled_for: None,
        missed: None,
        output: None,
        tokens: None,
        cost: None,
        cost_currency: None,
        artifacts: Vec::new(),
        pipeline: None,
        step: None,
        cancelled: false,
    }
}

/// A due occurrence the routine will not run: it stays in the history with what it stood for.
pub(crate) fn cancelled_record(r: &Routine, at: i64, missed: Option<schedule::Missed>, reason: Option<String>) -> Run {
    let mut run = new_run(r, Value::Null, None);
    run.status = Status::Cancelled;
    run.finished_at = Some(now_ms());
    run.scheduled_for = Some(at);
    run.missed = missed;
    run.detail = reason;
    run
}

/// A paused routine still takes test runs.
fn may_run(routine: &Routine, event: &Value) -> bool {
    routine.enabled || event["source"] == "test"
}

/// Whether `routine` has a run under way or queued; a retry waiting for its time doesn't count.
fn busy(s: &State, routine: &str) -> bool {
    let now = now_ms();
    s.runs.iter().any(|r| r.routine_id == routine && r.status.active() && !r.waiting(now))
}

pub(crate) fn cancel_run(run: &mut Run) {
    run.status = Status::Cancelled;
    run.finished_at = Some(now_ms());
    run.event = Value::Null;
}
fn cancel_pending(state: &mut State, id: &str) {
    for run in &mut state.runs {
        if run.routine_id == id && run.status == Status::Pending {
            cancel_run(run);
        }
    }
}

/// The name of a run's own agent session, which it resumes after a restart.
pub fn session_slot(run_id: &str) -> String {
    format!("routine-{run_id}")
}

/// The notice a run posts in the chat when it begins; the run's turn is the notice's.
pub fn notice_id(run_id: &str) -> String {
    format!("routine-{run_id}")
}

/// The chat notice that reports a run's outcome.
fn result_notice_id(run_id: &str) -> String {
    format!("routine-result-{run_id}")
}

#[cfg(test)]
mod tests;
