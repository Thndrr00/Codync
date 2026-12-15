#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/machine-outages.ts` and `lib/outages.ts` (Apache 2.0): waiting for a
//! computer that went offline.
//!
//! The brains a computer runs, by product name; the note in a message when an agent's brain can't answer (its brain, code,
//! computer, agent and reset), and whether it is about the computer being offline rather than paused or a tool turned off;
//! how many tasks an agent (and a computer's agents) wait for; what an agent's waiting line counts (routines,
//! conversations or tasks); names as a list's parts; the notice of one outage; each agent's computer; the outages worth a
//! notice (newest first); the brains the chosen agents need; where they could go (usable targets first, a disabled one
//! keeping its reason and the brain it lacks); the target chosen at first and the one kept while usable; what "move" says
//! (moved, skipped, resumed, still waiting, its tone); whether the note waits for its computer to come back (not for room
//! or a plan's limit); where the waiting card stands (waiting, moved or back); and which brain notices a newer message or
//! the agent's own answer replaces.
//!
//! Words that need a person's language stay keys or structured facts; brain names are the products' own. Times are epoch
//! milliseconds, already parsed (a note's reset keeps its ISO text). Only `botInsights` uses this.

use serde_json::{Value, json};

/// Codes that mean the computer itself is gone (not paused or a tool turned off): the waiting card.
pub const OFFLINE_CODES: [&str; 4] = ["machine_offline", "no_session", "no_computer", "offline"];

/// `move-agents` refusals (HTTP 409/404) the UI explains; anything else is a plain failure.
pub const MOVE_ERRORS: [&str; 5] = [
    "machine.target_offline",
    "machine.target_not_found",
    "machine.target_same",
    "machine.target_paused",
    "machine.not_found",
];

/// The brain a computer runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComputerBrain {
    #[default]
    ClaudeCode,
    Codex,
    Cursor,
    Opencode,
    Grok,
    Antigravity,
    Devin,
}

impl ComputerBrain {
    /// The word the brain is stored and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            ComputerBrain::ClaudeCode => "claude_code",
            ComputerBrain::Codex => "codex",
            ComputerBrain::Cursor => "cursor",
            ComputerBrain::Opencode => "opencode",
            ComputerBrain::Grok => "grok",
            ComputerBrain::Antigravity => "antigravity",
            ComputerBrain::Devin => "devin",
        }
    }

    /// A brain read from its own word or its product's name.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "claude_code" | "Claude Code" => Some(ComputerBrain::ClaudeCode),
            "codex" | "Codex" => Some(ComputerBrain::Codex),
            "cursor" | "Cursor" => Some(ComputerBrain::Cursor),
            "opencode" | "OpenCode" => Some(ComputerBrain::Opencode),
            "grok" | "Grok Build" => Some(ComputerBrain::Grok),
            "antigravity" | "Antigravity CLI" => Some(ComputerBrain::Antigravity),
            "devin" | "Devin CLI" => Some(ComputerBrain::Devin),
            _ => None,
        }
    }
}

/// An agent waiting for an offline computer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutageAgent {
    pub agent_id: String,
    pub name: String,
    pub brain: ComputerBrain,
    pub routines: i64,
    pub conversations: i64,
}

/// A computer that went offline with agents waiting for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outage {
    pub machine_id: String,
    pub name: String,
    pub platform: String,
    /// The workspace's own computer.
    pub managed: bool,
    pub offline_since: i64,
    /// Away for what we do to it: it comes back by itself.
    pub moving: bool,
    pub agents: Vec<OutageAgent>,
    pub waiting_runs: i64,
}

/// A computer an outage's agents could move to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutageTarget {
    pub machine_id: String,
    pub name: String,
    pub platform: String,
    pub managed: bool,
    pub online: bool,
    pub brains: Vec<ComputerBrain>,
    /// `offline`, `paused` or none.
    pub reason_off: Option<String>,
}

/// "Where to", as the switch offers it: a target with its reason when it can't take the agents now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TargetOption {
    pub key: String,
    pub machine_id: String,
    pub name: String,
    pub platform: String,
    pub managed: bool,
    pub online: bool,
    pub brains: Vec<ComputerBrain>,
    pub enabled: bool,
    pub reason: Option<String>,
    /// The brain it lacks, when that is the reason.
    pub missing: Option<ComputerBrain>,
}

/// What `move-agents` answered.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MoveResult {
    pub moved: Vec<String>,
    pub skipped: Vec<String>,
    pub resumed: i64,
    pub still_waiting: i64,
    pub plan_dropped: usize,
}

/// What "move" says after it: its counts and its tone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MoveOutcome {
    pub moved: i64,
    pub skipped: i64,
    pub resumed: i64,
    pub still_waiting: i64,
    /// `none` (nobody moved), `partial` (some skipped) or `done`.
    pub tone: &'static str,
}

/// The note in a message when an agent's brain can't answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrainUnavailable {
    pub brain: ComputerBrain,
    pub code: Option<String>,
    pub machine_id: Option<String>,
    pub agent_id: Option<String>,
    /// The plan's reset, as its ISO text.
    pub resets_at: Option<String>,
}

/// Where the waiting card stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum WaitCard {
    Waiting {
        machine_id: String,
        computer: String,
        waiting: bool,
        maintenance: bool,
    },
    Moved {
        machine_id: String,
        computer: String,
    },
    Back {
        machine_id: String,
    },
    #[default]
    Unknown,
}

