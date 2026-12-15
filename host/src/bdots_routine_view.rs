#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/routine-view.ts` (Apache 2.0): how a routine is drawn.
//!
//! A run still at work, and one worth stopping; Parar's words, and whether "continue now" is offered (never at the plan's
//! limit); a run's pixel (told people, nothing new, failed, or didn't run) and the finished runs as pixels; a run's outcome
//! in words (a waiting run says what it waits for; an in-line run which routine it waits behind; a stopped run by whom; a
//! provider's failure, or any other code, by its own words; anything else by its status); what a routine at work says on
//! its line; why a routine's notification came; the conversation it reports to; the one-tap fix for a pause; when to read
//! the list again for a usage pause; why "continue now" is greyed; the week's health; its usage; how many times a rule runs
//! a day; the warning for a routine that runs very often on someone's computer; the service whose webhook brings an event;
//! and a simple cron as the rule the server would keep for it.
//!
//! Words are translation keys with their values (numbers made text) and a fallback key; brain kinds are read through
//! `bdots_machine_outages::ComputerBrain`. Times are epoch milliseconds, already parsed. Only `botInsights` uses this.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// From this many runs a day (hourly or more often), a routine on someone's computer gets a warning.
pub const BUSY_RUNS_PER_DAY: i64 = 24;

/// The run codes with words of their own (`routines.code.<code>`).
pub const RUN_CODES: [&str; 50] = [
    "previous_running",
    "previous_waiting",
    "waiting_computer",
    "waiting_plan",
    "waiting_budget",
    "superseded",
    "stale",
    "waiting_plan_late",
    "waiting_budget_late",
    "stopped",
    "stalled",
    "no_report",
    "handoff_blocked",
    "deleted",
    "paused",
    "lost",
    "creator_left",
    "creator_no_access",
    "audience",
    "agent_not_in_channel",
    "budget_exceeded",
    "provider_error",
    "provider_unavailable",
    "gave_up",
    "empty_reply",
    "empty_reply_limit",
    "model_refused",
    "runner_outdated",
    "too_many_tool_calls",
    "stuck",
    "missing_credential",
    "credential_revoked",
    "credential_unreadable",
    "credential_wrong_provider",
    "model_unlisted",
    "agent_archived",
    "interrupted",
    "no_ai",
    "person_limit",
    "org_paused",
    "org_suspended",
    "org_deleting",
    "agent_paused",
    "computer_busy",
    "computer_failed",
    "computer_timeout",
    "disk_full",
    "cli_failed",
    "account_missing",
    "our_error",
];

/// How a run went, as its pixel and words say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStatus {
    Ok,
    Silent,
    Failed,
    Skipped,
}

impl RunStatus {
    /// The word the pixel is drawn and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            RunStatus::Ok => "ok",
            RunStatus::Silent => "silent",
            RunStatus::Failed => "failed",
            RunStatus::Skipped => "skipped",
        }
    }
}

/// Words to say: a key, its values, and a key to fall back on when the first one is unknown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words {
    pub key: String,
    pub values: BTreeMap<String, String>,
    pub fallback: Option<String>,
}

impl Words {
    fn new(key: &str) -> Self {
        Words { key: key.to_owned(), ..Words::default() }
    }

    fn with(key: &str, values: BTreeMap<String, String>) -> Self {
        Words { key: key.to_owned(), values, fallback: None }
    }
}

/// A finished run, as the pixel strip reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    pub status: String,
    pub at: i64,
    pub weight: Option<i64>,
}

/// A run's pixel: its status, its time and its weight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixel {
    pub status: RunStatus,
    pub at: i64,
    pub weight: Option<i64>,
}

/// A run, as its outcome words read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub status: String,
    pub code: Option<String>,
    /// The routine a queued run waits behind.
    pub routine: Option<String>,
    /// Who stopped it, by name (already resolved by the caller).
    pub by_name: Option<String>,
    /// A provider's failure, its name in the values.
    pub provider: Option<String>,
    /// A waiting run has an approval to answer.
    pub approval: bool,
}

/// A routine's week.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Health {
    pub total: i64,
    pub ok: i64,
    pub silent: i64,
    pub skipped: i64,
    pub missed: i64,
    pub failed: i64,
}

/// A routine's usage this week.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    pub runs: i64,
    pub tokens: i64,
    /// `plan`, `api` or another.
    pub billed_to: String,
    pub cost_nano_usd: i64,
}

/// A rule as the server keeps it, read back from a simple cron.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rule {
    pub freq: String,
    pub interval: i64,
    pub times: Vec<String>,
    pub by_weekday: Vec<String>,
    pub by_month: Vec<i64>,
    pub by_month_day: Vec<i64>,
    pub timezone: String,
}

/// A run still at work: queued, running, or waiting for a person or the computer.
pub fn is_run_at_work(status: &str) -> bool {
    matches!(status, "queued" | "running" | "waiting")
}

/// Parar, not "run now": a run working now, or one waiting on its plan or budget.
pub fn is_stoppable(state: &str) -> bool {
    matches!(state, "running" | "usage_paused")
}

/// Parar's words: a run waiting on its limit hasn't started its work, so stopping it is "don't run it".
pub fn stop_words_key(state: &str) -> &'static str {
    if state == "usage_paused" { "routines.usagePause.dontRun" } else { "routines.stop" }
}

/// "Continue now" is offered only for a pause near the limit, never at the limit itself.
pub fn usage_continue_offered(limit: Option<bool>) -> bool {
    limit != Some(true)
}

