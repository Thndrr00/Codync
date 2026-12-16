#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/chats/waiting.ts` and `chats/now.ts` (Apache 2.0): "waiting on you"
//! as one ordered list (requests, the one closest to expiring first, then missions, then questions), the strip's shape,
//! and what finished — a run that answered after it started, a mission or a routine from the inbox — kept as fresh news
//! for three hours.
//!
//! The faces leave this person out (the list puts them first in each group). Times are epoch milliseconds, already read
//! from the server's timestamps. Only `botInsights` uses this.
//!
//! `bdots_app_links` builds a conversation's link.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

/// The kinds of what waits on you.
pub const WAITING_KINDS: &[&str] = &["approval", "question", "mission"];

/// Each kind's icon.
pub const WAITING_ICONS: &[(&str, &str)] = &[("approval", "shield"), ("question", "help"), ("mission", "target")];

/// How long something finished stays news on the greeting.
pub const FINISHED_FRESH_MS: i64 = 3 * 3_600_000;

/// How many faces the card's "and N more" row shows.
const MORE_FACES: usize = 3;

/// How many finished items are kept.
const KEEP_FINISHED_MAX: usize = 20;

/// A kind of what waits on you.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitingKind {
    Approval,
    Question,
    Mission,
}

impl WaitingKind {
    pub fn as_str(self) -> &'static str {
        match self {
            WaitingKind::Approval => "approval",
            WaitingKind::Question => "question",
            WaitingKind::Mission => "mission",
        }
    }
}

/// An item that waits on you.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingItem {
    pub key: String,
    pub kind: WaitingKind,
    pub agent_id: Option<String>,
    pub title: String,
    pub created_at: Option<i64>,
    /// Only requests expire.
    pub expires_at: Option<i64>,
    /// How much it adds to the count (a mission counts each item waiting in it).
    pub weight: i64,
    /// Where "Review" opens.
    pub href: Option<String>,
    pub thread_id: Option<String>,
    pub mission_id: Option<String>,
}

/// The strip's shape.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaitingStack {
    pub first: Option<WaitingItem>,
    pub count: i64,
    pub rest: i64,
    pub stacked: bool,
    pub faces: Vec<String>,
}

/// Something an agent finished.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinishedItem {
    pub key: String,
    pub agent_id: String,
    /// `run`, `mission`, `routine` or `work`.
    pub kind: String,
    pub what: Option<String>,
    pub at: i64,
    pub href: Option<String>,
}

/// What the greeting's second line says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GreetingLine {
    Finished { finished: FinishedItem, working: usize },
    Working { working: usize },
    Idle,
}

/// A request that waits on you.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ApprovalRef {
    pub id: String,
    pub agent_id: Option<String>,
    pub title: String,
    pub created_at: Option<i64>,
    pub expires_at: Option<i64>,
    pub thread_id: Option<String>,
    pub mission_id: Option<String>,
}

/// A mission with items waiting in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MissionRef {
    pub id: String,
    pub agent_id: Option<String>,
    pub title: String,
    pub channel_id: String,
    pub thread_id: Option<String>,
    pub reviews: i64,
    pub decisions: i64,
}

/// A question an agent asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionRef {
    pub id: String,
    pub agent_id: Option<String>,
    pub title: String,
    pub channel_id: String,
    pub thread_id: Option<String>,
    pub created_at: Option<i64>,
}

/// A run that was in progress.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkRef {
    pub key: String,
    pub agent_id: String,
    pub kind: String,
    pub what: Option<String>,
    pub channel_id: String,
    pub thread_id: Option<String>,
    pub since: i64,
}

/// A conversation row as finishing a run reads it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowRef {
    pub kind: String,
    pub channel_id: String,
    pub thread_id: Option<String>,
    pub at: i64,
    /// The agent that spoke last, if it was one.
    pub author_agent: Option<String>,
    pub brain_unavailable: bool,
    pub unread: i64,
}

/// An inbox item.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InboxRef {
    pub id: String,
    pub kind: String,
    pub agent_id: Option<String>,
    pub label: Option<String>,
    pub read: bool,
    pub updated_at: i64,
}