impl WaitCard {
    /// The card as its client reads it.
    pub fn to_json(&self) -> Value {
        match self {
            WaitCard::Waiting { machine_id, computer, waiting, maintenance } => json!({
                "kind": "waiting",
                "machineId": machine_id,
                "computer": computer,
                "waiting": waiting,
                "maintenance": maintenance,
            }),
            WaitCard::Moved { machine_id, computer } => {
                json!({ "kind": "moved", "machineId": machine_id, "computer": computer })
            }
            WaitCard::Back { machine_id } => json!({ "kind": "back", "machineId": machine_id }),
            WaitCard::Unknown => json!({ "kind": "unknown" }),
        }
    }
}

/// One message, as the brain notices' replacement reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Notice {
    pub id: String,
    pub thread_id: Option<String>,
    /// Its agent, for a brain notice or any message the agent wrote.
    pub agent_id: Option<String>,
    /// The computer or brain a notice is about; none for other messages.
    pub machine_key: Option<String>,
    pub created_at: i64,
}

/// The brain's product name (never translated).
pub fn brain_name(brain: Option<&str>) -> &'static str {
    match ComputerBrain::parse(brain.unwrap_or("")) {
        Some(ComputerBrain::Codex) => "Codex",
        Some(ComputerBrain::Cursor) => "Cursor",
        Some(ComputerBrain::Opencode) => "OpenCode",
        Some(ComputerBrain::Grok) => "Grok Build",
        Some(ComputerBrain::Antigravity) => "Antigravity CLI",
        Some(ComputerBrain::Devin) => "Devin CLI",
        _ => "Claude Code",
    }
}

/// The note in a message's meta, when it is one (`bodyCode` `brain_unavailable`).
pub fn brain_unavailable_of(meta: &Value) -> Option<BrainUnavailable> {
    if meta.get("bodyCode").and_then(Value::as_str) != Some("brain_unavailable") {
        return None;
    }
    let object = meta.get("brainUnavailable").and_then(Value::as_object);
    let params = meta.get("bodyParams").and_then(Value::as_object);
    let text = |object: Option<&serde_json::Map<String, Value>>, key: &str| {
        object.and_then(|object| object.get(key)).and_then(Value::as_str).filter(|text| !text.is_empty())
    };
    let brain =
        text(object, "brain").or_else(|| text(params, "brain")).and_then(ComputerBrain::parse).unwrap_or_default();
    Some(BrainUnavailable {
        brain,
        code: text(object, "code").map(str::to_owned),
        machine_id: text(object, "machineId").map(str::to_owned),
        agent_id: text(object, "agentId").map(str::to_owned),
        resets_at: text(object, "resetsAt").map(str::to_owned),
    })
}

/// The notice is about the computer being offline (the card), not a pause or a tool turned off.
pub fn is_offline_notice(info: &BrainUnavailable) -> bool {
    info.code.as_deref().is_none_or(|code| OFFLINE_CODES.contains(&code))
}

/// How many tasks an agent has waiting for the computer.
pub fn agent_waiting_total(agent: &OutageAgent) -> i64 {
    agent.routines.max(0) + agent.conversations.max(0)
}

/// The tasks waiting for a computer: the server's count, else the agents' sum.
pub fn outage_task_count(outage: &Outage) -> i64 {
    if outage.waiting_runs > 0 {
        return outage.waiting_runs;
    }
    outage.agents.iter().map(agent_waiting_total).sum()
}

/// What an agent's waiting line counts: routines or conversations when only one kind waits, tasks when both do.
pub fn agent_waiting_phrase(agent: &OutageAgent) -> Option<(&'static str, i64)> {
    let routines = agent.routines.max(0);
    let conversations = agent.conversations.max(0);
    if routines == 0 && conversations == 0 {
        return None;
    }
    if conversations == 0 {
        return Some(("routines", routines));
    }
    if routines == 0 {
        return Some(("conversations", conversations));
    }
    Some(("tasks", routines + conversations))
}

/// Names as a list's parts: the first two and how many more.
pub fn names_parts(names: &[String]) -> (String, Option<String>, i64) {
    (names.first().cloned().unwrap_or_default(), names.get(1).cloned(), (names.len() as i64).saturating_sub(2))
}

/// The notice of one outage: the computer, who waits for it (names) and how many tasks.
pub fn outage_notice(outage: &Outage) -> Value {
    let names: Vec<String> = outage.agents.iter().map(|agent| agent.name.clone()).collect();
    let (first, second, more) = names_parts(&names);
    json!({
        "machineId": outage.machine_id,
        "computer": outage.name,
        "platform": outage.platform,
        "first": first,
        "second": second,
        "more": more,
        "agentIds": outage.agents.iter().map(|agent| agent.agent_id.clone()).collect::<Vec<_>>(),
        "tasks": outage_task_count(outage),
    })
}

/// Each agent waiting for an offline computer: that computer's name (the first outage that lists it).
pub fn waiting_computer_by_agent(outages: &[Outage]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for outage in outages {
        for agent in &outage.agents {
            if !out.iter().any(|(agent_id, _)| *agent_id == agent.agent_id) {
                out.push((agent.agent_id.clone(), outage.name.clone()));
            }
        }
    }
    out
}

/// The outages worth a notice: some agent waits for the computer (newest outage first).
pub fn visible_outages(outages: &[Outage]) -> Vec<Outage> {
    let mut visible: Vec<Outage> = outages.iter().filter(|outage| !outage.agents.is_empty()).cloned().collect();
    visible.sort_by(|a, b| b.offline_since.cmp(&a.offline_since));
    visible
}