/// A run as the pixel strip draws it; none while at work.
pub fn run_pixel_status(status: &str) -> Option<RunStatus> {
    match status {
        "reported" => Some(RunStatus::Ok),
        "silent" => Some(RunStatus::Silent),
        "failed" => Some(RunStatus::Failed),
        "canceled" | "superseded" | "missed" | "skipped" => Some(RunStatus::Skipped),
        _ => None,
    }
}

/// The finished runs as pixels (newest first, as the API sends them).
pub fn run_pixels(runs: &[Run]) -> Vec<Pixel> {
    runs.iter()
        .filter_map(|run| run_pixel_status(&run.status).map(|status| Pixel { status, at: run.at, weight: run.weight }))
        .collect()
}

/// A run's outcome in plain words, or by the code that ended it.
pub fn run_outcome(run: &Outcome) -> Words {
    if run.status == "waiting" {
        return match run.code.as_deref() {
            Some("waiting_computer") => Words::new("routines.outcome.waitingComputer"),
            Some("waiting_plan") => Words::new("routines.outcome.waitingPlan"),
            Some("waiting_budget") => Words::new("routines.outcome.waitingBudget"),
            _ if run.approval => Words::new("routines.outcome.waitingApproval"),
            _ => Words::new("routines.outcome.waiting"),
        };
    }
    // In line behind another routine of the same agent: which one it waits for.
    if run.status == "queued" && run.code.as_deref() == Some("waiting_routine") {
        if let Some(routine) = &run.routine {
            let mut values = BTreeMap::new();
            values.insert("name".to_owned(), routine.clone());
            return Words::with("routines.outcome.queuedBehind", values);
        }
    }
    let fallback = format!("routines.outcome.{}", run.status);
    // A run that told people says so, whatever its code.
    if run.code.is_none() || is_run_at_work(&run.status) || matches!(run.status.as_str(), "reported" | "silent") {
        return Words::new(&fallback);
    }
    let code = run.code.clone().unwrap_or_default();
    if code == "stopped" {
        if let Some(name) = &run.by_name {
            let mut values = BTreeMap::new();
            values.insert("name".to_owned(), name.clone());
            return Words::with("routines.code.stoppedBy", values);
        }
        return Words::new("routines.code.stopped");
    }
    // A provider's failure by its cause, in the words the conversation uses for it.
    if code.starts_with("provider_") {
        if let Some(provider) = &run.provider {
            let mut values = BTreeMap::new();
            values.insert("provider".to_owned(), provider.clone());
            return Words { key: format!("agentPage.activity.errors.{code}"), values, fallback: Some(fallback) };
        }
    }
    if RUN_CODES.contains(&code.as_str()) {
        return Words { key: format!("routines.code.{code}"), values: BTreeMap::new(), fallback: Some(fallback) };
    }
    Words::new(&fallback)
}

/// What a routine at work says on its line, or "running now" when no run waits in line.
pub fn at_work_words(runs: &[Outcome]) -> Words {
    runs.iter()
        .find(|run| run.status == "queued" && run.code.as_deref() == Some("waiting_routine"))
        .map(run_outcome)
        .unwrap_or_else(|| Words::new("routines.runningNow"))
}

/// Why a routine's notification came, in words; none for other notifications or a pause without a reason.
pub fn routine_notification_words(kind: &str, reason: Option<&str>) -> Option<Words> {
    match kind {
        "routine_failed" => Some(run_outcome(&Outcome {
            status: "failed".to_owned(),
            code: reason.map(str::to_owned),
            ..Outcome::default()
        })),
        "routine_paused" => reason.map(|reason| Words::new(&format!("routines.pausedReason.{reason}"))),
        _ => None,
    }
}

/// The conversation a routine reports to, when it is a channel or a thread (a DM, the Drive: none).
pub fn routine_channel_of(target_type: &str, channel_id: Option<&str>) -> Option<String> {
    if matches!(target_type, "channel" | "conversation") { channel_id.map(str::to_owned) } else { None }
}

/// How to bring a paused routine back in one tap.
pub fn paused_fix(active: bool, reason: Option<&str>, has_channel: bool) -> Option<&'static str> {
    if active {
        return None;
    }
    match reason {
        Some("agent_not_in_channel") => has_channel.then_some("add_agent"),
        Some("creator_left") | Some("creator_no_access") | Some("audience") => Some("take_over"),
        Some("agent_archived") => None,
        _ => Some("resume"),
    }
}

/// Milliseconds until the earliest reset among routines waiting on a limit, so the list is read again then.
pub fn usage_pause_refetch_ms(list: &[(String, Option<i64>)], now: i64) -> Option<i64> {
    let resets: Vec<i64> =
        list.iter().filter(|(state, _)| state == "usage_paused").filter_map(|(_, resets_at)| *resets_at).collect();
    let next = resets.iter().min()? - now;
    Some(if next > 0 { next + 1_000 } else { 30_000 })
}

/// Why "continue now" on a run paused near its limit is greyed for this viewer; none when they may press it.
pub fn usage_continue_block(can_manage: bool, extra_off: bool, extra_used_up: bool) -> Option<&'static str> {
    if !can_manage {
        return Some("forbidden");
    }
    if extra_off {
        return Some("extra_off");
    }
    if extra_used_up {
        return Some("extra_used_up");
    }
    None
}

