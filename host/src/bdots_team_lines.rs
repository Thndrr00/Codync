#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/agents/logic.ts` (Apache 2.0): who is working now, Agentes' lines
//! ("waiting on you", "working now", "free"), how long ago in the largest whole unit, what a month spends (money when
//! the API gives it, else a percentage of the budget) and what an agent may use.
//!
//! Waiting on you wins over working, and an agent waiting for its offline computer is never working. Free lines put the
//! dozing ones first, then the latest conversation, then by name. Only `botInsights` uses this.
//!
//! `bdots_markdown` gives a last message's one plain line; this reads the work and the lines.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

/// The units a "how long ago" is said in.
pub const AGO_UNITS: &[&str] = &["now", "minutes", "hours", "days"];

/// The kinds of work in progress.
pub const WORK_KINDS: &[&str] = &["run", "mission", "work"];

/// The three sections of Agentes.
pub const TEAM_SECTIONS: &[&str] = &["waiting", "working", "free"];

/// Something an agent is on now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkItem {
    pub key: String,
    pub agent_id: String,
    /// `run`, `mission` or `work`.
    pub kind: String,
    pub what: Option<String>,
    pub channel_id: String,
    pub thread_id: Option<String>,
    pub since: i64,
}

/// A request that waits on you.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApprovalRef {
    pub id: String,
    pub agent_id: String,
    pub title: String,
    pub created_at: i64,
}

/// An agent DM's last message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DmRef {
    pub agent_id: String,
    pub created_at: Option<i64>,
    pub body: String,
}

/// One agent on Agentes: what it is on, what waits on you, or its last conversation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamLine {
    pub agent_id: String,
    pub agent_name: String,
    pub work: Option<WorkItem>,
    pub approval: Option<ApprovalRef>,
    pub waiting_count: usize,
    pub at: Option<i64>,
    pub preview: Option<String>,
    /// Its computer is offline and it waits for it ("waiting for the MacBook"): the computer's name.
    pub computer: Option<String>,
}

/// Agentes' three sections.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamSections {
    pub waiting: Vec<TeamLine>,
    pub working: Vec<TeamLine>,
    pub free: Vec<TeamLine>,
}

/// How long ago, in the largest whole unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ago {
    Now,
    Minutes(i64),
    Hours(i64),
    Days(i64),
}

impl Ago {
    pub fn unit(self) -> &'static str {
        match self {
            Ago::Now => "now",
            Ago::Minutes(_) => "minutes",
            Ago::Hours(_) => "hours",
            Ago::Days(_) => "days",
        }
    }
}

/// What a month spends: money when the API gives it to this person, else a share of the budget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spend {
    Money { spent_usd: f64, budget_usd: f64, fraction: f64 },
    Percent { percent: f64, fraction: f64 },
}

/// An app or built-in area an agent may use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CanUseItem {
    pub key: String,
    pub label: String,
    pub app: bool,
}

/// A connector's access.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConnectorAccess {
    pub connection_id: String,
    pub label: String,
    pub state: String,
    /// Its scopes' states.
    pub scopes: Vec<String>,
}

/// A built-in area's access.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuiltinAccess {
    pub scope: String,
    pub label: String,
    pub state: String,
    /// Its tools' states.
    pub tools: Vec<String>,
}

/// Agents with something in progress.
pub fn busy_agents(work: &[WorkItem]) -> BTreeSet<String> {
    work.iter().map(|work| work.agent_id.clone()).collect()
}

/// Conversations where an agent is on something now.
pub fn busy_channels(work: &[WorkItem]) -> BTreeSet<String> {
    work.iter().map(|work| work.channel_id.clone()).collect()
}

/// The first work of each agent, in the order the list has them.
fn work_by_agent(work: &[WorkItem]) -> Vec<&WorkItem> {
    let mut seen = BTreeSet::new();
    work.iter().filter(|work| seen.insert(work.agent_id.clone())).collect()
}