/// The brains the chosen agents need.
pub fn brains_needed(outage: &Outage, agent_ids: &[String]) -> Vec<ComputerBrain> {
    let mut needed: Vec<ComputerBrain> = Vec::new();
    for agent in &outage.agents {
        if agent_ids.contains(&agent.agent_id) && !needed.contains(&agent.brain) {
            needed.push(agent.brain);
        }
    }
    needed
}

/// "Where to", as on the web: every other computer, the usable ones first, a disabled one keeping its reason.
pub fn target_options(outage: &Outage, targets: &[OutageTarget], agent_ids: &[String]) -> Vec<TargetOption> {
    let mut all: Vec<ComputerBrain> = Vec::new();
    for agent in &outage.agents {
        if !all.contains(&agent.brain) {
            all.push(agent.brain);
        }
    }
    let needed = brains_needed(outage, agent_ids);
    // With nobody checked, a target is measured against everyone (the button is off anyway).
    let wanted = if needed.is_empty() { all } else { needed };
    let mut options: Vec<TargetOption> = Vec::new();
    for target in targets {
        if target.machine_id == outage.machine_id {
            continue;
        }
        let missing = wanted.iter().find(|brain| !target.brains.contains(brain)).copied();
        let reason = if !target.online {
            Some("offline".to_owned())
        } else if let Some(reason) = &target.reason_off {
            Some(reason.clone())
        } else if missing.is_some() {
            Some("missing_brain".to_owned())
        } else {
            None
        };
        options.push(TargetOption {
            key: format!("m:{}", target.machine_id),
            machine_id: target.machine_id.clone(),
            name: target.name.clone(),
            platform: target.platform.clone(),
            managed: target.managed,
            online: target.online,
            brains: target.brains.clone(),
            enabled: reason.is_none(),
            reason: reason.clone(),
            missing: if reason.as_deref() == Some("missing_brain") { missing } else { None },
        });
    }
    options.sort_by_key(|option| if option.enabled { 0 } else { 1 });
    options
}

/// The option chosen at first: the first usable one, else none.
fn default_target_key(options: &[TargetOption]) -> Option<String> {
    options.iter().find(|option| option.enabled).map(|option| option.key.clone())
}

/// The chosen key, kept only while it is still usable; else the default.
pub fn picked_target_key(options: &[TargetOption], picked: Option<&str>) -> Option<String> {
    if let Some(picked) = picked {
        if options.iter().any(|option| option.key == picked && option.enabled) {
            return Some(picked.to_owned());
        }
    }
    default_target_key(options)
}

/// What "move" says after it: how many moved, how many tasks resumed, what still waits and its tone.
pub fn move_outcome(result: &MoveResult) -> MoveOutcome {
    MoveOutcome {
        moved: result.moved.len() as i64,
        skipped: result.skipped.len() as i64,
        resumed: result.resumed.max(0),
        still_waiting: result.still_waiting.max(0),
        tone: if result.moved.is_empty() {
            "none"
        } else if !result.skipped.is_empty() {
            "partial"
        } else {
            "done"
        },
    }
}

/// The note waits for its computer to come back, not for room on one that is there nor for a plan's limit to reset.
pub fn waits_for_computer(info: Option<&BrainUnavailable>) -> bool {
    info.is_some_and(|info| {
        info.machine_id.as_deref().is_some_and(|machine| !machine.is_empty())
            && info.code.as_deref() != Some("busy")
            && info.code.as_deref() != Some("plan_limit")
    })
}

/// Where the card stands: still waiting, moved, back, or unknown when the outages aren't loaded.
pub fn wait_card_state(info: &BrainUnavailable, outages: Option<&[Outage]>, author_id: Option<&str>) -> WaitCard {
    let (Some(machine_id), Some(outages)) = (info.machine_id.clone(), outages) else {
        return WaitCard::Unknown;
    };
    let Some(outage) = outages.iter().find(|outage| outage.machine_id == machine_id) else {
        return WaitCard::Back { machine_id };
    };
    let agent_id = info.agent_id.clone().or_else(|| author_id.map(str::to_owned));
    let waiting =
        agent_id.as_deref().and_then(|agent_id| outage.agents.iter().find(|agent| agent.agent_id == agent_id));
    if agent_id.is_some() && waiting.is_none() {
        return WaitCard::Moved { machine_id: outage.machine_id.clone(), computer: outage.name.clone() };
    }
    WaitCard::Waiting {
        machine_id: outage.machine_id.clone(),
        computer: outage.name.clone(),
        waiting: waiting.is_some(),
        maintenance: outage.moving,
    }
}