/// The week's health: the runs that were OK, the ones skipped (replaced and missed too) and the ones that failed.
pub fn health_words(health: &Health) -> Option<Vec<Words>> {
    if health.total <= 0 {
        return None;
    }
    let mut values = BTreeMap::new();
    values.insert("ok".to_owned(), (health.ok + health.silent).to_string());
    values.insert("total".to_owned(), health.total.to_string());
    let mut words = vec![Words::with("routines.health.ok", values)];
    let skipped = health.skipped + health.missed;
    if skipped > 0 {
        let mut values = BTreeMap::new();
        values.insert("count".to_owned(), skipped.to_string());
        words.push(Words::with("routines.health.skipped", values));
    }
    if health.failed > 0 {
        let mut values = BTreeMap::new();
        values.insert("count".to_owned(), health.failed.to_string());
        words.push(Words::with("routines.health.failed", values));
    }
    Some(words)
}

/// Its usage this week: the runs, then tokens for a plan and the cost for the API, both when mixed.
pub fn usage_parts(usage: &Usage, money: bool) -> Option<(i64, Option<i64>, Option<f64>)> {
    if usage.runs <= 0 {
        return None;
    }
    let tokens = (usage.billed_to != "api" && usage.tokens > 0).then_some(usage.tokens);
    let cost = (money && usage.billed_to != "plan").then_some(usage.cost_nano_usd as f64 / 1e9);
    Some((usage.runs, tokens, cost))
}

/// How many times a rule runs on a day it runs: hourly every N hours, else its times of day, else from the cron.
pub fn runs_per_day(freq: Option<&str>, interval: Option<i64>, times: usize, cron: &str) -> i64 {
    if let Some(freq) = freq {
        return match freq {
            "once" => 1,
            "hourly" => 24 / interval.unwrap_or(1).max(1),
            _ => (times as i64).max(1),
        };
    }
    let parts: Vec<&str> = cron.trim().split_whitespace().collect();
    let (Some(minute), Some(hour)) = (parts.first(), parts.get(1)) else { return 1 };
    step(minute, 60) * step(hour, 24)
}

fn step(field: &str, size: i64) -> i64 {
    if field == "*" {
        return size;
    }
    if let Some(step) = field.strip_prefix("*/") {
        let step = step.parse::<i64>().unwrap_or(1).max(1);
        return (size + step - 1) / step;
    }
    field.split(',').count() as i64
}

/// On a computer brain and hourly or more often: the warning that its computer must stay on.
pub fn busy_on_computer(
    kind: Option<&str>,
    machine_name: Option<&str>,
    per_day: i64,
    self_host: bool,
    names_computer: bool,
) -> Option<Words> {
    if !self_host || per_day < BUSY_RUNS_PER_DAY {
        return None;
    }
    crate::bdots_machine_outages::ComputerBrain::parse(kind?)?;
    let machine = names_computer.then_some(machine_name).flatten();
    let mut values = BTreeMap::new();
    values.insert("count".to_owned(), per_day.to_string());
    match machine {
        Some(machine) => {
            values.insert("machine".to_owned(), machine.to_owned());
            Some(Words::with("routines.busyComputer", values))
        }
        None => Some(Words::with("routines.busyAnyComputer", values)),
    }
}

/// The service whose webhook brings an event; none for one made here.
pub fn event_webhook(event: &str) -> Option<&'static str> {
    if event == "sentry.issue_created" {
        Some("sentry")
    } else if event.starts_with("github.") || event == "deploy.succeeded" {
        Some("github")
    } else {
        None
    }
}

const CRON_DAYS: [&str; 7] = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];

/// A simple cron (minute hour day month weekday) as the rule the server would keep for it; none when it doesn't map.
pub fn cron_rule(cron: &str, timezone: &str) -> Option<Rule> {
    let parts: Vec<&str> = cron.trim().split_whitespace().collect();
    if parts.len() != 5 {
        return None;
    }
    let (minute_field, hour, day_of_month, month, day_of_week) = (parts[0], parts[1], parts[2], parts[3], parts[4]);
    if !minute_field.bytes().all(|byte| byte.is_ascii_digit()) || minute_field.is_empty() {
        return None;
    }
    let minute = format!("{:02}", minute_field.parse::<i64>().ok()?);
    let mut days: Option<Vec<i64>> = None;
    if day_of_week != "*" {
        let mut found = Vec::new();
        for part in day_of_week.split(',') {
            if let Some((start, end)) = part.split_once('-') {
                let (Ok(start), Ok(end)) = (start.parse::<i64>(), end.parse::<i64>()) else { return None };
                for day in start..=end {
                    found.push(day % 7);
                }
            } else if part.len() == 1 && part.bytes().all(|byte| byte.is_ascii_digit()) {
                found.push(part.parse::<i64>().ok()? % 7);
            } else {
                return None;
            }
        }
        found.sort_unstable();
        found.dedup();
        days = Some(found);
    }
    let by_weekday: Vec<String> = days
        .as_ref()
        .map(|days| days.iter().map(|day| CRON_DAYS[*day as usize].to_owned()).collect())
        .unwrap_or_default();
    let numeric_list = |field: &str| -> Option<Vec<i64>> {
        if field.is_empty()
            || !field.split(',').all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
        {
            return None;
        }
        field.split(',').map(|part| part.parse::<i64>().ok()).collect()
    };
    let hourly = hour == "*" || hour.starts_with("*/");
    if hourly {
        if day_of_month != "*" || month != "*" {
            return None;
        }
        let interval = hour.strip_prefix("*/").map_or(Some(1), |step| step.parse::<i64>().ok());
        return Some(Rule {
            freq: "hourly".to_owned(),
            interval: interval?,
            times: vec![format!("00:{minute}")],
            by_weekday,
            timezone: timezone.to_owned(),
            ..Rule::default()
        });
    }
    let hours = numeric_list(hour)?;
    let times: Vec<String> = hours.iter().map(|hour| format!("{hour:02}:{minute}")).collect();
    if month != "*" {
        let months = numeric_list(month)?;
        let month_days = numeric_list(day_of_month)?;
        if !by_weekday.is_empty() {
            return None;
        }
        return Some(Rule {
            freq: "yearly".to_owned(),
            by_month: months,
            by_month_day: month_days,
            times,
            timezone: timezone.to_owned(),
            ..Rule::default()
        });
    }
    if day_of_month != "*" {
        let month_days = numeric_list(day_of_month)?;
        if !by_weekday.is_empty() {
            return None;
        }
        return Some(Rule {
            freq: "monthly".to_owned(),
            by_month_day: month_days,
            times,
            timezone: timezone.to_owned(),
            ..Rule::default()
        });
    }
    Some(Rule {
        freq: if by_weekday.is_empty() { "daily".to_owned() } else { "weekly".to_owned() },
        times,
        by_weekday,
        timezone: timezone.to_owned(),
        ..Rule::default()
    })
}