/// Agentes: waiting on you, working now (the first work of each agent), and free (latest conversation, then name).
pub fn team_lines(
    agents: &[(String, String)],
    work: &[WorkItem],
    dms: &[DmRef],
    waiting_on_you: &[ApprovalRef],
    offline: &BTreeMap<String, String>,
    at_work: &[(String, i64)],
) -> TeamSections {
    let by_id: BTreeMap<&str, &str> = agents.iter().map(|(id, name)| (id.as_str(), name.as_str())).collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for approval in waiting_on_you {
        *counts.entry(approval.agent_id.as_str()).or_default() += 1;
    }
    let first_work: Vec<&WorkItem> = work_by_agent(work);
    let first_of =
        |agent_id: &str| first_work.iter().find(|work| work.agent_id == agent_id).map(|work| (*work).clone());
    let mut waiting: Vec<TeamLine> = Vec::new();
    for approval in waiting_on_you {
        let Some(name) = by_id.get(approval.agent_id.as_str()) else {
            continue;
        };
        if waiting.iter().any(|line| line.agent_id == approval.agent_id) {
            continue;
        }
        waiting.push(TeamLine {
            agent_id: approval.agent_id.clone(),
            agent_name: (*name).to_owned(),
            work: first_of(&approval.agent_id),
            approval: Some(approval.clone()),
            waiting_count: counts.get(approval.agent_id.as_str()).copied().unwrap_or(1),
            at: Some(approval.created_at),
            preview: None,
            computer: None,
        });
    }
    let asking: BTreeSet<String> = waiting.iter().map(|line| line.agent_id.clone()).collect();
    let mut working: Vec<TeamLine> = Vec::new();
    for item in &first_work {
        let Some(name) = by_id.get(item.agent_id.as_str()) else {
            continue;
        };
        if asking.contains(&item.agent_id) || offline.contains_key(&item.agent_id) {
            continue;
        }
        working.push(TeamLine {
            agent_id: item.agent_id.clone(),
            agent_name: (*name).to_owned(),
            work: Some((*item).clone()),
            approval: None,
            waiting_count: 0,
            at: Some(item.since),
            preview: None,
            computer: None,
        });
    }
    for (agent_id, since) in at_work {
        let Some(name) = by_id.get(agent_id.as_str()) else {
            continue;
        };
        if asking.contains(agent_id)
            || offline.contains_key(agent_id)
            || first_work.iter().any(|work| work.agent_id.as_str() == agent_id.as_str())
        {
            continue;
        }
        working.push(TeamLine {
            agent_id: agent_id.clone(),
            agent_name: (*name).to_owned(),
            work: None,
            approval: None,
            waiting_count: 0,
            at: Some(*since),
            preview: None,
            computer: None,
        });
    }
    let mut busy: BTreeSet<String> = asking;
    busy.extend(working.iter().map(|line| line.agent_id.clone()));
    let mut last_of: BTreeMap<&str, &DmRef> = BTreeMap::new();
    for dm in dms {
        let Some(created) = dm.created_at else {
            continue;
        };
        match last_of.get(dm.agent_id.as_str()) {
            Some(previous) if previous.created_at.unwrap_or(i64::MIN) >= created => {}
            _ => {
                last_of.insert(dm.agent_id.as_str(), dm);
            }
        }
    }
    let mut free: Vec<TeamLine> = agents
        .iter()
        .filter(|(id, _)| !busy.contains(id))
        .map(|(id, name)| {
            let last = last_of.get(id.as_str());
            let preview = last.map(|last| crate::bdots_markdown::plain_line(&last.body, usize::MAX).trim().to_owned());
            TeamLine {
                agent_id: id.clone(),
                agent_name: name.clone(),
                work: None,
                approval: None,
                waiting_count: 0,
                at: last.and_then(|last| last.created_at),
                preview: preview.filter(|preview| !preview.is_empty()),
                computer: offline.get(id).cloned(),
            }
        })
        .collect();
    free.sort_by(|left, right| {
        match (left.computer.is_some(), right.computer.is_some()) {
            (true, false) => return std::cmp::Ordering::Less,
            (false, true) => return std::cmp::Ordering::Greater,
            _ => {}
        }
        match (left.at, right.at) {
            (Some(left_at), Some(right_at)) => right_at.cmp(&left_at),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => left.agent_name.to_lowercase().cmp(&right.agent_name.to_lowercase()),
        }
    });
    TeamSections { waiting, working, free }
}