/// The items that wait on you, one order: requests, missions, questions.
pub fn waiting_items(
    approvals: &[ApprovalRef],
    missions: &[MissionRef],
    questions: &[QuestionRef],
) -> Vec<WaitingItem> {
    let mut items = Vec::new();
    for approval in approvals {
        items.push(WaitingItem {
            key: format!("a:{}", approval.id),
            kind: WaitingKind::Approval,
            agent_id: approval.agent_id.clone(),
            title: approval.title.clone(),
            created_at: approval.created_at,
            expires_at: approval.expires_at,
            weight: 1,
            href: Some(format!("/approval/{}", approval.id)),
            thread_id: approval.thread_id.clone().filter(|thread| !thread.is_empty()),
            mission_id: approval.mission_id.clone(),
        });
    }
    for mission in missions {
        items.push(WaitingItem {
            key: format!("m:{}", mission.id),
            kind: WaitingKind::Mission,
            agent_id: mission.agent_id.clone(),
            title: mission.title.clone(),
            created_at: None,
            expires_at: None,
            weight: (mission.reviews + mission.decisions).max(1),
            href: Some(crate::bdots_app_links::chat_href(&mission.channel_id, mission.thread_id.as_deref(), None)),
            thread_id: mission.thread_id.clone(),
            mission_id: Some(mission.id.clone()),
        });
    }
    for question in questions {
        items.push(WaitingItem {
            key: format!("q:{}", question.id),
            kind: WaitingKind::Question,
            agent_id: question.agent_id.clone(),
            title: question.title.clone(),
            created_at: question.created_at,
            expires_at: None,
            weight: 1,
            href: Some(crate::bdots_app_links::chat_href(&question.channel_id, question.thread_id.as_deref(), None)),
            thread_id: question.thread_id.clone(),
            mission_id: None,
        });
    }
    items
}

/// How many wait: requests, mission items and questions.
pub fn waiting_count(items: &[WaitingItem]) -> i64 {
    items.iter().map(|item| item.weight).sum()
}

/// What waits in a mission or in one of its threads.
pub fn waiting_in_threads(items: &[WaitingItem], thread_ids: &BTreeSet<String>) -> Vec<WaitingItem> {
    items
        .iter()
        .filter(|item| {
            item.kind == WaitingKind::Mission
                || item.mission_id.is_some()
                || item.thread_id.as_ref().is_some_and(|thread| thread_ids.contains(thread))
        })
        .cloned()
        .collect()
}

/// The strip's shape: the first item, the count, how many more wait, and the next ones' agents.
pub fn waiting_stack(items: &[WaitingItem]) -> WaitingStack {
    let first = items.first().cloned();
    let count = waiting_count(items);
    let rest = first.as_ref().map_or(0, |first| (count - first.weight).max(0));
    let mut faces: Vec<String> = Vec::new();
    for item in items.iter().skip(1) {
        if let Some(agent) = &item.agent_id {
            if !faces.contains(agent) {
                faces.push(agent.clone());
            }
        }
        if faces.len() == MORE_FACES {
            break;
        }
    }
    WaitingStack { stacked: rest > 0, first, count, rest, faces }
}

/// An item's verb key ("needs your ok").
pub fn waiting_verb_key(kind: WaitingKind) -> String {
    format!("mobile.chats.wait.verb.{}", kind.as_str())
}

/// An item's chip key ("Approve", "Question", "Mission").
pub fn waiting_chip_key(kind: WaitingKind) -> String {
    format!("mobile.chats.wait.chip.{}", kind.as_str())
}

/// An item's icon.
pub fn waiting_icon(kind: WaitingKind) -> &'static str {
    WAITING_ICONS.iter().find(|(name, _)| *name == kind.as_str()).map_or("", |(_, icon)| *icon)
}

/// Items that were in progress and no longer are.
pub fn ended_work(previous: &[WorkRef], next: &[WorkRef]) -> Vec<WorkRef> {
    let still: BTreeSet<&str> = next.iter().map(|work| work.key.as_str()).collect();
    previous.iter().filter(|work| !still.contains(work.key.as_str())).cloned().collect()
}