fn words_json(words: &Words) -> Value {
    json!({ "key": words.key, "values": words.values, "fallback": words.fallback })
}

fn rule_json(rule: &Rule) -> Value {
    json!({
        "freq": rule.freq,
        "interval": rule.interval,
        "times": rule.times,
        "byWeekday": rule.by_weekday,
        "byMonth": rule.by_month,
        "byMonthDay": rule.by_month_day,
        "timezone": rule.timezone,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_700_000_000_000;
    let pixels = run_pixels(&[
        Run { status: "reported".to_owned(), at: 5, weight: Some(2) },
        Run { status: "failed".to_owned(), at: 4, weight: None },
        Run { status: "canceled".to_owned(), at: 3, weight: None },
        Run { status: "queued".to_owned(), at: 2, weight: None },
    ]);
    let waiting =
        Outcome { status: "waiting".to_owned(), code: Some("waiting_computer".to_owned()), ..Outcome::default() };
    let queued = Outcome {
        status: "queued".to_owned(),
        code: Some("waiting_routine".to_owned()),
        routine: Some("Resumo".to_owned()),
        ..Outcome::default()
    };
    let stopped = Outcome {
        status: "failed".to_owned(),
        code: Some("stopped".to_owned()),
        by_name: Some("Ada".to_owned()),
        ..Outcome::default()
    };
    let provider = Outcome {
        status: "failed".to_owned(),
        code: Some("provider_error".to_owned()),
        provider: Some("anthropic".to_owned()),
        ..Outcome::default()
    };
    let unknown = Outcome { status: "failed".to_owned(), code: Some("nope".to_owned()), ..Outcome::default() };
    let reported =
        Outcome { status: "reported".to_owned(), code: Some("previous_running".to_owned()), ..Outcome::default() };
    let health = Health { total: 14, ok: 10, silent: 2, skipped: 1, missed: 1, failed: 0 };
    let weekly = health_words(&health).unwrap_or_default();
    let parts = usage_parts(&Usage { runs: 14, tokens: 120_000, billed_to: "plan".to_owned(), cost_nano_usd: 0 }, true);
    let api = usage_parts(&Usage { runs: 2, tokens: 0, billed_to: "api".to_owned(), cost_nano_usd: 420_000_000 }, true);
    let hidden = usage_parts(&Usage { runs: 2, billed_to: "api".to_owned(), cost_nano_usd: 420_000_000 }, false);
    let busy_named = busy_on_computer(Some("codex"), Some("Mac"), 24, true, true);
    let busy_any = busy_on_computer(Some("codex"), Some("Mac"), 24, true, false);
    let daily = cron_rule("0 9 * * *", "America/Sao_Paulo");
    let weekly_rule = cron_rule("0 9 * * 1-5", "America/Sao_Paulo");
    let monthly = cron_rule("0 9 1 * *", "America/Sao_Paulo");
    let yearly = cron_rule("0 9 1 1 *", "America/Sao_Paulo");
    let hourly = cron_rule("0 */2 * * *", "America/Sao_Paulo");
    json!({
        "headline": format!("{} run codes · {} runs a day", RUN_CODES.len(), BUSY_RUNS_PER_DAY),
        "tone": "accent",
        "icon": "repeat",
        "busyRunsPerDay": BUSY_RUNS_PER_DAY,
        "runCodes": RUN_CODES,
        "states": {
            "atWork": [is_run_at_work("queued"), is_run_at_work("reported")],
            "stoppable": [is_stoppable("running"), is_stoppable("usage_paused"), is_stoppable("active")],
            "stop": { "usage": stop_words_key("usage_paused"), "running": stop_words_key("running") },
            "continueOffered": [usage_continue_offered(None), usage_continue_offered(Some(true)), usage_continue_offered(Some(false))],
        },
        "pixels": {
            "count": pixels.len(),
            "first": pixels.first().map(|pixel| json!({ "status": pixel.status.as_str(), "at": pixel.at, "weight": pixel.weight })),
            "last": pixels.last().map(|pixel| json!({ "status": pixel.status.as_str(), "at": pixel.at, "weight": pixel.weight })),
            "statuses": {
                "reported": run_pixel_status("reported").map(RunStatus::as_str),
                "waiting": run_pixel_status("waiting").map(RunStatus::as_str),
                "missed": run_pixel_status("missed").map(RunStatus::as_str),
            },
        },
        "outcomes": {
            "waiting": words_json(&run_outcome(&waiting)),
            "queued": words_json(&run_outcome(&queued)),
            "stopped": words_json(&run_outcome(&stopped)),
            "provider": words_json(&run_outcome(&provider)),
            "unknown": words_json(&run_outcome(&unknown)),
            "reported": words_json(&run_outcome(&reported)),
            "atWork": words_json(&at_work_words(&[queued.clone()])),
            "atWorkNone": words_json(&at_work_words(&[])),
        },
        "notification": {
            "failed": routine_notification_words("routine_failed", Some("budget_exceeded")).as_ref().map(words_json),
            "paused": routine_notification_words("routine_paused", Some("creator_left")).as_ref().map(words_json),
            "silentPause": routine_notification_words("routine_paused", None).as_ref().map(words_json),
            "other": routine_notification_words("other", Some("x")).as_ref().map(words_json),
        },
        "target": {
            "channel": routine_channel_of("channel", Some("c1")),
            "dm": routine_channel_of("dm", Some("c1")),
        },
        "fix": {
            "add": paused_fix(false, Some("agent_not_in_channel"), true),
            "noChannel": paused_fix(false, Some("agent_not_in_channel"), false),
            "take": paused_fix(false, Some("creator_left"), true),
            "resume": paused_fix(false, None, false),
            "archived": paused_fix(false, Some("agent_archived"), true),
            "active": paused_fix(true, Some("creator_left"), true),
        },
        "refetch": {
            "soon": usage_pause_refetch_ms(&[("usage_paused".to_owned(), Some(now + 60_000))], now),
            "past": usage_pause_refetch_ms(&[("usage_paused".to_owned(), Some(now - 5_000))], now),
            "none": usage_pause_refetch_ms(&[], now),
        },
        "block": {
            "forbidden": usage_continue_block(false, false, false),
            "extraOff": usage_continue_block(true, true, false),
            "extraUsed": usage_continue_block(true, false, true),
            "allowed": usage_continue_block(true, false, false),
        },
        "health": {
            "week": weekly.iter().map(words_json).collect::<Vec<_>>(),
            "empty": health_words(&Health::default()).map(|words| words.iter().map(words_json).collect::<Vec<_>>()),
        },
        "usage": {
            "plan": parts.map(|(runs, tokens, cost)| json!({ "runs": runs, "tokens": tokens, "costUsd": cost })),
            "api": api.map(|(runs, tokens, cost)| json!({ "runs": runs, "tokens": tokens, "costUsd": cost })),
            "hidden": hidden.map(|(runs, tokens, cost)| json!({ "runs": runs, "tokens": tokens, "costUsd": cost })),
            "none": usage_parts(&Usage::default(), true),
        },
        "perDay": {
            "hourly": runs_per_day(Some("hourly"), Some(2), 0, ""),
            "daily": runs_per_day(Some("daily"), None, 3, ""),
            "cron": runs_per_day(None, None, 0, "*/15 * * * *"),
            "once": runs_per_day(Some("once"), None, 0, ""),
        },
        "busy": {
            "named": busy_named.as_ref().map(words_json),
            "any": busy_any.as_ref().map(words_json),
            "quiet": busy_on_computer(Some("codex"), Some("Mac"), 5, true, true).as_ref().map(words_json),
            "cloud": busy_on_computer(Some("codex"), Some("Mac"), 24, false, true).as_ref().map(words_json),
            "none": busy_on_computer(Some("other"), None, 24, true, false).as_ref().map(words_json),
        },
        "webhooks": {
            "sentry": event_webhook("sentry.issue_created"),
            "github": event_webhook("github.pull_request"),
            "deploy": event_webhook("deploy.succeeded"),
            "none": event_webhook("made.here"),
        },
        "cron": {
            "daily": daily.as_ref().map(rule_json),
            "weekly": weekly_rule.as_ref().map(rule_json),
            "monthly": monthly.as_ref().map(rule_json),
            "yearly": yearly.as_ref().map(rule_json),
            "hourly": hourly.as_ref().map(rule_json),
            "none": cron_rule("0 9 * *", "UTC"),
        },
        "line": format!("{} · {}", RunStatus::Ok.as_str(), health.total),
        "summary": [
            { "key": "codes", "value": RUN_CODES.len().to_string() },
            { "key": "pixels", "value": pixels.len().to_string() },
            { "key": "runsPerDay", "value": runs_per_day(Some("hourly"), Some(2), 0, "").to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(status: &str, at: i64) -> Run {
        Run { status: status.to_owned(), at, weight: None }
    }

    #[test]
    fn the_runs_and_their_pixels() {
        assert!(is_run_at_work("queued"));
        assert!(is_run_at_work("running"));
        assert!(is_run_at_work("waiting"));
        assert!(!is_run_at_work("reported"));
        assert!(is_stoppable("running"));
        assert!(is_stoppable("usage_paused"));
        assert!(!is_stoppable("active"));
        assert_eq!(stop_words_key("usage_paused"), "routines.usagePause.dontRun");
        assert_eq!(stop_words_key("running"), "routines.stop");
        assert!(usage_continue_offered(None));
        assert!(usage_continue_offered(Some(false)));
        assert!(!usage_continue_offered(Some(true)));
        // a run's pixel
        assert_eq!(run_pixel_status("reported"), Some(RunStatus::Ok));
        assert_eq!(run_pixel_status("silent"), Some(RunStatus::Silent));
        assert_eq!(run_pixel_status("failed"), Some(RunStatus::Failed));
        assert_eq!(run_pixel_status("canceled"), Some(RunStatus::Skipped));
        assert_eq!(run_pixel_status("missed"), Some(RunStatus::Skipped));
        assert_eq!(run_pixel_status("waiting"), None);
        assert_eq!(RunStatus::Skipped.as_str(), "skipped");
        // the finished runs as pixels, newest first
        let pixels = run_pixels(&[
            Run { status: "reported".to_owned(), at: 5, weight: Some(2) },
            run("canceled", 4),
            run("running", 3),
            run("failed", 2),
        ]);
        assert_eq!(pixels.len(), 3);
        assert_eq!(pixels[0], Pixel { status: RunStatus::Ok, at: 5, weight: Some(2) });
        assert_eq!(pixels[1].status, RunStatus::Skipped);
        assert_eq!(pixels[2].status, RunStatus::Failed);
        assert!(run_pixels(&[]).is_empty());
    }

    #[test]
    fn the_outcome_words() {
        // a waiting run says what it waits for
        let waiting = |code: Option<&str>, approval: bool| Outcome {
            status: "waiting".to_owned(),
            code: code.map(str::to_owned),
            approval,
            ..Outcome::default()
        };
        assert_eq!(run_outcome(&waiting(Some("waiting_computer"), false)).key, "routines.outcome.waitingComputer");
        assert_eq!(run_outcome(&waiting(Some("waiting_plan"), false)).key, "routines.outcome.waitingPlan");
        assert_eq!(run_outcome(&waiting(Some("waiting_budget"), false)).key, "routines.outcome.waitingBudget");
        assert_eq!(run_outcome(&waiting(None, true)).key, "routines.outcome.waitingApproval");
        assert_eq!(run_outcome(&waiting(None, false)).key, "routines.outcome.waiting");
        // an in-line run names the routine it waits behind
        let queued = Outcome {
            status: "queued".to_owned(),
            code: Some("waiting_routine".to_owned()),
            routine: Some("Resumo".to_owned()),
            ..Outcome::default()
        };
        let words = run_outcome(&queued);
        assert_eq!(words.key, "routines.outcome.queuedBehind");
        assert_eq!(words.values.get("name").map(String::as_str), Some("Resumo"));
        // a stopped run says by whom
        let stopped = Outcome {
            status: "failed".to_owned(),
            code: Some("stopped".to_owned()),
            by_name: Some("Ada".to_owned()),
            ..Outcome::default()
        };
        assert_eq!(run_outcome(&stopped).values.get("name").map(String::as_str), Some("Ada"));
        let unnamed = Outcome { by_name: None, ..stopped.clone() };
        assert_eq!(run_outcome(&unnamed).key, "routines.code.stopped");
        // a provider's failure, a known code, and anything else
        let provider = Outcome {
            status: "failed".to_owned(),
            code: Some("provider_error".to_owned()),
            provider: Some("anthropic".to_owned()),
            ..Outcome::default()
        };
        let words = run_outcome(&provider);
        assert_eq!(words.key, "agentPage.activity.errors.provider_error");
        assert_eq!(words.values.get("provider").map(String::as_str), Some("anthropic"));
        assert_eq!(words.fallback.as_deref(), Some("routines.outcome.failed"));
        let known =
            Outcome { status: "failed".to_owned(), code: Some("budget_exceeded".to_owned()), ..Outcome::default() };
        assert_eq!(run_outcome(&known).key, "routines.code.budget_exceeded");
        let unknown = Outcome { status: "failed".to_owned(), code: Some("nope".to_owned()), ..Outcome::default() };
        assert_eq!(run_outcome(&unknown).key, "routines.outcome.failed");
        // a run that told people says so, whatever its code
        let reported =
            Outcome { status: "reported".to_owned(), code: Some("previous_running".to_owned()), ..Outcome::default() };
        assert_eq!(run_outcome(&reported).key, "routines.outcome.reported");
        assert_eq!(RUN_CODES.len(), 50);
        // what a routine at work says, and a notification's reason
        assert_eq!(at_work_words(&[queued.clone()]).values.get("name").map(String::as_str), Some("Resumo"));
        assert_eq!(at_work_words(&[]).key, "routines.runningNow");
        assert_eq!(
            routine_notification_words("routine_failed", Some("budget_exceeded")).map(|words| words.key),
            Some("routines.code.budget_exceeded".to_owned())
        );
        assert_eq!(
            routine_notification_words("routine_paused", Some("creator_left")).map(|words| words.key),
            Some("routines.pausedReason.creator_left".to_owned())
        );
        assert_eq!(routine_notification_words("routine_paused", None), None);
        assert_eq!(routine_notification_words("other", Some("x")), None);
    }

    #[test]
    fn the_pause_and_the_week() {
        // the conversation it reports to, and the one-tap fix
        assert_eq!(routine_channel_of("channel", Some("c1")).as_deref(), Some("c1"));
        assert_eq!(routine_channel_of("conversation", Some("c2")).as_deref(), Some("c2"));
        assert_eq!(routine_channel_of("dm", Some("c3")), None);
        assert_eq!(routine_channel_of("channel", None), None);
        assert_eq!(paused_fix(false, Some("agent_not_in_channel"), true), Some("add_agent"));
        assert_eq!(paused_fix(false, Some("agent_not_in_channel"), false), None);
        assert_eq!(paused_fix(false, Some("creator_left"), true), Some("take_over"));
        assert_eq!(paused_fix(false, Some("creator_no_access"), true), Some("take_over"));
        assert_eq!(paused_fix(false, Some("audience"), true), Some("take_over"));
        assert_eq!(paused_fix(false, Some("agent_archived"), true), None);
        assert_eq!(paused_fix(false, Some("failing"), true), Some("resume"));
        assert_eq!(paused_fix(false, None, true), Some("resume"));
        assert_eq!(paused_fix(true, Some("creator_left"), true), None);
        // when to read the list again
        assert_eq!(usage_pause_refetch_ms(&[("usage_paused".to_owned(), Some(10_000))], 4_000), Some(7_000));
        assert_eq!(usage_pause_refetch_ms(&[("usage_paused".to_owned(), Some(1_000))], 4_000), Some(30_000));
        assert_eq!(usage_pause_refetch_ms(&[("running".to_owned(), Some(10_000))], 4_000), None);
        assert_eq!(usage_pause_refetch_ms(&[], 4_000), None);
        // why "continue now" is greyed
        assert_eq!(usage_continue_block(false, true, true), Some("forbidden"));
        assert_eq!(usage_continue_block(true, true, true), Some("extra_off"));
        assert_eq!(usage_continue_block(true, false, true), Some("extra_used_up"));
        assert_eq!(usage_continue_block(true, false, false), None);
        // the week's health
        let week = health_words(&Health { total: 14, ok: 10, silent: 2, skipped: 1, missed: 1, failed: 1 })
            .unwrap_or_default();
        assert_eq!(week.len(), 3);
        assert_eq!(week[0].values.get("ok").map(String::as_str), Some("12"));
        assert_eq!(week[0].values.get("total").map(String::as_str), Some("14"));
        assert_eq!(week[1].values.get("count").map(String::as_str), Some("2"));
        assert_eq!(week[2].key, "routines.health.failed");
        let quiet = health_words(&Health { total: 5, ok: 5, ..Health::default() }).unwrap_or_default();
        assert_eq!(quiet.len(), 1);
        assert_eq!(health_words(&Health::default()), None);
        // its usage
        let (runs, tokens, cost) =
            usage_parts(&Usage { runs: 14, tokens: 120_000, billed_to: "plan".to_owned(), cost_nano_usd: 5 }, true)
                .unwrap_or_default();
        assert_eq!((runs, tokens, cost), (14, Some(120_000), None));
        let (_, tokens, cost) =
            usage_parts(&Usage { runs: 2, tokens: 0, billed_to: "api".to_owned(), cost_nano_usd: 420_000_000 }, true)
                .unwrap_or_default();
        assert_eq!((tokens, cost), (None, Some(0.42)));
        let (_, _, cost) =
            usage_parts(&Usage { runs: 2, billed_to: "api".to_owned(), cost_nano_usd: 420_000_000 }, false)
                .unwrap_or_default();
        assert_eq!(cost, None);
        assert_eq!(usage_parts(&Usage::default(), true), None);
    }

    #[test]
    fn the_schedule() {
        assert_eq!(runs_per_day(Some("once"), None, 0, ""), 1);
        assert_eq!(runs_per_day(Some("hourly"), Some(2), 0, ""), 12);
        assert_eq!(runs_per_day(Some("hourly"), None, 0, ""), 24);
        assert_eq!(runs_per_day(Some("daily"), None, 3, ""), 3);
        assert_eq!(runs_per_day(Some("weekly"), None, 0, ""), 1);
        assert_eq!(runs_per_day(None, None, 0, "*/15 * * * *"), 96);
        assert_eq!(runs_per_day(None, None, 0, "0 9 * * *"), 1);
        assert_eq!(runs_per_day(None, None, 0, "0 9,18 * * *"), 2);
        assert_eq!(runs_per_day(None, None, 0, ""), 1);
        // a busy computer's warning
        let named = busy_on_computer(Some("codex"), Some("Mac"), 24, true, true).unwrap_or_default();
        assert_eq!(named.key, "routines.busyComputer");
        assert_eq!(named.values.get("machine").map(String::as_str), Some("Mac"));
        assert_eq!(named.values.get("count").map(String::as_str), Some("24"));
        assert_eq!(
            busy_on_computer(Some("codex"), Some("Mac"), 24, true, false).map(|words| words.key),
            Some("routines.busyAnyComputer".to_owned())
        );
        assert_eq!(busy_on_computer(Some("codex"), Some("Mac"), 5, true, true), None);
        assert_eq!(busy_on_computer(Some("codex"), Some("Mac"), 24, false, true), None);
        assert_eq!(busy_on_computer(Some("other"), None, 24, true, true), None);
        assert_eq!(busy_on_computer(None, None, 24, true, true), None);
        // the service whose webhook brings an event
        assert_eq!(event_webhook("sentry.issue_created"), Some("sentry"));
        assert_eq!(event_webhook("github.pull_request"), Some("github"));
        assert_eq!(event_webhook("deploy.succeeded"), Some("github"));
        assert_eq!(event_webhook("made.here"), None);
        // a simple cron as a rule
        let daily = cron_rule("0 9 * * *", "UTC").unwrap_or_default();
        assert_eq!((daily.freq.as_str(), daily.times.clone()), ("daily", vec!["09:00".to_owned()]));
        let weekly = cron_rule("0 9 * * 1-5", "UTC").unwrap_or_default();
        assert_eq!(weekly.freq, "weekly");
        assert_eq!(weekly.by_weekday, ["MO", "TU", "WE", "TH", "FR"]);
        let monthly = cron_rule("0 9 1 * *", "UTC").unwrap_or_default();
        assert_eq!((monthly.freq.as_str(), monthly.by_month_day.clone()), ("monthly", vec![1]));
        let yearly = cron_rule("0 9 1 1 *", "UTC").unwrap_or_default();
        assert_eq!(
            (yearly.freq.as_str(), yearly.by_month.clone(), yearly.by_month_day.clone()),
            ("yearly", vec![1], vec![1])
        );
        let hourly = cron_rule("0 */2 * * *", "UTC").unwrap_or_default();
        assert_eq!((hourly.freq.as_str(), hourly.interval), ("hourly", 2));
        assert_eq!(cron_rule("0 * * * *", "UTC").map(|rule| rule.freq), Some("hourly".to_owned()));
        assert_eq!(cron_rule("0 9,18 * * *", "UTC").map(|rule| rule.times.len()), Some(2));
        assert_eq!(cron_rule("0 9 * *", "UTC"), None);
        assert_eq!(cron_rule("*/15 9 * * *", "UTC"), None);
        assert_eq!(cron_rule("0 9 * 1 1", "UTC"), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["busyRunsPerDay"], 24);
        assert_eq!(state["runCodes"].as_array().unwrap().len(), 50);
        assert_eq!(state["states"]["atWork"], json!([true, false]));
        assert_eq!(state["states"]["stoppable"], json!([true, true, false]));
        assert_eq!(state["states"]["stop"]["usage"], "routines.usagePause.dontRun");
        assert_eq!(state["states"]["continueOffered"], json!([true, false, true]));
        assert_eq!(state["pixels"]["count"], 3);
        assert_eq!(state["pixels"]["first"]["status"], "ok");
        assert_eq!(state["pixels"]["first"]["weight"], 2);
        assert_eq!(state["pixels"]["last"]["status"], "skipped");
        assert_eq!(state["pixels"]["statuses"]["waiting"], null);
        assert_eq!(state["outcomes"]["waiting"]["key"], "routines.outcome.waitingComputer");
        assert_eq!(state["outcomes"]["queued"]["values"]["name"], "Resumo");
        assert_eq!(state["outcomes"]["stopped"]["key"], "routines.code.stoppedBy");
        assert_eq!(state["outcomes"]["provider"]["fallback"], "routines.outcome.failed");
        assert_eq!(state["outcomes"]["unknown"]["key"], "routines.outcome.failed");
        assert_eq!(state["outcomes"]["reported"]["key"], "routines.outcome.reported");
        assert_eq!(state["outcomes"]["atWork"]["values"]["name"], "Resumo");
        assert_eq!(state["outcomes"]["atWorkNone"]["key"], "routines.runningNow");
        assert_eq!(state["notification"]["failed"]["key"], "routines.code.budget_exceeded");
        assert_eq!(state["notification"]["silentPause"], null);
        assert_eq!(state["notification"]["other"], null);
        assert_eq!(state["target"]["channel"], "c1");
        assert_eq!(state["target"]["dm"], null);
        assert_eq!(state["fix"]["add"], "add_agent");
        assert_eq!(state["fix"]["noChannel"], null);
        assert_eq!(state["fix"]["archived"], null);
        assert_eq!(state["fix"]["active"], null);
        assert_eq!(state["refetch"]["soon"], 61_000);
        assert_eq!(state["refetch"]["past"], 30_000);
        assert_eq!(state["refetch"]["none"], null);
        assert_eq!(state["block"]["forbidden"], "forbidden");
        assert_eq!(state["block"]["allowed"], null);
        assert_eq!(state["health"]["week"].as_array().unwrap().len(), 2);
        assert_eq!(state["health"]["empty"], null);
        assert_eq!(state["usage"]["plan"]["tokens"], 120_000);
        assert_eq!(state["usage"]["plan"]["costUsd"], null);
        assert_eq!(state["usage"]["api"]["tokens"], null);
        assert_eq!(state["usage"]["api"]["costUsd"], 0.42);
        assert_eq!(state["usage"]["hidden"]["costUsd"], null);
        assert_eq!(state["usage"]["none"], null);
        assert_eq!(state["perDay"]["hourly"], 12);
        assert_eq!(state["perDay"]["cron"], 96);
        assert_eq!(state["perDay"]["once"], 1);
        assert_eq!(state["busy"]["named"]["key"], "routines.busyComputer");
        assert_eq!(state["busy"]["any"]["key"], "routines.busyAnyComputer");
        assert_eq!(state["busy"]["quiet"], null);
        assert_eq!(state["webhooks"]["sentry"], "sentry");
        assert_eq!(state["webhooks"]["none"], null);
        assert_eq!(state["cron"]["daily"]["freq"], "daily");
        assert_eq!(state["cron"]["weekly"]["byWeekday"], json!(["MO", "TU", "WE", "TH", "FR"]));
        assert_eq!(state["cron"]["monthly"]["byMonthDay"], json!([1]));
        assert_eq!(state["cron"]["yearly"]["byMonth"], json!([1]));
        assert_eq!(state["cron"]["hourly"]["interval"], 2);
        assert_eq!(state["cron"]["none"], null);
        assert_eq!(state["line"], "ok · 14");
        assert_eq!(state["summary"][0]["key"], "codes");
    }
}