/// How long ago, in the largest whole unit (under a minute: now).
pub fn ago_of(at: i64, now: i64) -> Ago {
    let minutes = (now - at).div_euclid(60_000);
    if minutes < 1 {
        return Ago::Now;
    }
    if minutes < 60 {
        return Ago::Minutes(minutes);
    }
    let hours = minutes / 60;
    if hours < 24 { Ago::Hours(hours) } else { Ago::Days(hours / 24) }
}

/// "4 min", "2 h", "3 d", "now": the figure at a list row's right.
pub fn ago_short(ago: Ago) -> String {
    match ago {
        Ago::Now => "now".to_owned(),
        Ago::Minutes(count) => format!("{count} min"),
        Ago::Hours(count) => format!("{count} h"),
        Ago::Days(count) => format!("{count} d"),
    }
}

/// This month's spend: money only when the API gives it, else the share of the budget used.
pub fn spend_of(
    budget_used_percent: f64,
    monthly_budget_usd: Option<f64>,
    default_budget_usd: Option<f64>,
    usage_cost_usd: Option<f64>,
) -> Spend {
    let budget = monthly_budget_usd.or(default_budget_usd);
    let fraction = (budget_used_percent / 100.0).clamp(0.0, 1.0);
    if let (Some(spent), Some(budget)) = (usage_cost_usd, budget) {
        if budget > 0.0 {
            return Spend::Money { spent_usd: spent, budget_usd: budget, fraction: (spent / budget).clamp(0.0, 1.0) };
        }
    }
    Spend::Percent { percent: budget_used_percent.max(0.0), fraction }
}

/// "May use": the apps it may use (granted or inherited), then the built-in groups.
pub fn can_use(all: bool, connectors: &[ConnectorAccess], builtins: &[BuiltinAccess]) -> Vec<CanUseItem> {
    let granted = |state: &str| state == "granted" || state == "inherited";
    let mut out: Vec<CanUseItem> = connectors
        .iter()
        .filter(|connector| all || granted(&connector.state) || connector.scopes.iter().any(|scope| granted(scope)))
        .map(|connector| CanUseItem {
            key: format!("c:{}", connector.connection_id),
            label: connector.label.clone(),
            app: true,
        })
        .collect();
    out.extend(
        builtins
            .iter()
            .filter(|builtin| all || granted(&builtin.state) || builtin.tools.iter().any(|tool| granted(tool)))
            .map(|builtin| CanUseItem {
                key: format!("b:{}", builtin.scope),
                label: builtin.label.clone(),
                app: false,
            }),
    );
    out
}

/// Which of Agentes' sections a line belongs to.
pub fn line_state(line: &TeamLine) -> &'static str {
    if line.approval.is_some() || line.waiting_count > 0 {
        "waiting"
    } else if line.work.is_some() {
        "working"
    } else {
        "free"
    }
}