/// The ended items that really finished: the agent spoke last in that conversation, after the work started.
pub fn confirm_finished(ended: &[WorkRef], rows: &[RowRef]) -> Vec<FinishedItem> {
    let mut out = Vec::new();
    for work in ended {
        let row = rows.iter().find(|row| {
            if let Some(thread) = work.thread_id.as_deref().filter(|thread| *thread != work.channel_id) {
                (row.kind == "thread" || row.kind == "mission") && row.thread_id.as_deref() == Some(thread)
            } else {
                (row.kind == "dm" || row.kind == "channel") && row.channel_id == work.channel_id
            }
        });
        let Some(row) = row else {
            continue;
        };
        if row.author_agent.as_deref() != Some(work.agent_id.as_str()) {
            continue;
        }
        // It said its computer is away: it waits for it, it didn't finish.
        if row.brain_unavailable {
            continue;
        }
        if !(row.at >= work.since) {
            continue;
        }
        if (row.kind == "dm" || row.kind == "channel") && row.unread == 0 {
            continue;
        }
        out.push(FinishedItem {
            key: work.key.clone(),
            agent_id: work.agent_id.clone(),
            kind: work.kind.clone(),
            what: work.what.clone(),
            at: row.at,
            href: Some(crate::bdots_app_links::chat_href(&work.channel_id, work.thread_id.as_deref(), None)),
        });
    }
    out
}

/// Missions and routines that finished, from the inbox: unread ones, by an agent.
pub fn finished_from_inbox(items: &[InboxRef]) -> Vec<FinishedItem> {
    let mut out = Vec::new();
    for item in items {
        if item.kind != "mission_finished" && item.kind != "routine_finished" {
            continue;
        }
        if item.read {
            continue;
        }
        let Some(agent) = item.agent_id.as_deref().filter(|agent| !agent.is_empty()) else {
            continue;
        };
        out.push(FinishedItem {
            key: format!("n:{}", item.id),
            agent_id: agent.to_owned(),
            kind: if item.kind == "mission_finished" { "mission" } else { "routine" }.to_owned(),
            what: item.label.as_deref().map(str::trim).filter(|label| !label.is_empty()).map(str::to_owned),
            at: item.updated_at,
            href: None,
        });
    }
    out
}

/// The newest finished item still fresh and not dismissed, or none.
pub fn latest_finished(
    items: &[FinishedItem],
    dismissed: &BTreeSet<String>,
    now: i64,
    fresh_ms: i64,
) -> Option<FinishedItem> {
    let mut best: Option<&FinishedItem> = None;
    for item in items {
        if dismissed.contains(&item.key) {
            continue;
        }
        if !(now - item.at <= fresh_ms) {
            continue;
        }
        if best.map_or(true, |best| item.at > best.at) {
            best = Some(item);
        }
    }
    best.cloned()
}

/// Adds newly finished items to what is kept (by key, newest first, at most `max`).
pub fn keep_finished(kept: &[FinishedItem], add: &[FinishedItem], max: usize) -> Vec<FinishedItem> {
    let mut by_key: BTreeMap<String, FinishedItem> = kept.iter().map(|item| (item.key.clone(), item.clone())).collect();
    for item in add {
        by_key.insert(item.key.clone(), item.clone());
    }
    let mut out: Vec<FinishedItem> = by_key.into_values().collect();
    out.sort_by(|left, right| right.at.cmp(&left.at));
    out.truncate(max);
    out
}

/// What the greeting's second line says.
pub fn greeting_line(finished: Option<FinishedItem>, working: usize) -> GreetingLine {
    if let Some(finished) = finished {
        return GreetingLine::Finished { finished, working };
    }
    if working > 0 { GreetingLine::Working { working } } else { GreetingLine::Idle }
}

/// An item for the card.
fn waiting_json(item: &WaitingItem) -> Value {
    json!({
        "key": item.key,
        "kind": item.kind.as_str(),
        "agentId": item.agent_id,
        "title": item.title,
        "createdAt": item.created_at,
        "expiresAt": item.expires_at,
        "weight": item.weight,
        "href": item.href,
        "threadId": item.thread_id,
        "missionId": item.mission_id,
    })
}