/// One card per agent and computer: the brain notices a newer message or the agent's own answer replaces.
pub fn superseded_brain_notices(notices: &[Notice]) -> Vec<String> {
    let mut last_said: Vec<(String, String, i64)> = Vec::new();
    for notice in notices {
        let Some(agent) = &notice.agent_id else { continue };
        let thread = notice.thread_id.clone().unwrap_or_default();
        match last_said
            .iter_mut()
            .find(|(known, id, _)| known.as_str() == thread.as_str() && id.as_str() == agent.as_str())
        {
            Some((_, _, at)) => *at = (*at).max(notice.created_at),
            None => last_said.push((thread, agent.clone(), notice.created_at)),
        }
    }
    let mut hidden: Vec<String> = Vec::new();
    let mut newest: Vec<(String, String, String, String, i64)> = Vec::new();
    for notice in notices {
        let (Some(agent), Some(machine_key)) = (&notice.agent_id, &notice.machine_key) else { continue };
        let thread = notice.thread_id.clone().unwrap_or_default();
        let later = last_said
            .iter()
            .find(|(known, id, _)| known.as_str() == thread.as_str() && id.as_str() == agent.as_str())
            .map(|(_, _, at)| *at)
            .unwrap_or(0);
        if later > notice.created_at && !hidden.contains(&notice.id) {
            hidden.push(notice.id.clone());
        }
        match newest.iter_mut().find(|(known, id, key, _, _)| {
            known.as_str() == thread.as_str() && id.as_str() == agent.as_str() && key.as_str() == machine_key.as_str()
        }) {
            None => {
                newest.push((thread, agent.clone(), machine_key.clone(), notice.id.clone(), notice.created_at));
            }
            Some((_, _, _, id, at)) => {
                if notice.created_at >= *at {
                    if !hidden.contains(id) {
                        hidden.push((*id).clone());
                    }
                    *id = notice.id.clone();
                    *at = notice.created_at;
                } else if !hidden.contains(&notice.id) {
                    hidden.push(notice.id.clone());
                }
            }
        }
    }
    hidden
}

fn brain_list(brains: &[ComputerBrain]) -> Vec<&'static str> {
    brains.iter().map(|brain| brain.as_str()).collect()
}

fn names_json(names: &[String]) -> Value {
    let (first, second, more) = names_parts(names);
    json!({ "first": first, "second": second, "more": more })
}