/// A line for the card.
fn line_json(line: &TeamLine) -> Value {
    json!({
        "agentId": line.agent_id,
        "agentName": line.agent_name,
        "work": line.work.as_ref().map(|work| json!({
            "key": work.key, "kind": work.kind, "what": work.what, "since": work.since,
        })),
        "approval": line.approval.as_ref().map(|approval| json!({
            "id": approval.id, "title": approval.title, "createdAt": approval.created_at,
        })),
        "waitingCount": line.waiting_count,
        "at": line.at,
        "preview": line.preview,
        "computer": line.computer,
        "state": line_state(line),
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_000_000_000;
    let agents = vec![
        ("a1".to_owned(), "Ada".to_owned()),
        ("a2".to_owned(), "Bo".to_owned()),
        ("a3".to_owned(), "Cy".to_owned()),
        ("a4".to_owned(), "Di".to_owned()),
    ];
    let work = vec![
        WorkItem {
            key: "m:m1".to_owned(),
            agent_id: "a2".to_owned(),
            kind: "mission".to_owned(),
            what: Some("Lanzamiento".to_owned()),
            channel_id: "c1".to_owned(),
            thread_id: Some("t1".to_owned()),
            since: now - 120_000,
        },
        WorkItem {
            key: "r:r1".to_owned(),
            agent_id: "a3".to_owned(),
            kind: "run".to_owned(),
            what: None,
            channel_id: "c2".to_owned(),
            thread_id: None,
            since: now - 3_600_000,
        },
    ];
    let waiting = vec![
        ApprovalRef {
            id: "r1".to_owned(),
            agent_id: "a1".to_owned(),
            title: "Enviar".to_owned(),
            created_at: now - 60_000,
        },
        ApprovalRef {
            id: "r2".to_owned(),
            agent_id: "a1".to_owned(),
            title: "Publicar".to_owned(),
            created_at: now - 30_000,
        },
    ];
    let dms = vec![
        DmRef { agent_id: "a4".to_owned(), created_at: Some(now - 7_200_000), body: "Hola".to_owned() },
        DmRef { agent_id: "a4".to_owned(), created_at: Some(now - 3_600_000), body: "**Última** línea".to_owned() },
    ];
    let offline = BTreeMap::from([("a4".to_owned(), "MacBook".to_owned())]);
    let at_work = vec![("a4".to_owned(), now - 500_000)];
    let sections = team_lines(&agents, &work, &dms, &waiting, &offline, &at_work);
    let no_offline = BTreeMap::new();
    let free_lines = team_lines(&agents[..3], &work, &dms, &waiting, &no_offline, &[]).free;
    let connectors = vec![
        ConnectorAccess {
            connection_id: "c1".to_owned(),
            label: "GitHub".to_owned(),
            state: "granted".to_owned(),
            scopes: Vec::new(),
        },
        ConnectorAccess {
            connection_id: "c2".to_owned(),
            label: "Drive".to_owned(),
            state: "off".to_owned(),
            scopes: vec!["granted".to_owned()],
        },
        ConnectorAccess {
            connection_id: "c3".to_owned(),
            label: "Mail".to_owned(),
            state: "off".to_owned(),
            scopes: Vec::new(),
        },
    ];
    let builtins = vec![BuiltinAccess {
        scope: "wiki".to_owned(),
        label: "Wiki".to_owned(),
        state: "inherited".to_owned(),
        tools: Vec::new(),
    }];
    let can = can_use(false, &connectors, &builtins);
    json!({
        "headline": format!("{} waiting · {} working · {} free", sections.waiting.len(), sections.working.len(), sections.free.len()),
        "tone": "accent",
        "icon": "person.2",
        "sections": TEAM_SECTIONS,
        "kinds": WORK_KINDS,
        "waiting": sections.waiting.iter().map(line_json).collect::<Vec<_>>(),
        "working": sections.working.iter().map(line_json).collect::<Vec<_>>(),
        "free": sections.free.iter().map(line_json).collect::<Vec<_>>(),
        "freeNoOffline": free_lines.iter().map(|line| line.agent_id.clone()).collect::<Vec<_>>(),
        "busy": {
            "agents": busy_agents(&work).into_iter().collect::<Vec<_>>(),
            "channels": busy_channels(&work).into_iter().collect::<Vec<_>>(),
        },
        "ago": {
            "now": ago_short(ago_of(now - 30_000, now)),
            "minutes": ago_short(ago_of(now - 5 * 60_000, now)),
            "hours": ago_short(ago_of(now - 5 * 3_600_000, now)),
            "days": ago_short(ago_of(now - 5 * 86_400_000, now)),
            "units": AGO_UNITS,
        },
        "spend": {
            "money": spend_json(spend_of(42.0, Some(20.0), Some(10.0), Some(8.4))),
            "percent": spend_json(spend_of(42.0, None, None, Some(8.4))),
            "noBudget": spend_json(spend_of(42.0, Some(0.0), None, Some(8.4))),
        },
        "canUse": can.iter().map(|item| json!({ "key": item.key, "label": item.label, "app": item.app })).collect::<Vec<_>>(),
        "canUseAll": can_use(true, &connectors, &builtins).len(),
        "line": format!("{} · {}", sections.waiting.len(), sections.free.len()),
        "summary": [
            { "key": "waiting", "value": sections.waiting.len().to_string() },
            { "key": "working", "value": sections.working.len().to_string() },
            { "key": "free", "value": sections.free.len().to_string() },
        ],
    })
}

/// A spend for the card.
fn spend_json(spend: Spend) -> Value {
    match spend {
        Spend::Money { spent_usd, budget_usd, fraction } => {
            json!({ "kind": "money", "spentUsd": spent_usd, "budgetUsd": budget_usd, "fraction": fraction })
        }
        Spend::Percent { percent, fraction } => json!({ "kind": "percent", "percent": percent, "fraction": fraction }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agent(id: &str) -> (String, String) {
        (id.to_owned(), id.to_uppercase())
    }

    fn work(agent: &str, key: &str, since: i64) -> WorkItem {
        WorkItem {
            key: key.to_owned(),
            agent_id: agent.to_owned(),
            kind: "run".to_owned(),
            what: None,
            channel_id: "c1".to_owned(),
            thread_id: None,
            since,
        }
    }

    fn approval(id: &str, agent: &str, at: i64) -> ApprovalRef {
        ApprovalRef { id: id.to_owned(), agent_id: agent.to_owned(), title: format!("Pedido {id}"), created_at: at }
    }

    #[test]
    fn the_team_lines() {
        let agents = vec![agent("a1"), agent("a2"), agent("a3"), agent("a4")];
        let work = vec![work("a2", "w2", 200), work("a3", "w3", 100)];
        let waiting = vec![approval("r1", "a1", 50), approval("r2", "a1", 40)];
        let offline = BTreeMap::from([("a4".to_owned(), "MacBook".to_owned())]);
        let sections = team_lines(&agents, &work, &[], &waiting, &offline, &[("a3".to_owned(), 90)]);
        // waiting: the agent once, its first request, its count, its first work
        assert_eq!(sections.waiting.len(), 1);
        assert_eq!(sections.waiting[0].agent_id, "a1");
        assert_eq!(sections.waiting[0].approval.as_ref().unwrap().id, "r1");
        assert_eq!(sections.waiting[0].waiting_count, 2);
        // working: the first work of each agent, then at work where you don't read
        assert_eq!(sections.working.iter().map(|line| line.agent_id.as_str()).collect::<Vec<_>>(), ["a2", "a3"]);
        assert_eq!(sections.working[0].at, Some(200));
        // free: the dozing one first, though its DM is older
        assert_eq!(sections.free.iter().map(|line| line.agent_id.as_str()).collect::<Vec<_>>(), ["a4"]);
        assert_eq!(sections.free[0].computer.as_deref(), Some("MacBook"));
        // with nobody waiting or working: latest conversation first, then name
        let sections = team_lines(&agents[..3], &[], &[], &[], &BTreeMap::new(), &[]);
        assert_eq!(sections.free.iter().map(|line| line.agent_id.as_str()).collect::<Vec<_>>(), ["a1", "a2", "a3"]);
        // an unknown agent is left out
        let sections = team_lines(&[], &work, &[], &waiting, &BTreeMap::new(), &[]);
        assert!(sections.waiting.is_empty() && sections.working.is_empty());
    }

    #[test]
    fn the_free_lines() {
        let agents = vec![agent("a1"), agent("a2"), agent("a3")];
        let dms = vec![
            DmRef { agent_id: "a1".to_owned(), created_at: Some(100), body: "Viejo".to_owned() },
            DmRef { agent_id: "a1".to_owned(), created_at: Some(300), body: "Nuevo\nsegunda".to_owned() },
            DmRef { agent_id: "a2".to_owned(), created_at: None, body: "Sin fecha".to_owned() },
        ];
        let sections = team_lines(&agents, &[], &dms, &[], &BTreeMap::new(), &[]);
        // the newest message of each: its one plain line
        assert_eq!(sections.free[0].agent_id, "a1");
        assert_eq!(sections.free[0].at, Some(300));
        assert_eq!(sections.free[0].preview.as_deref(), Some("Nuevo segunda"));
        // no date: by name, after the dated ones; no preview for one without a date
        assert_eq!(sections.free[2].agent_id, "a2");
        assert_eq!(sections.free[2].preview, None);
        assert_eq!(sections.free[1].agent_id, "a3");
        // busy agents are not free
        let sections = team_lines(&agents, &[work("a1", "w", 1)], &dms, &[], &BTreeMap::new(), &[]);
        assert_eq!(sections.free.iter().map(|line| line.agent_id.as_str()).collect::<Vec<_>>(), ["a3"]);
    }

    #[test]
    fn the_ago_and_the_spend() {
        let now = 1_000_000_000;
        assert_eq!(ago_of(now - 30_000, now), Ago::Now);
        assert_eq!(ago_of(now - 5 * 60_000, now), Ago::Minutes(5));
        assert_eq!(ago_of(now - 5 * 3_600_000, now), Ago::Hours(5));
        assert_eq!(ago_of(now - 5 * 86_400_000, now), Ago::Days(5));
        assert_eq!(ago_of(now + 10_000, now), Ago::Now);
        assert_eq!(ago_short(Ago::Now), "now");
        assert_eq!(ago_short(Ago::Minutes(4)), "4 min");
        assert_eq!(ago_short(Ago::Hours(2)), "2 h");
        assert_eq!(ago_short(Ago::Days(3)), "3 d");
        // money only when the API gives it and there is a budget
        assert_eq!(
            spend_of(42.0, Some(20.0), Some(10.0), Some(10.0)),
            Spend::Money { spent_usd: 10.0, budget_usd: 20.0, fraction: 0.5 }
        );
        assert_eq!(spend_of(42.0, None, Some(10.0), None), Spend::Percent { percent: 42.0, fraction: 0.42 });
        assert_eq!(spend_of(42.0, Some(0.0), None, Some(8.0)), Spend::Percent { percent: 42.0, fraction: 0.42 });
        // the share is held between 0 and 1
        assert_eq!(spend_of(150.0, None, None, None), Spend::Percent { percent: 150.0, fraction: 1.0 });
        assert_eq!(spend_of(-5.0, None, None, None), Spend::Percent { percent: 0.0, fraction: 0.0 });
    }

    #[test]
    fn the_access_and_the_states() {
        let connectors = vec![
            ConnectorAccess {
                connection_id: "c1".to_owned(),
                label: "GitHub".to_owned(),
                state: "granted".to_owned(),
                scopes: Vec::new(),
            },
            ConnectorAccess {
                connection_id: "c2".to_owned(),
                label: "Drive".to_owned(),
                state: "off".to_owned(),
                scopes: vec!["granted".to_owned()],
            },
            ConnectorAccess {
                connection_id: "c3".to_owned(),
                label: "Mail".to_owned(),
                state: "off".to_owned(),
                scopes: Vec::new(),
            },
        ];
        let builtins = vec![
            BuiltinAccess {
                scope: "wiki".to_owned(),
                label: "Wiki".to_owned(),
                state: "inherited".to_owned(),
                tools: Vec::new(),
            },
            BuiltinAccess {
                scope: "files".to_owned(),
                label: "Files".to_owned(),
                state: "off".to_owned(),
                tools: vec!["granted".to_owned()],
            },
        ];
        let can = can_use(false, &connectors, &builtins);
        assert_eq!(can.iter().map(|item| item.key.as_str()).collect::<Vec<_>>(), ["c:c1", "c:c2", "b:wiki", "b:files"]);
        assert!(can[0].app && !can[2].app);
        // all granted: everything
        assert_eq!(can_use(true, &connectors, &builtins).len(), 5);
        // the sections
        let mut line = TeamLine::default();
        assert_eq!(line_state(&line), "free");
        line.work = Some(work("a", "w", 1));
        assert_eq!(line_state(&line), "working");
        line.approval = Some(approval("r", "a", 1));
        assert_eq!(line_state(&line), "waiting");
        assert_eq!(busy_agents(&[work("a", "w", 1)]).len(), 1);
        assert_eq!(busy_channels(&[work("a", "w", 1)]), BTreeSet::from(["c1".to_owned()]));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["waiting"].as_array().unwrap().len(), 1);
        assert_eq!(state["waiting"][0]["waitingCount"], 2);
        assert_eq!(state["waiting"][0]["state"], "waiting");
        assert_eq!(state["working"].as_array().unwrap().len(), 2);
        assert_eq!(state["working"][1]["state"], "working");
        assert_eq!(state["free"].as_array().unwrap().len(), 1);
        assert_eq!(state["free"][0]["computer"], "MacBook");
        assert_eq!(state["busy"]["agents"], json!(["a2", "a3"]));
        assert_eq!(state["ago"]["minutes"], "5 min");
        assert_eq!(state["spend"]["money"]["kind"], "money");
        assert_eq!(state["canUse"][0]["key"], "c:c1");
        assert_eq!(state["summary"][0]["key"], "waiting");
    }
}