/// A finished item for the card.
fn finished_json(item: &FinishedItem) -> Value {
    json!({
        "key": item.key,
        "agentId": item.agent_id,
        "kind": item.kind,
        "what": item.what,
        "at": item.at,
        "href": item.href,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let approvals = vec![ApprovalRef {
        id: "r1".to_owned(),
        agent_id: Some("a1".to_owned()),
        title: "Enviar el informe".to_owned(),
        created_at: Some(10),
        expires_at: Some(100),
        thread_id: Some("t1".to_owned()),
        mission_id: None,
    }];
    let missions = vec![MissionRef {
        id: "m1".to_owned(),
        agent_id: Some("a2".to_owned()),
        title: "Lanzamiento".to_owned(),
        channel_id: "c1".to_owned(),
        thread_id: Some("t2".to_owned()),
        reviews: 2,
        decisions: 1,
    }];
    let questions = vec![
        QuestionRef {
            id: "q1".to_owned(),
            agent_id: Some("a3".to_owned()),
            title: "¿Qué tono?".to_owned(),
            channel_id: "c1".to_owned(),
            thread_id: None,
            created_at: Some(20),
        },
        QuestionRef {
            id: "q2".to_owned(),
            agent_id: Some("a1".to_owned()),
            title: "¿Cuándo?".to_owned(),
            channel_id: "c2".to_owned(),
            thread_id: Some("t3".to_owned()),
            created_at: Some(30),
        },
    ];
    let items = waiting_items(&approvals, &missions, &questions);
    let stack = waiting_stack(&items);
    let threads = BTreeSet::from(["t3".to_owned(), "t9".to_owned()]);
    let in_threads = waiting_in_threads(&items, &threads);
    let now = 1_000_000;
    let previous = vec![
        WorkRef {
            key: "w1".to_owned(),
            agent_id: "a1".to_owned(),
            kind: "run".to_owned(),
            what: Some("Informe".to_owned()),
            channel_id: "c1".to_owned(),
            thread_id: None,
            since: 900,
        },
        WorkRef {
            key: "w2".to_owned(),
            agent_id: "a2".to_owned(),
            kind: "run".to_owned(),
            what: None,
            channel_id: "c2".to_owned(),
            thread_id: Some("t4".to_owned()),
            since: 800,
        },
        WorkRef {
            key: "w3".to_owned(),
            agent_id: "a3".to_owned(),
            kind: "run".to_owned(),
            what: None,
            channel_id: "c3".to_owned(),
            thread_id: None,
            since: 700,
        },
    ];
    let next = vec![previous[1].clone()];
    let ended = ended_work(&previous, &next);
    let rows = vec![
        RowRef {
            kind: "channel".to_owned(),
            channel_id: "c1".to_owned(),
            thread_id: None,
            at: 950,
            author_agent: Some("a1".to_owned()),
            brain_unavailable: false,
            unread: 0,
        },
        RowRef {
            kind: "channel".to_owned(),
            channel_id: "c3".to_owned(),
            thread_id: None,
            at: 900,
            author_agent: Some("a3".to_owned()),
            brain_unavailable: false,
            unread: 2,
        },
    ];
    let finished = confirm_finished(&ended, &rows);
    let inbox = vec![
        InboxRef {
            id: "n1".to_owned(),
            kind: "mission_finished".to_owned(),
            agent_id: Some("a2".to_owned()),
            label: Some(" Lanzamiento ".to_owned()),
            read: false,
            updated_at: now - 1_000,
        },
        InboxRef {
            id: "n2".to_owned(),
            kind: "routine_finished".to_owned(),
            agent_id: Some("a1".to_owned()),
            label: Some("Resumen".to_owned()),
            read: true,
            updated_at: now - 2_000,
        },
    ];
    let from_inbox = finished_from_inbox(&inbox);
    let mut all = finished.clone();
    all.extend(from_inbox.clone());
    let latest = latest_finished(&all, &BTreeSet::new(), now, FINISHED_FRESH_MS);
    let kept = keep_finished(&[], &all, KEEP_FINISHED_MAX);
    let greeting = greeting_line(latest.clone(), 2);
    let dismissed = latest_finished(&all, &BTreeSet::from(["n:n1".to_owned()]), now, FINISHED_FRESH_MS);
    json!({
        "headline": format!("{} waiting · {} finished", stack.count, all.len()),
        "tone": "warning",
        "icon": "hourglass",
        "kinds": WAITING_KINDS,
        "icons": WAITING_ICONS.iter().map(|(kind, icon)| json!({ "kind": kind, "icon": icon })).collect::<Vec<_>>(),
        "items": items.iter().map(waiting_json).collect::<Vec<_>>(),
        "count": stack.count,
        "stack": {
            "first": stack.first.as_ref().map(waiting_json),
            "rest": stack.rest,
            "stacked": stack.stacked,
            "faces": stack.faces,
        },
        "words": {
            "approvalVerb": waiting_verb_key(WaitingKind::Approval),
            "questionChip": waiting_chip_key(WaitingKind::Question),
            "missionIcon": waiting_icon(WaitingKind::Mission),
        },
        "threads": in_threads.iter().map(|item| item.key.clone()).collect::<Vec<_>>(),
        "ended": ended.iter().map(|work| work.key.clone()).collect::<Vec<_>>(),
        "finished": finished.iter().map(finished_json).collect::<Vec<_>>(),
        "inbox": from_inbox.iter().map(finished_json).collect::<Vec<_>>(),
        "latest": latest.as_ref().map(finished_json),
        "dismissed": dismissed.map(|item| item.key),
        "kept": kept.len(),
        "greeting": match greeting {
            GreetingLine::Finished { finished, working } => json!({ "kind": "finished", "finished": finished_json(&finished), "working": working }),
            GreetingLine::Working { working } => json!({ "kind": "working", "finished": null, "working": working }),
            GreetingLine::Idle => json!({ "kind": "idle", "finished": null, "working": null }),
        },
        "fresh": FINISHED_FRESH_MS,
        "line": format!("{} · {}", stack.count, stack.faces.len()),
        "summary": [
            { "key": "waiting", "value": stack.count.to_string() },
            { "key": "finished", "value": all.len().to_string() },
            { "key": "faces", "value": stack.faces.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approval(id: &str, agent: &str, expires: i64) -> ApprovalRef {
        ApprovalRef {
            id: id.to_owned(),
            agent_id: Some(agent.to_owned()),
            title: format!("Pedido {id}"),
            created_at: Some(10),
            expires_at: Some(expires),
            thread_id: Some("t1".to_owned()),
            mission_id: None,
        }
    }

    fn mission(id: &str, agent: &str, reviews: i64, decisions: i64) -> MissionRef {
        MissionRef {
            id: id.to_owned(),
            agent_id: Some(agent.to_owned()),
            title: format!("Misión {id}"),
            channel_id: "c1".to_owned(),
            thread_id: Some("t2".to_owned()),
            reviews,
            decisions,
        }
    }

    fn question(id: &str, agent: &str, channel: &str, thread: Option<&str>) -> QuestionRef {
        QuestionRef {
            id: id.to_owned(),
            agent_id: Some(agent.to_owned()),
            title: format!("Pregunta {id}"),
            channel_id: channel.to_owned(),
            thread_id: thread.map(str::to_owned),
            created_at: Some(20),
        }
    }

    fn work(key: &str, agent: &str, channel: &str, thread: Option<&str>) -> WorkRef {
        WorkRef {
            key: key.to_owned(),
            agent_id: agent.to_owned(),
            kind: "run".to_owned(),
            what: Some("Informe".to_owned()),
            channel_id: channel.to_owned(),
            thread_id: thread.map(str::to_owned),
            since: 100,
        }
    }

    fn row(kind: &str, channel: &str, thread: Option<&str>, at: i64, agent: Option<&str>, unread: i64) -> RowRef {
        RowRef {
            kind: kind.to_owned(),
            channel_id: channel.to_owned(),
            thread_id: thread.map(str::to_owned),
            at,
            author_agent: agent.map(str::to_owned),
            brain_unavailable: false,
            unread,
        }
    }

    #[test]
    fn the_waiting_list() {
        let approvals = vec![approval("r1", "a1", 100), approval("r2", "a2", 50)];
        let missions = vec![mission("m1", "a2", 2, 1), mission("m2", "a1", 0, 0)];
        let questions = vec![question("q1", "a3", "c1", None)];
        let items = waiting_items(&approvals, &missions, &questions);
        assert_eq!(items.len(), 5);
        // requests, missions, then questions; the mission counts what waits in it
        assert_eq!(items[0].key, "a:r1");
        assert_eq!(items[0].kind, WaitingKind::Approval);
        assert_eq!(items[0].href.as_deref(), Some("/approval/r1"));
        assert_eq!(items[2].key, "m:m1");
        assert_eq!(items[2].weight, 3);
        assert_eq!(items[3].weight, 1);
        assert_eq!(items[4].kind, WaitingKind::Question);
        assert_eq!(items[4].href.as_deref(), Some("/chat/c1"));
        // a mission's link carries its thread
        assert_eq!(items[2].href.as_deref(), Some("/chat/c1?thread=t2"));
        assert_eq!(waiting_count(&items), 1 + 1 + 3 + 1 + 1);
        // what waits in a mission or a thread
        let threads = BTreeSet::from(["t9".to_owned()]);
        assert_eq!(waiting_in_threads(&items, &threads).len(), 2);
        let threads = BTreeSet::from(["t2".to_owned()]);
        assert_eq!(waiting_in_threads(&items, &threads).len(), 2);
        // the strip: its first item, the rest and the next agents
        let stack = waiting_stack(&items);
        assert_eq!(stack.count, 7);
        assert_eq!(stack.rest, 6);
        assert!(stack.stacked);
        assert_eq!(stack.faces, ["a2", "a1", "a3"]);
        assert!(waiting_stack(&[]).first.is_none());
        // the words
        assert_eq!(waiting_verb_key(WaitingKind::Approval), "mobile.chats.wait.verb.approval");
        assert_eq!(waiting_chip_key(WaitingKind::Mission), "mobile.chats.wait.chip.mission");
        assert_eq!(waiting_icon(WaitingKind::Question), "help");
    }

    #[test]
    fn the_finished_runs() {
        let previous =
            vec![work("w1", "a1", "c1", None), work("w2", "a2", "c2", Some("t4")), work("w3", "a3", "c3", None)];
        let next = vec![previous[1].clone()];
        let ended = ended_work(&previous, &next);
        assert_eq!(ended.iter().map(|work| work.key.as_str()).collect::<Vec<_>>(), ["w1", "w3"]);
        // the agent spoke last after it started, and the row has something unread
        let rows = vec![
            row("channel", "c1", None, 200, Some("a1"), 0),
            row("channel", "c3", None, 200, Some("a3"), 2),
            row("channel", "c9", None, 200, Some("a1"), 2),
        ];
        let finished = confirm_finished(&ended, &rows);
        assert_eq!(finished.len(), 1);
        assert_eq!(finished[0].key, "w3");
        assert_eq!(finished[0].href.as_deref(), Some("/chat/c3"));
        // a thread's run finds its thread row
        let rows = vec![row("thread", "c2", Some("t4"), 200, Some("a2"), 1)];
        let threaded = work("w4", "a2", "c2", Some("t4"));
        let thread_finished = confirm_finished(&[threaded], &rows);
        assert_eq!(thread_finished.len(), 1);
        assert_eq!(thread_finished[0].href.as_deref(), Some("/chat/c2?thread=t4"));
        // its computer away, a person's last word, or an answer before it started: not finished
        let rows = vec![row("channel", "c1", None, 200, Some("a1"), 1)];
        let mut away = rows.clone();
        away[0].brain_unavailable = true;
        assert!(confirm_finished(&[ended[0].clone()], &away).is_empty());
        let person = vec![row("channel", "c1", None, 200, None, 1)];
        assert!(confirm_finished(&[ended[0].clone()], &person).is_empty());
        let early = vec![row("channel", "c1", None, 50, Some("a1"), 1)];
        assert!(confirm_finished(&[ended[0].clone()], &early).is_empty());
        // a DM already read is no news
        let read = vec![row("dm", "c1", None, 200, Some("a1"), 0)];
        assert!(confirm_finished(&[ended[0].clone()], &read).is_empty());
        // ended nothing
        assert!(ended_work(&[], &previous).is_empty());
    }

    #[test]
    fn the_inbox_and_the_news() {
        let inbox = vec![
            InboxRef {
                id: "n1".to_owned(),
                kind: "mission_finished".to_owned(),
                agent_id: Some("a1".to_owned()),
                label: Some(" Misión ".to_owned()),
                read: false,
                updated_at: 1_000,
            },
            InboxRef {
                id: "n2".to_owned(),
                kind: "routine_finished".to_owned(),
                agent_id: Some("a2".to_owned()),
                label: None,
                read: false,
                updated_at: 900,
            },
            InboxRef {
                id: "n3".to_owned(),
                kind: "routine_finished".to_owned(),
                agent_id: Some("a1".to_owned()),
                label: None,
                read: true,
                updated_at: 800,
            },
            InboxRef {
                id: "n4".to_owned(),
                kind: "mention".to_owned(),
                agent_id: Some("a1".to_owned()),
                label: None,
                read: false,
                updated_at: 700,
            },
        ];
        let finished = finished_from_inbox(&inbox);
        assert_eq!(finished.len(), 2);
        assert_eq!(finished[0].kind, "mission");
        assert_eq!(finished[0].what.as_deref(), Some("Misión"));
        assert_eq!(finished[1].kind, "routine");
        assert_eq!(finished[0].key, "n:n1");
        // the newest fresh one, unless dismissed
        let now = 10_000;
        let latest = latest_finished(&finished, &BTreeSet::new(), now, FINISHED_FRESH_MS).unwrap();
        assert_eq!(latest.key, "n:n1");
        let dismissed = BTreeSet::from(["n:n1".to_owned()]);
        assert_eq!(latest_finished(&finished, &dismissed, now, FINISHED_FRESH_MS).unwrap().key, "n:n2");
        // stale news is none
        assert!(latest_finished(&finished, &BTreeSet::new(), now + FINISHED_FRESH_MS + 1, FINISHED_FRESH_MS).is_none());
        assert!(latest_finished(&[], &BTreeSet::new(), now, FINISHED_FRESH_MS).is_none());
        // kept by key, newest first, at most the cap
        let kept = keep_finished(&finished[..1], &finished[1..], 20);
        assert_eq!(kept.iter().map(|item| item.key.as_str()).collect::<Vec<_>>(), ["n:n1", "n:n2"]);
        let capped = keep_finished(&kept, &[], 1);
        assert_eq!(capped.len(), 1);
        assert_eq!(capped[0].key, "n:n1");
        // the greeting
        assert!(matches!(greeting_line(Some(finished[0].clone()), 2), GreetingLine::Finished { working: 2, .. }));
        assert!(matches!(greeting_line(None, 2), GreetingLine::Working { working: 2 }));
        assert_eq!(greeting_line(None, 0), GreetingLine::Idle);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["items"].as_array().unwrap().len(), 4);
        assert_eq!(state["count"], 6);
        assert_eq!(state["stack"]["first"]["key"], "a:r1");
        assert_eq!(state["stack"]["rest"], 5);
        assert_eq!(state["stack"]["faces"], json!(["a2", "a3", "a1"]));
        assert_eq!(state["words"]["approvalVerb"], "mobile.chats.wait.verb.approval");
        assert_eq!(state["words"]["missionIcon"], "target");
        assert_eq!(state["threads"], json!(["m:m1", "q:q2"]));
        assert_eq!(state["ended"], json!(["w1", "w3"]));
        assert_eq!(state["finished"].as_array().unwrap().len(), 1);
        assert_eq!(state["inbox"].as_array().unwrap().len(), 1);
        assert_eq!(state["latest"]["key"], "n:n1");
        assert_eq!(state["dismissed"], "w3");
        assert_eq!(state["greeting"]["kind"], "finished");
        assert_eq!(state["summary"][0]["key"], "waiting");
    }
}