fn phrase_json(phrase: Option<(&'static str, i64)>) -> Value {
    match phrase {
        Some((kind, count)) => json!({ "kind": kind, "count": count }),
        None => Value::Null,
    }
}

fn target_json(option: &TargetOption) -> Value {
    json!({
        "key": option.key,
        "machineId": option.machine_id,
        "name": option.name,
        "platform": option.platform,
        "managed": option.managed,
        "online": option.online,
        "brains": brain_list(&option.brains),
        "enabled": option.enabled,
        "reason": option.reason,
        "missing": option.missing.map(ComputerBrain::as_str),
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_700_000_000_000;
    let claude = OutageAgent {
        agent_id: "a1".to_owned(),
        name: "Ada".to_owned(),
        brain: ComputerBrain::ClaudeCode,
        routines: 2,
        conversations: 1,
    };
    let codex = OutageAgent {
        agent_id: "a2".to_owned(),
        name: "Theo".to_owned(),
        brain: ComputerBrain::Codex,
        routines: 0,
        conversations: 2,
    };
    let idle = OutageAgent { agent_id: "a3".to_owned(), name: "Íris".to_owned(), ..OutageAgent::default() };
    let outage = Outage {
        machine_id: "m1".to_owned(),
        name: "Mac".to_owned(),
        platform: "macos".to_owned(),
        managed: false,
        offline_since: now - 60_000,
        moving: false,
        agents: vec![claude.clone(), codex.clone()],
        waiting_runs: 0,
    };
    let moving = Outage { moving: true, ..outage.clone() };
    let moved_outage = Outage { agents: vec![claude.clone()], ..outage.clone() };
    let empty = Outage {
        machine_id: "m2".to_owned(),
        name: "PC".to_owned(),
        platform: "windows".to_owned(),
        offline_since: now - 30_000,
        ..Outage::default()
    };
    let newer = Outage {
        machine_id: "m3".to_owned(),
        name: "Linux".to_owned(),
        offline_since: now - 10_000,
        agents: vec![idle.clone()],
        ..Outage::default()
    };
    let targets = vec![
        OutageTarget {
            machine_id: "m2".to_owned(),
            name: "PC".to_owned(),
            platform: "windows".to_owned(),
            online: true,
            brains: vec![ComputerBrain::ClaudeCode, ComputerBrain::Codex],
            ..OutageTarget::default()
        },
        OutageTarget {
            machine_id: "m4".to_owned(),
            name: "Server".to_owned(),
            online: false,
            ..OutageTarget::default()
        },
        OutageTarget {
            machine_id: "m5".to_owned(),
            name: "Laptop".to_owned(),
            online: true,
            brains: vec![ComputerBrain::ClaudeCode],
            ..OutageTarget::default()
        },
    ];
    let options = target_options(&outage, &targets, &[]);
    let needed = brains_needed(&outage, &["a1".to_owned(), "a2".to_owned()]);
    let chosen = brain_list(&needed);
    let default_key = default_target_key(&options);
    let picked = picked_target_key(&options, Some("m:4"));
    let kept = picked_target_key(&options, Some("m:m2"));
    let mixed = MoveResult {
        moved: vec!["a1".to_owned()],
        skipped: vec!["a2".to_owned()],
        resumed: 2,
        still_waiting: 1,
        plan_dropped: 0,
    };
    let clean = MoveResult { moved: vec!["a1".to_owned(), "a2".to_owned()], resumed: 3, ..MoveResult::default() };
    let offline_note = BrainUnavailable {
        brain: ComputerBrain::Codex,
        code: Some("machine_offline".to_owned()),
        machine_id: Some("m1".to_owned()),
        agent_id: Some("a2".to_owned()),
        resets_at: None,
    };
    let busy = BrainUnavailable { code: Some("busy".to_owned()), ..offline_note.clone() };
    let notices = vec![
        Notice {
            id: "n1".to_owned(),
            thread_id: Some("t1".to_owned()),
            agent_id: Some("a1".to_owned()),
            machine_key: Some("m1".to_owned()),
            created_at: 100,
        },
        Notice {
            id: "n2".to_owned(),
            thread_id: Some("t1".to_owned()),
            agent_id: Some("a1".to_owned()),
            machine_key: Some("m1".to_owned()),
            created_at: 200,
        },
        Notice {
            id: "n3".to_owned(),
            thread_id: Some("t1".to_owned()),
            agent_id: Some("a1".to_owned()),
            machine_key: Some("m2".to_owned()),
            created_at: 300,
        },
        Notice {
            id: "m4".to_owned(),
            thread_id: Some("t1".to_owned()),
            agent_id: Some("a1".to_owned()),
            created_at: 400,
            ..Notice::default()
        },
    ];
    let hidden = superseded_brain_notices(&notices);
    let waiting_pair = waiting_computer_by_agent(&[outage.clone(), empty.clone()]);
    json!({
        "headline": "7 brains · 3 outages",
        "tone": "accent",
        "icon": "desktopcomputer.trianglebadge.exclamationmark",
        "offlineCodes": OFFLINE_CODES,
        "moveErrors": MOVE_ERRORS,
        "brains": {
            "claudeCode": brain_name(Some("claude_code")),
            "codex": brain_name(Some("codex")),
            "opencode": brain_name(Some("opencode")),
            "unknown": brain_name(None),
        },
        "names": {
            "first": names_json(&["Ada".to_owned(), "Theo".to_owned(), "Íris".to_owned()]),
            "none": names_json(&[]),
        },
        "notice": outage_notice(&outage),
        "counts": {
            "total": agent_waiting_total(&claude),
            "tasks": outage_task_count(&outage),
            "serverTasks": outage_task_count(&Outage { waiting_runs: 5, ..outage.clone() }),
            "idle": agent_waiting_total(&idle),
        },
        "phrases": {
            "routines": phrase_json(agent_waiting_phrase(&OutageAgent { conversations: 0, ..claude.clone() })),
            "conversations": phrase_json(agent_waiting_phrase(&OutageAgent { routines: 0, ..codex.clone() })),
            "tasks": phrase_json(agent_waiting_phrase(&claude)),
            "none": phrase_json(agent_waiting_phrase(&idle)),
        },
        "visible": {
            "count": visible_outages(&[empty.clone(), outage.clone(), newer.clone()]).len(),
            "first": visible_outages(&[empty.clone(), outage.clone(), newer.clone()]).first().map(|outage| outage.name.clone()),
        },
        "waiting": {
            "count": waiting_pair.len(),
            "agents": waiting_pair.iter().map(|(agent_id, _)| agent_id.clone()).collect::<Vec<_>>(),
        },
        "needed": chosen,
        "targets": {
            "count": options.len(),
            "enabled": options.iter().filter(|option| option.enabled).count(),
            "keys": options.iter().map(|option| option.key.clone()).collect::<Vec<_>>(),
            "first": options.first().map(target_json),
            "offline": options.iter().find(|option| option.reason.as_deref() == Some("offline")).map(target_json),
            "missing": options.iter().find(|option| option.reason.as_deref() == Some("missing_brain")).map(target_json),
        },
        "keys": { "default": default_key, "picked": picked, "kept": kept },
        "move": {
            "mixed": { "moved": move_outcome(&mixed).moved, "skipped": move_outcome(&mixed).skipped, "resumed": move_outcome(&mixed).resumed, "stillWaiting": move_outcome(&mixed).still_waiting, "tone": move_outcome(&mixed).tone },
            "clean": { "moved": move_outcome(&clean).moved, "skipped": move_outcome(&clean).skipped, "resumed": move_outcome(&clean).resumed, "stillWaiting": move_outcome(&clean).still_waiting, "tone": move_outcome(&clean).tone },
        },
        "cards": {
            "waiting": wait_card_state(&offline_note, Some(&[outage.clone()]), None).to_json(),
            "moved": wait_card_state(&offline_note, Some(&[moved_outage]), None).to_json(),
            "maintenance": wait_card_state(&offline_note, Some(&[moving]), None).to_json(),
            "back": wait_card_state(&BrainUnavailable { machine_id: Some("m9".to_owned()), ..offline_note.clone() }, Some(&[outage.clone()]), None).to_json(),
            "unknown": wait_card_state(&BrainUnavailable { machine_id: None, ..offline_note.clone() }, None, None).to_json(),
        },
        "waits": {
            "offline": waits_for_computer(Some(&offline_note)),
            "busy": waits_for_computer(Some(&busy)),
            "none": waits_for_computer(None),
        },
        "notices": {
            "hidden": hidden,
            "offline": is_offline_notice(&offline_note),
            "busy": is_offline_notice(&busy),
        },
        "meta": brain_unavailable_of(&json!({ "bodyCode": "brain_unavailable", "brainUnavailable": { "brain": "codex", "code": "machine_offline", "machineId": "m1" }, "bodyParams": { "brain": "Codex" } })).map(|info| json!({
            "brain": info.brain.as_str(),
            "code": info.code,
            "machineId": info.machine_id,
        })),
        "line": format!("{} · {}", ComputerBrain::Codex.as_str(), OFFLINE_CODES.len()),
        "summary": [
            { "key": "brains", "value": "7" },
            { "key": "outages", "value": "3" },
            { "key": "targets", "value": options.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agent(agent_id: &str, brain: ComputerBrain, routines: i64, conversations: i64) -> OutageAgent {
        OutageAgent { agent_id: agent_id.to_owned(), name: agent_id.to_owned(), brain, routines, conversations }
    }

    fn outage() -> Outage {
        Outage {
            machine_id: "m1".to_owned(),
            name: "Mac".to_owned(),
            platform: "macos".to_owned(),
            offline_since: 100,
            agents: vec![agent("a1", ComputerBrain::ClaudeCode, 2, 1), agent("a2", ComputerBrain::Codex, 0, 2)],
            ..Outage::default()
        }
    }

    #[test]
    fn the_brains_and_the_note() {
        assert_eq!(brain_name(Some("codex")), "Codex");
        assert_eq!(brain_name(Some("opencode")), "OpenCode");
        assert_eq!(brain_name(Some("antigravity")), "Antigravity CLI");
        assert_eq!(brain_name(Some("devin")), "Devin CLI");
        assert_eq!(brain_name(Some("nope")), "Claude Code");
        assert_eq!(brain_name(None), "Claude Code");
        assert_eq!(ComputerBrain::parse("Grok Build"), Some(ComputerBrain::Grok));
        assert_eq!(ComputerBrain::parse("nope"), None);
        assert_eq!(ComputerBrain::Opencode.as_str(), "opencode");
        // the note in a message's meta
        let meta = json!({
            "bodyCode": "brain_unavailable",
            "brainUnavailable": { "brain": "codex", "code": "machine_offline", "machineId": "m1", "agentId": "a2", "resetsAt": "2026-01-01T00:00:00Z" },
        });
        let info = brain_unavailable_of(&meta).unwrap_or_default();
        assert_eq!(info.brain, ComputerBrain::Codex);
        assert_eq!(info.code.as_deref(), Some("machine_offline"));
        assert_eq!(info.machine_id.as_deref(), Some("m1"));
        assert_eq!(info.agent_id.as_deref(), Some("a2"));
        assert_eq!(info.resets_at.as_deref(), Some("2026-01-01T00:00:00Z"));
        // the product's name says the brain when the word is missing
        let named =
            json!({ "bodyCode": "brain_unavailable", "brainUnavailable": {}, "bodyParams": { "brain": "Grok Build" } });
        assert_eq!(brain_unavailable_of(&named).map(|info| info.brain), Some(ComputerBrain::Grok));
        assert_eq!(brain_unavailable_of(&json!({ "bodyCode": "other" })), None);
        assert_eq!(brain_unavailable_of(&json!({})), None);
        // offline, or only paused or a tool off
        assert!(is_offline_notice(&info));
        assert!(is_offline_notice(&BrainUnavailable::default()));
        assert!(!is_offline_notice(&BrainUnavailable { code: Some("tool_off".to_owned()), ..info.clone() }));
        // what waits, and for how long
        let a1 = agent("a1", ComputerBrain::ClaudeCode, 2, 1);
        let a2 = agent("a2", ComputerBrain::Codex, 0, 2);
        let a3 = agent("a3", ComputerBrain::Devin, 0, 0);
        assert_eq!(agent_waiting_total(&a1), 3);
        assert_eq!(agent_waiting_total(&OutageAgent { routines: -2, conversations: 1, ..a1.clone() }), 1);
        assert_eq!(agent_waiting_phrase(&a1), Some(("tasks", 3)));
        assert_eq!(agent_waiting_phrase(&a2), Some(("conversations", 2)));
        assert_eq!(agent_waiting_phrase(&OutageAgent { conversations: 0, ..a1.clone() }), Some(("routines", 2)));
        assert_eq!(agent_waiting_phrase(&a3), None);
        let outage = Outage { agents: vec![a1, a2], waiting_runs: 0, ..Outage::default() };
        assert_eq!(outage_task_count(&outage), 5);
        assert_eq!(outage_task_count(&Outage { waiting_runs: 4, ..outage.clone() }), 4);
        // names as a list's parts
        assert_eq!(
            names_parts(&["Ada".to_owned(), "Theo".to_owned(), "Íris".to_owned()]),
            ("Ada".to_owned(), Some("Theo".to_owned()), 1)
        );
        assert_eq!(names_parts(&[]), (String::new(), None, 0));
        // the notice
        let notice = outage_notice(&outage);
        assert_eq!(notice["computer"], "");
        assert_eq!(notice["first"], "a1");
        assert_eq!(notice["second"], "a2");
        assert_eq!(notice["more"], 0);
        assert_eq!(notice["tasks"], 5);
    }

    #[test]
    fn the_outages_and_the_targets() {
        let outage = outage();
        let a3 = agent("a3", ComputerBrain::Devin, 1, 0);
        let empty =
            Outage { machine_id: "m2".to_owned(), name: "PC".to_owned(), offline_since: 300, ..Outage::default() };
        let newer = Outage {
            machine_id: "m3".to_owned(),
            name: "Linux".to_owned(),
            offline_since: 200,
            agents: vec![a3],
            ..Outage::default()
        };
        // each agent's computer
        assert_eq!(
            waiting_computer_by_agent(&[outage.clone(), empty.clone()]),
            [("a1".to_owned(), "Mac".to_owned()), ("a2".to_owned(), "Mac".to_owned())]
        );
        // the outages worth a notice, newest first
        let visible = visible_outages(&[empty.clone(), outage.clone(), newer.clone()]);
        assert_eq!(visible.iter().map(|outage| outage.machine_id.as_str()).collect::<Vec<_>>(), ["m3", "m1"]);
        assert!(visible_outages(&[empty]).is_empty());
        // the brains the chosen agents need
        assert_eq!(
            brains_needed(&outage, &["a1".to_owned(), "a2".to_owned()]),
            [ComputerBrain::ClaudeCode, ComputerBrain::Codex]
        );
        assert_eq!(brains_needed(&outage, &["a2".to_owned()]), [ComputerBrain::Codex]);
        assert!(brains_needed(&outage, &[]).is_empty());
        // where they could go: every other computer, usable first, a disabled one keeping its reason and missing brain
        let targets = vec![
            OutageTarget {
                machine_id: "m4".to_owned(),
                name: "Server".to_owned(),
                online: false,
                ..OutageTarget::default()
            },
            OutageTarget {
                machine_id: "m5".to_owned(),
                name: "Laptop".to_owned(),
                online: true,
                brains: vec![ComputerBrain::ClaudeCode],
                ..OutageTarget::default()
            },
            OutageTarget {
                machine_id: "m2".to_owned(),
                name: "PC".to_owned(),
                online: true,
                brains: vec![ComputerBrain::ClaudeCode, ComputerBrain::Codex],
                ..OutageTarget::default()
            },
            OutageTarget {
                machine_id: "m1".to_owned(),
                name: "Mac".to_owned(),
                online: true,
                ..OutageTarget::default()
            },
        ];
        let options = target_options(&outage, &targets, &[]);
        assert_eq!(options.iter().map(|option| option.key.as_str()).collect::<Vec<_>>(), ["m:m2", "m:m4", "m:m5"]);
        assert!(options[0].enabled);
        assert_eq!(options[1].reason.as_deref(), Some("offline"));
        assert_eq!(options[1].missing, None);
        assert_eq!(options[2].reason.as_deref(), Some("missing_brain"));
        assert_eq!(options[2].missing, Some(ComputerBrain::Codex));
        // a server reason passes through
        let paused = OutageTarget {
            machine_id: "m6".to_owned(),
            name: "Old".to_owned(),
            online: true,
            reason_off: Some("paused".to_owned()),
            brains: vec![ComputerBrain::ClaudeCode, ComputerBrain::Codex],
            ..OutageTarget::default()
        };
        let paused = target_options(&outage, &[paused], &[]);
        assert_eq!(paused[0].reason.as_deref(), Some("paused"));
        assert!(!paused[0].enabled);
        // the chosen target, and the one kept while usable
        assert_eq!(default_target_key(&options).as_deref(), Some("m:m2"));
        assert_eq!(picked_target_key(&options, Some("m:m5")).as_deref(), Some("m:m2"));
        assert_eq!(picked_target_key(&options, Some("m:m2")).as_deref(), Some("m:m2"));
        assert_eq!(picked_target_key(&[], None), None);
        // what "move" says
        let mixed = MoveResult {
            moved: vec!["a1".to_owned()],
            skipped: vec!["a2".to_owned()],
            resumed: 2,
            still_waiting: 1,
            ..MoveResult::default()
        };
        let outcome = move_outcome(&mixed);
        assert_eq!((outcome.moved, outcome.skipped, outcome.tone), (1, 1, "partial"));
        assert_eq!((outcome.resumed, outcome.still_waiting), (2, 1));
        let clean = MoveResult { moved: vec!["a1".to_owned()], ..MoveResult::default() };
        assert_eq!(move_outcome(&clean).tone, "done");
        assert_eq!(move_outcome(&MoveResult::default()).tone, "none");
        assert_eq!(move_outcome(&MoveResult { resumed: -3, ..MoveResult::default() }).resumed, 0);
    }

    #[test]
    fn the_cards_and_the_notices() {
        let outage = outage();
        let moving = Outage { moving: true, ..outage.clone() };
        let note = BrainUnavailable {
            brain: ComputerBrain::Codex,
            code: Some("machine_offline".to_owned()),
            machine_id: Some("m1".to_owned()),
            agent_id: Some("a2".to_owned()),
            ..BrainUnavailable::default()
        };
        // whether the note waits for the computer, not for room or a plan's limit
        assert!(waits_for_computer(Some(&note)));
        assert!(!waits_for_computer(Some(&BrainUnavailable { code: Some("busy".to_owned()), ..note.clone() })));
        assert!(!waits_for_computer(Some(&BrainUnavailable { code: Some("plan_limit".to_owned()), ..note.clone() })));
        assert!(!waits_for_computer(Some(&BrainUnavailable { machine_id: None, ..note.clone() })));
        assert!(!waits_for_computer(None));
        // where the card stands
        assert_eq!(
            wait_card_state(&note, Some(&[outage.clone()]), None),
            WaitCard::Waiting {
                machine_id: "m1".to_owned(),
                computer: "Mac".to_owned(),
                waiting: true,
                maintenance: false,
            }
        );
        assert_eq!(
            wait_card_state(&note, Some(&[moving.clone()]), None),
            WaitCard::Waiting {
                machine_id: "m1".to_owned(),
                computer: "Mac".to_owned(),
                waiting: true,
                maintenance: true,
            }
        );
        let elsewhere = BrainUnavailable { agent_id: Some("a9".to_owned()), ..note.clone() };
        assert_eq!(
            wait_card_state(&elsewhere, Some(&[outage.clone()]), None),
            WaitCard::Moved { machine_id: "m1".to_owned(), computer: "Mac".to_owned() }
        );
        let back = BrainUnavailable { machine_id: Some("m9".to_owned()), ..note.clone() };
        assert_eq!(
            wait_card_state(&back, Some(&[outage.clone()]), None),
            WaitCard::Back { machine_id: "m9".to_owned() }
        );
        assert_eq!(wait_card_state(&note, None, None), WaitCard::Unknown);
        // the author is the agent when the note doesn't say
        let anonymous = BrainUnavailable { agent_id: None, ..note.clone() };
        assert_eq!(
            wait_card_state(&anonymous, Some(&[outage.clone()]), Some("a1")),
            WaitCard::Waiting {
                machine_id: "m1".to_owned(),
                computer: "Mac".to_owned(),
                waiting: true,
                maintenance: false,
            }
        );
        assert_eq!(WaitCard::Unknown.to_json(), json!({ "kind": "unknown" }));
        // one card per agent and computer: a newer notice, or the agent's own answer, replaces the older
        let notices = vec![
            Notice {
                id: "n1".to_owned(),
                thread_id: Some("t1".to_owned()),
                agent_id: Some("a1".to_owned()),
                machine_key: Some("m1".to_owned()),
                created_at: 100,
            },
            Notice {
                id: "n2".to_owned(),
                thread_id: Some("t1".to_owned()),
                agent_id: Some("a1".to_owned()),
                machine_key: Some("m1".to_owned()),
                created_at: 200,
            },
            Notice {
                id: "n3".to_owned(),
                thread_id: Some("t1".to_owned()),
                agent_id: Some("a1".to_owned()),
                machine_key: Some("m2".to_owned()),
                created_at: 300,
            },
            Notice {
                id: "m4".to_owned(),
                thread_id: Some("t1".to_owned()),
                agent_id: Some("a1".to_owned()),
                created_at: 400,
                ..Notice::default()
            },
            Notice {
                id: "x1".to_owned(),
                thread_id: Some("t2".to_owned()),
                agent_id: None,
                machine_key: Some("m1".to_owned()),
                created_at: 500,
            },
        ];
        assert_eq!(superseded_brain_notices(&notices), ["n1", "n2", "n3"]);
        assert!(superseded_brain_notices(&[]).is_empty());
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["offlineCodes"].as_array().unwrap().len(), 4);
        assert_eq!(state["moveErrors"].as_array().unwrap().len(), 5);
        assert_eq!(state["brains"]["codex"], "Codex");
        assert_eq!(state["brains"]["opencode"], "OpenCode");
        assert_eq!(state["names"]["first"]["first"], "Ada");
        assert_eq!(state["names"]["first"]["more"], 1);
        assert_eq!(state["names"]["none"]["more"], 0);
        assert_eq!(state["notice"]["computer"], "Mac");
        assert_eq!(state["notice"]["tasks"], 5);
        assert_eq!(state["counts"]["total"], 3);
        assert_eq!(state["counts"]["tasks"], 5);
        assert_eq!(state["counts"]["serverTasks"], 5);
        assert_eq!(state["counts"]["idle"], 0);
        assert_eq!(state["phrases"]["routines"]["kind"], "routines");
        assert_eq!(state["phrases"]["tasks"]["count"], 3);
        assert_eq!(state["phrases"]["none"], null);
        assert_eq!(state["visible"]["count"], 2);
        assert_eq!(state["visible"]["first"], "Linux");
        assert_eq!(state["waiting"]["count"], 2);
        assert_eq!(state["waiting"]["agents"], json!(["a1", "a2"]));
        assert_eq!(state["needed"], json!(["claude_code", "codex"]));
        assert_eq!(state["targets"]["count"], 3);
        assert_eq!(state["targets"]["enabled"], 1);
        assert_eq!(state["targets"]["keys"], json!(["m:m2", "m:m4", "m:m5"]));
        assert_eq!(state["targets"]["first"]["enabled"], true);
        assert_eq!(state["targets"]["offline"]["reason"], "offline");
        assert_eq!(state["targets"]["missing"]["missing"], "codex");
        assert_eq!(state["keys"]["default"], "m:m2");
        assert_eq!(state["keys"]["picked"], "m:m2");
        assert_eq!(state["keys"]["kept"], "m:m2");
        assert_eq!(state["move"]["mixed"]["tone"], "partial");
        assert_eq!(state["move"]["mixed"]["skipped"], 1);
        assert_eq!(state["move"]["clean"]["tone"], "done");
        assert_eq!(state["cards"]["waiting"]["kind"], "waiting");
        assert_eq!(state["cards"]["waiting"]["waiting"], true);
        assert_eq!(state["cards"]["moved"]["kind"], "moved");
        assert_eq!(state["cards"]["maintenance"]["kind"], "waiting");
        assert_eq!(state["cards"]["maintenance"]["maintenance"], true);
        assert_eq!(state["cards"]["back"]["kind"], "back");
        assert_eq!(state["cards"]["unknown"]["kind"], "unknown");
        assert_eq!(state["waits"]["offline"], true);
        assert_eq!(state["waits"]["busy"], false);
        assert_eq!(state["notices"]["hidden"], json!(["n1", "n2", "n3"]));
        assert_eq!(state["notices"]["offline"], true);
        assert_eq!(state["notices"]["busy"], false);
        assert_eq!(state["meta"]["brain"], "codex");
        assert_eq!(state["meta"]["machineId"], "m1");
        assert_eq!(state["line"], "codex · 4");
        assert_eq!(state["summary"][0]["key"], "brains");
    }
}
