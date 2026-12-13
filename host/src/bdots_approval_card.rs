#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/approval-card.ts` (Apache 2.0): one approval card's requests — the card's
//! own and every request of the agent that joined it (same message, same conversation), oldest first; what "Approve all"
//! covers (the waiting ones this person may decide, and how many they can't); per agent, over every card; a request past
//! its deadline reading as expired; the card's shared deadline; a list as its cards; and the line of a card's requests
//! (the agent's actions run in the order it asked, an approved one still to do waiting for its run's pending requests or
//! the ones it was told about). Plus each request's own why and origin on a shared card, "Approve always" once per kind,
//! a run's stable key, the runs drawn together, what "Approve always" approves with, a digest's routine group and its
//! rows, and where a request stands (waiting, queued, running, scheduled, done, failed, not run, refused, expired,
//! canceled) with the status word each reads as.
//!
//! An approval approved and free to run for a spell without being done stops reading as running. Times are epoch
//! milliseconds, already read from the server's timestamps. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The longest reason a person gives with a decision.
pub const APPROVAL_REASON_MAX: i64 = 1000;

/// Approved and free to run for this long without being done: its run ended without it.
pub const RUNNING_FOR_MS: i64 = 15 * 60_000;

/// How long a request waiting for a person may hold another run's approved action.
pub const STALE_HOLD_MS: i64 = 30 * 60_000;

/// How many rows of a routine group show before "See the others".
pub const DIGEST_ROWS: usize = 3;

/// Up to this many different things a digest row's requests hold are said under it.
const DIGEST_DETAILS: usize = 3;

/// What a request came to once it ran.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub ok: bool,
    /// One asked before it was refused or expired after that.
    pub not_run_after: bool,
}

/// A request to approve an agent's action.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Approval {
    pub id: String,
    pub agent_id: String,
    pub message_id: Option<String>,
    pub status: String,
    pub created_at: i64,
    pub expires_at: i64,
    pub decided_at: Option<i64>,
    pub executed_at: Option<i64>,
    pub can_decide: bool,
    pub result: Option<Outcome>,
    pub run_id: Option<String>,
    pub run_at: Option<i64>,
    pub after_ids: Vec<String>,
    pub tool: String,
    pub title: String,
    pub detail: String,
    pub connector_account: Option<String>,
    pub approve_always: Option<String>,
    pub routine: bool,
    pub why: Option<String>,
    pub origin: Option<String>,
}

/// What "Approve all" covers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scope {
    pub ids: Vec<String>,
    pub waiting: i64,
    pub blocked: i64,
}

/// One agent's waiting requests, over every card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentGroup {
    pub agent_id: String,
    pub ids: Vec<String>,
}

/// Where a request stands in its card's line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinePlace {
    pub id: String,
    /// Its place among the card's requests in the order asked (1 = the first).
    pub position: i64,
    pub count: i64,
    /// Approved and not done yet: the request it still waits for.
    pub waits_on: Option<String>,
    /// That request's own place on this card, when it is on it.
    pub waits_on_at: Option<i64>,
    /// Approved and free to run since then.
    pub free_since: Option<i64>,
}

/// What a request on a shared card says for itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnWords {
    pub why: Option<String>,
    pub origin: Option<String>,
}

/// A routine group's row in a digest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DigestRow {
    pub id: String,
    pub title: String,
    pub agent_id: String,
    pub count: i64,
    /// What its requests hold, each once, while they are few enough to say whole.
    pub detail: String,
}

/// A routine group's rows, what hides behind "See the others", and whether it can close again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DigestRows {
    pub rows: Vec<DigestRow>,
    pub hidden: i64,
    pub folds: bool,
}

fn sort_asked(items: &mut [Approval]) {
    items.sort_by_key(|approval| (approval.created_at, approval.id.clone()));
}

/// The requests on one approval card, oldest first: its own and every request of the agent that joined it there.
pub fn card_items(list: &[Approval], message_id: &str, first: Option<&Approval>) -> Vec<Approval> {
    let mut out: Vec<Approval> = Vec::new();
    for approval in list.iter().cloned().chain(first.cloned()) {
        let belongs =
            approval.message_id.as_deref() == Some(message_id) || first.is_some_and(|first| first.id == approval.id);
        if belongs && !out.iter().any(|seen| seen.id == approval.id) {
            out.push(approval);
        }
    }
    sort_asked(&mut out);
    out
}

/// The items still waiting that this person may decide, and how many waiting ones they can't.
pub fn approve_all_scope(items: &[Approval], now: i64) -> Scope {
    let waiting: Vec<&Approval> =
        items.iter().filter(|approval| approval.status == "pending" && approval.expires_at > now).collect();
    let ids: Vec<String> =
        waiting.iter().filter(|approval| approval.can_decide).map(|approval| approval.id.clone()).collect();
    Scope { blocked: waiting.len() as i64 - ids.len() as i64, waiting: waiting.len() as i64, ids }
}

/// "Approve all" per agent, over every card: each agent with at least two waiting requests this person may decide.
pub fn approve_all_by_agent(list: &[Approval], now: i64) -> Vec<AgentGroup> {
    let mut sorted = list.to_vec();
    sort_asked(&mut sorted);
    let mut agents: Vec<String> = Vec::new();
    let mut groups: Vec<Vec<Approval>> = Vec::new();
    for approval in sorted {
        match agents.iter().position(|agent| *agent == approval.agent_id) {
            Some(index) => groups[index].push(approval),
            None => {
                agents.push(approval.agent_id.clone());
                groups.push(vec![approval]);
            }
        }
    }
    groups
        .into_iter()
        .filter_map(|items| {
            let scope = approve_all_scope(&items, now);
            (scope.ids.len() > 1).then(|| AgentGroup { agent_id: items[0].agent_id.clone(), ids: scope.ids })
        })
        .collect()
}

/// A request past its deadline reads as expired, before the server's event says so.
pub fn as_of_now(approval: &Approval, now: i64) -> Approval {
    let mut out = approval.clone();
    if approval.status == "pending" && approval.expires_at <= now {
        out.status = "expired".to_owned();
    }
    out
}

/// The card's shared deadline: the earliest of its waiting items.
pub fn card_deadline(items: &[Approval]) -> Option<i64> {
    items.iter().filter(|approval| approval.status == "pending").map(|approval| approval.expires_at).min()
}

/// A list of approvals as their cards, in the order the agents asked; one without a card stands alone.
pub fn approval_cards(list: &[Approval]) -> Vec<Vec<Approval>> {
    let mut sorted = list.to_vec();
    sort_asked(&mut sorted);
    let mut keys: Vec<String> = Vec::new();
    let mut cards: Vec<Vec<Approval>> = Vec::new();
    for approval in sorted {
        let key = approval.message_id.clone().unwrap_or_else(|| approval.id.clone());
        match keys.iter().position(|known| *known == key) {
            Some(index) => cards[index].push(approval),
            None => {
                keys.push(key);
                cards.push(vec![approval]);
            }
        }
    }
    cards
}

fn lined(approval: &Approval) -> bool {
    approval.run_id.is_some() && approval.run_at.is_none()
}

fn to_do(approval: &Approval) -> bool {
    approval.status == "approved" && approval.executed_at.is_none() && approval.result.is_none() && lined(approval)
}

fn holds(approval: &Approval, now: i64) -> bool {
    (approval.status == "pending" && now - approval.created_at < STALE_HOLD_MS)
        || (approval.status == "approved" && approval.result.is_none())
}

/// When nothing more happens to a request: decided other than approved, or approved and done.
fn settled_at(approval: &Approval) -> Option<i64> {
    match approval.status.as_str() {
        "pending" => None,
        "approved" => approval
            .result
            .as_ref()
            .map(|_| approval.executed_at.or(approval.decided_at).unwrap_or(approval.created_at)),
        "expired" => Some(approval.decided_at.unwrap_or(approval.expires_at)),
        _ => Some(approval.decided_at.unwrap_or(approval.created_at)),
    }
}

/// The order of a card's requests: an approved action still to do waits for its run's requests still waiting for a person,
/// and for the other runs' requests its run was told already waited. Actions approved ahead stand outside the line.
pub fn approval_line(card: &[Approval], known: &[Approval], now: i64) -> Vec<LinePlace> {
    let mut items = card.to_vec();
    sort_asked(&mut items);
    let mut all: Vec<Approval> = Vec::new();
    for approval in known.iter().chain(items.iter()) {
        if !all.iter().any(|seen| seen.id == approval.id) {
            all.push(approval.clone());
        }
    }
    sort_asked(&mut all);
    let mut out = Vec::with_capacity(items.len());
    for (index, approval) in items.iter().enumerate() {
        let mut waits_on: Option<&Approval> = None;
        let mut free_since: Option<i64> = None;
        if to_do(approval) {
            let own: Vec<&Approval> = all
                .iter()
                .filter(|other| other.id != approval.id && lined(other) && other.run_id == approval.run_id)
                .collect();
            let after: Vec<&str> = all
                .iter()
                .filter(|other| other.run_id == approval.run_id && to_do(other))
                .flat_map(|other| other.after_ids.iter().map(String::as_str))
                .collect();
            let before: Vec<&Approval> = all
                .iter()
                .filter(|other| after.contains(&other.id.as_str()) && lined(other) && other.run_id != approval.run_id)
                .collect();
            waits_on = own
                .iter()
                .copied()
                .find(|other| other.status == "pending")
                .or_else(|| before.iter().copied().find(|other| holds(other, now)));
            if waits_on.is_none() {
                let mut times: Vec<i64> =
                    own.iter().chain(before.iter()).filter_map(|other| settled_at(other)).collect();
                times.push(approval.decided_at.unwrap_or(approval.created_at));
                free_since = times.into_iter().max();
            }
        }
        let waits_on_at =
            waits_on.and_then(|waits_on| items.iter().position(|item| item.id == waits_on.id)).map(|at| at as i64 + 1);
        out.push(LinePlace {
            id: approval.id.clone(),
            position: index as i64 + 1,
            count: items.len() as i64,
            waits_on: waits_on.map(|other| other.id.clone()),
            waits_on_at,
            free_since,
        });
    }
    out
}

/// What a request on a shared card says for itself: its why and where it came from, where they differ from the card's
/// lead request.
pub fn item_own_words(approval: &Approval, lead: &Approval) -> OwnWords {
    OwnWords {
        why: approval.why.clone().filter(|why| Some(why) != lead.why.as_ref()),
        origin: approval.origin.clone().filter(|origin| Some(origin) != lead.origin.as_ref()),
    }
}

fn approve_always_offered(approval: &Approval) -> bool {
    approval.status == "pending" && approval.can_decide && approval.approve_always.is_some()
}

/// "Approve always" on a shared card: once per kind, on the first request where it is offered.
pub fn approve_always_on(items: &[Approval]) -> Vec<String> {
    let mut kinds: Vec<String> = Vec::new();
    let mut ids = Vec::new();
    for approval in items {
        if !approve_always_offered(approval) {
            continue;
        }
        let kind = kind_of(approval);
        if !kinds.contains(&kind) {
            kinds.push(kind);
            ids.push(approval.id.clone());
        }
    }
    ids
}

/// The same "Approve always" kind too: the connection the tool name says, and the action.
fn kind_of(approval: &Approval) -> String {
    format!(
        "{}|{}|{}|{}|{}",
        approval.agent_id,
        approval.tool,
        approval.title,
        approval.connector_account.as_deref().unwrap_or(""),
        approval.approve_always.as_deref().unwrap_or(""),
    )
}

fn same_kind(left: &Approval, right: &Approval) -> bool {
    kind_of(left) == kind_of(right)
}

/// A key for each run that stays the same while its requests are decided one by one.
pub fn run_keys(runs: &[Vec<Approval>]) -> Vec<String> {
    let mut seen: Vec<(String, usize)> = Vec::new();
    runs.iter()
        .map(|run| {
            let Some(first) = run.first() else { return String::new() };
            if run.len() < 2 {
                return first.id.clone();
            }
            let kind = kind_of(first);
            let n = seen.iter().find(|(known, _)| *known == kind).map_or(0, |(_, n)| *n);
            match seen.iter_mut().find(|(known, _)| *known == kind) {
                Some((_, count)) => *count += 1,
                None => seen.push((kind.clone(), 1)),
            }
            format!("{kind}#{n}")
        })
        .collect()
}

/// A card's items as they are drawn: several waiting requests of one kind in a row come together as one run; a run this
/// person may decide only one of stands apart again.
pub fn approval_runs(items: &[Approval], now: i64) -> Vec<Vec<Approval>> {
    let mut runs: Vec<Vec<Approval>> = Vec::new();
    for approval in items {
        let joins = runs
            .last()
            .and_then(|run| run.first())
            .is_some_and(|head| approval.status == "pending" && head.status == "pending" && same_kind(head, approval));
        if joins {
            if let Some(run) = runs.last_mut() {
                run.push(approval.clone());
            }
        } else {
            runs.push(vec![approval.clone()]);
        }
    }
    runs.into_iter()
        .flat_map(|run| {
            if run.len() > 1 && approve_all_scope(&run, now).ids.len() == 1 {
                run.into_iter().map(|approval| vec![approval]).collect::<Vec<_>>()
            } else {
                vec![run]
            }
        })
        .collect()
}

/// The other requests "Approve always" on that one approves with it: those on its card this person may decide and the
/// same rule covers.
pub fn approve_always_also(card: &[Approval], approval: &Approval) -> Vec<String> {
    if approval.approve_always.is_none() {
        return Vec::new();
    }
    card.iter()
        .filter(|other| {
            other.id != approval.id && other.status == "pending" && other.can_decide && same_kind(other, approval)
        })
        .map(|other| other.id.clone())
        .collect()
}

/// A digest's routine approvals: one tap approves them together, fewer than two are no group.
pub fn digest_groups(items: &[Approval], now: i64) -> Vec<Approval> {
    let routine: Vec<Approval> = items
        .iter()
        .filter(|approval| as_of_now(approval, now).status == "pending" && approval.can_decide && approval.routine)
        .cloned()
        .collect();
    if routine.len() > 1 { routine } else { Vec::new() }
}

/// A routine group's rows: the requests of one agent that read the same are one row with how many.
pub fn digest_rows(routine: &[Approval], all: bool) -> DigestRows {
    let mut keys: Vec<String> = Vec::new();
    let mut rows: Vec<DigestRow> = Vec::new();
    let mut details: Vec<Vec<String>> = Vec::new();
    for approval in routine {
        let key = format!("{}\n{}", approval.agent_id, approval.title);
        match keys.iter().position(|known| *known == key) {
            Some(index) => {
                rows[index].count += 1;
                if !approval.detail.is_empty() && !details[index].contains(&approval.detail) {
                    details[index].push(approval.detail.clone());
                }
            }
            None => {
                keys.push(key);
                rows.push(DigestRow {
                    id: approval.id.clone(),
                    title: approval.title.clone(),
                    agent_id: approval.agent_id.clone(),
                    count: 1,
                    detail: String::new(),
                });
                details.push(if approval.detail.is_empty() { Vec::new() } else { vec![approval.detail.clone()] });
            }
        }
    }
    for (index, row) in rows.iter_mut().enumerate() {
        if details[index].len() <= DIGEST_DETAILS {
            row.detail = details[index].join(", ");
        }
    }
    let folds = rows.len() > DIGEST_ROWS + 1;
    let shown = if all || !folds { rows.len() } else { DIGEST_ROWS };
    let hidden: i64 = rows[shown..].iter().map(|row| row.count).sum();
    rows.truncate(shown);
    DigestRows { rows, hidden, folds }
}

/// Where an action prepared ahead stands; none for an action that runs once approved, or a refused one.
pub fn ahead_phase(approval: &Approval) -> Option<&'static str> {
    if approval.run_at.is_none() {
        return None;
    }
    if approval.executed_at.is_some() {
        return Some("ran");
    }
    match approval.status.as_str() {
        "pending" => Some("asking"),
        "approved" => Some("scheduled"),
        "expired" => Some(if approval.decided_at.is_some() { "lapsed" } else { "unapproved" }),
        "canceled" => Some("canceled"),
        _ => None,
    }
}

/// Where a request stands for its review; `place` is where it stands on its card.
pub fn approval_phase(approval: &Approval, now: i64, place: Option<&LinePlace>) -> String {
    if approval.status == "pending" {
        return "waiting".to_owned();
    }
    if approval.status == "approved" {
        if let Some(result) = &approval.result {
            if result.not_run_after {
                return "notRun".to_owned();
            }
            return if result.ok { "done".to_owned() } else { "failed".to_owned() };
        }
        if approval.executed_at.is_some() {
            return "done".to_owned();
        }
        if ahead_phase(approval) == Some("scheduled") {
            return "scheduled".to_owned();
        }
        if place.is_some_and(|place| place.waits_on.is_some()) {
            return "queued".to_owned();
        }
        let since = place.and_then(|place| place.free_since).or(approval.decided_at);
        return if now - since.unwrap_or(0) < RUNNING_FOR_MS { "running".to_owned() } else { "done".to_owned() };
    }
    approval.status.clone()
}

/// The word each phase reads as (`approvals.status.*`); none for a request still waiting.
pub fn phase_status(phase: &str) -> Option<&'static str> {
    match phase {
        "queued" => Some("queued"),
        "notRun" => Some("notRun"),
        "running" => Some("running"),
        "scheduled" => Some("scheduled"),
        "done" => Some("approved"),
        "failed" => Some("failed"),
        "refused" => Some("refused"),
        "expired" => Some("expired"),
        "canceled" => Some("canceled"),
        _ => None,
    }
}

fn place_json(place: &LinePlace) -> Value {
    json!({
        "id": place.id,
        "position": place.position,
        "count": place.count,
        "waitsOn": place.waits_on,
        "waitsOnAt": place.waits_on_at,
        "freeSince": place.free_since,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let mut first = request("a1", "ag1", "pending", 100, 900_000);
    first.message_id = Some("m1".to_owned());
    first.run_id = Some("r1".to_owned());
    first.why = Some("Runs the November report".to_owned());
    first.approve_always = Some("sql-reads".to_owned());
    let mut second = request("a2", "ag1", "pending", 200, 800_000);
    second.message_id = Some("m1".to_owned());
    second.run_id = Some("r1".to_owned());
    second.approve_always = Some("sql-reads".to_owned());
    let mut third = request("a3", "ag1", "approved", 300, 700_000);
    third.message_id = Some("m1".to_owned());
    third.run_id = Some("r1".to_owned());
    third.decided_at = Some(400);
    third.tool = "sql".to_owned();
    third.title = "Query".to_owned();
    third.why = Some("Needs the numbers first".to_owned());
    third.origin = Some("routine:Morning".to_owned());
    let mut fourth = request("a4", "ag2", "pending", 50, 950_000);
    fourth.routine = true;
    fourth.tool = "email".to_owned();
    fourth.title = "Send".to_owned();
    fourth.detail = "email".to_owned();
    let mut fifth = request("a5", "ag2", "pending", 60, 960_000);
    fifth.routine = true;
    fifth.tool = "email".to_owned();
    fifth.title = "Send".to_owned();
    fifth.detail = "email".to_owned();
    let mut sixth = request("a6", "ag2", "pending", 70, 970_000);
    sixth.routine = true;
    sixth.tool = "email".to_owned();
    sixth.title = "Send".to_owned();
    sixth.detail = "slack".to_owned();
    let mut ahead = request("a7", "ag3", "pending", 80, 990_000);
    ahead.run_at = Some(800_000);
    let mut late = request("a8", "ag3", "pending", 90, 10);
    late.run_at = Some(800_000);
    let mut canceled = request("a9", "ag3", "canceled", 95, 990_000);
    canceled.run_at = Some(800_000);
    let all = vec![
        first.clone(),
        second,
        third.clone(),
        fourth.clone(),
        fifth,
        sixth.clone(),
        ahead.clone(),
        late.clone(),
        canceled.clone(),
    ];
    let card = card_items(&all, "m1", Some(&first));
    let scope = approve_all_scope(&card, 500_000);
    let by_agent = approve_all_by_agent(&all, 500_000);
    let deadline = card_deadline(&card);
    let cards = approval_cards(&all);
    let line = approval_line(&card, &all, 500_000);
    let third_place = line.iter().find(|place| place.id == "a3");
    let own = item_own_words(&third, &first);
    let routine = digest_groups(&all, 500_000);
    let digest = digest_rows(&routine, false);
    let always = approve_always_on(&all);
    let mut scheduled = third.clone();
    scheduled.run_at = Some(800_000);
    let mut lapsed = canceled.clone();
    lapsed.status = "expired".to_owned();
    lapsed.decided_at = Some(1);
    let mut unapproved = late.clone();
    unapproved.status = "expired".to_owned();
    let late_now = as_of_now(&late, 500_000);
    let runs = approval_runs(&card, 500_000);
    let keys = run_keys(&runs);
    let also = approve_always_also(&card, &first);
    json!({
        "headline": format!("{} card · {} waiting", card.len(), scope.waiting),
        "tone": "accent",
        "icon": "checkmark.seal",
        "reasonMax": APPROVAL_REASON_MAX,
        "timing": { "running": RUNNING_FOR_MS, "stale": STALE_HOLD_MS, "digestRows": DIGEST_ROWS },
        "card": card.iter().map(|approval| approval.id.clone()).collect::<Vec<_>>(),
        "scope": { "ids": scope.ids, "waiting": scope.waiting, "blocked": scope.blocked },
        "byAgent": by_agent.iter().map(|group| json!({ "agentId": group.agent_id, "ids": group.ids })).collect::<Vec<_>>(),
        "deadline": deadline,
        "cards": cards.iter().map(|card| card.iter().map(|approval| approval.id.clone()).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "line": line.iter().map(place_json).collect::<Vec<_>>(),
        "ownWords": { "why": own.why, "origin": own.origin },
        "always": always,
        "alwaysAlso": also,
        "runs": runs.iter().map(|run| run.iter().map(|approval| approval.id.clone()).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "runKeys": keys,
        "digest": {
            "routine": routine.iter().map(|approval| approval.id.clone()).collect::<Vec<_>>(),
            "rows": digest.rows.iter().map(|row| json!({
                "id": row.id, "title": row.title, "agentId": row.agent_id, "count": row.count, "detail": row.detail,
            })).collect::<Vec<_>>(),
            "hidden": digest.hidden,
            "folds": digest.folds,
        },
        "phases": {
            "waiting": approval_phase(&first, 500_000, None),
            "queued": approval_phase(&third, 500_000, third_place),
            "running": approval_phase(&third, 500_000, None),
            "ahead": approval_phase(&scheduled, 500_000, None),
            "late": approval_phase(&late_now, 500_000, None),
            "cancelled": approval_phase(&canceled, 500_000, None),
        },
        "ahead": {
            "asking": ahead_phase(&ahead),
            "scheduled": ahead_phase(&scheduled),
            "lapsed": ahead_phase(&lapsed),
            "unapproved": ahead_phase(&unapproved),
        },
        "statuses": {
            "done": phase_status("done"),
            "queued": phase_status("queued"),
            "waiting": phase_status("waiting"),
        },
        "escaped": {
            "late": as_of_now(&late, 500_000).status,
            "open": as_of_now(&first, 500_000).status,
        },
        "words": { "third": third_place.and_then(|place| place.waits_on.clone()) },
        "lineText": format!("{} · {}", scope.ids.len(), runs.len()),
        "summary": [
            { "key": "waiting", "value": scope.waiting.to_string() },
            { "key": "cards", "value": cards.len().to_string() },
            { "key": "routine", "value": routine.len().to_string() },
        ],
    })
}

/// A request for the card's sample.
fn request(id: &str, agent_id: &str, status: &str, created_at: i64, expires_at: i64) -> Approval {
    Approval {
        id: id.to_owned(),
        agent_id: agent_id.to_owned(),
        status: status.to_owned(),
        created_at,
        expires_at,
        can_decide: true,
        tool: "run_code".to_owned(),
        title: "Run python code".to_owned(),
        ..Approval::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approval(id: &str, agent_id: &str, status: &str, created_at: i64) -> Approval {
        Approval {
            id: id.to_owned(),
            agent_id: agent_id.to_owned(),
            status: status.to_owned(),
            created_at,
            expires_at: created_at + 1_000_000,
            can_decide: true,
            tool: "run_code".to_owned(),
            title: "Run".to_owned(),
            ..Approval::default()
        }
    }

    #[test]
    fn the_card() {
        // the card's own and its agent's requests there, oldest first, each once
        let mut first = approval("a1", "ag1", "pending", 100);
        first.message_id = Some("m1".to_owned());
        let mut second = approval("a2", "ag1", "pending", 200);
        second.message_id = Some("m1".to_owned());
        let mut elsewhere = approval("a3", "ag1", "pending", 50);
        elsewhere.message_id = Some("m2".to_owned());
        let list = vec![second.clone(), elsewhere.clone(), first.clone()];
        let card = card_items(&list, "m1", Some(&first));
        assert_eq!(card.iter().map(|approval| approval.id.as_str()).collect::<Vec<_>>(), ["a1", "a2"]);
        // the first copy of an id wins
        let mut fresher = first.clone();
        fresher.status = "approved".to_owned();
        let merged = card_items(&[fresher], "m1", Some(&first));
        assert_eq!(merged[0].status, "approved");
        // what Approve all covers
        let mut blind = approval("a4", "ag1", "pending", 400);
        blind.can_decide = false;
        let mut gone = approval("a5", "ag1", "pending", 10);
        gone.expires_at = 20;
        let scope = approve_all_scope(&[first.clone(), second.clone(), blind, gone], 300);
        assert_eq!(scope.ids, ["a1", "a2"]);
        assert_eq!(scope.waiting, 3);
        assert_eq!(scope.blocked, 1);
        // per agent, two or more
        let groups = approve_all_by_agent(&[first.clone(), second.clone(), approval("b1", "ag2", "pending", 10)], 300);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].agent_id, "ag1");
        assert_eq!(groups[0].ids, ["a1", "a2"]);
        // a deadline, and a request past it
        assert_eq!(card_deadline(&[first.clone(), second.clone()]), Some(1_000_100));
        assert_eq!(card_deadline(&[approval("c", "ag1", "approved", 1)]), None);
        assert_eq!(as_of_now(&gone, 300).status, "expired");
        assert_eq!(as_of_now(&first, 300).status, "pending");
        // the list as its cards
        let cards = approval_cards(&list);
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].iter().map(|approval| approval.id.as_str()).collect::<Vec<_>>(), ["a3"]);
        // one without a card stands alone
        let alone = approval("d1", "ag1", "pending", 1);
        assert_eq!(approval_cards(&[alone]).len(), 1);
    }

    #[test]
    fn the_line() {
        // a run's approved action waits for its run's pending request
        let mut first = approval("a1", "ag1", "pending", 100);
        first.message_id = Some("m1".to_owned());
        first.run_id = Some("r1".to_owned());
        let mut third = approval("a3", "ag1", "approved", 300);
        third.message_id = Some("m1".to_owned());
        third.run_id = Some("r1".to_owned());
        third.decided_at = Some(400);
        let card = vec![first.clone(), third.clone()];
        let line = approval_line(&card, &card, 500_000);
        assert_eq!(line.len(), 2);
        assert_eq!(line[0].position, 1);
        assert_eq!(line[0].count, 2);
        assert_eq!(line[0].waits_on, None);
        assert_eq!(line[1].waits_on.as_deref(), Some("a1"));
        assert_eq!(line[1].waits_on_at, Some(1));
        assert_eq!(line[1].free_since, None);
        // once its run's request settles, it is free from then
        let mut settled = first.clone();
        settled.status = "refused".to_owned();
        settled.decided_at = Some(450);
        let free = approval_line(&[settled, third.clone()], &[], 500_000);
        assert_eq!(free[1].waits_on, None);
        assert_eq!(free[1].free_since, Some(450));
        // an action approved ahead stands outside the line
        let mut ahead = third.clone();
        ahead.run_at = Some(600);
        assert!(!to_do(&ahead));
        // its own why and origin on a shared card
        let mut lead = first.clone();
        lead.why = Some("Runs the report".to_owned());
        let mut own = third.clone();
        own.why = Some("Runs the report".to_owned());
        own.origin = Some("routine:Morning".to_owned());
        let words = item_own_words(&own, &lead);
        assert_eq!(words.why, None);
        assert_eq!(words.origin.as_deref(), Some("routine:Morning"));
        own.why = Some("Needs the numbers".to_owned());
        assert_eq!(item_own_words(&own, &lead).why.as_deref(), Some("Needs the numbers"));
    }

    #[test]
    fn the_runs_and_the_always() {
        let mut first = approval("a1", "ag1", "pending", 100);
        first.approve_always = Some("sql-reads".to_owned());
        let mut second = approval("a2", "ag1", "pending", 200);
        second.approve_always = Some("sql-reads".to_owned());
        let mut third = approval("a3", "ag1", "approved", 300);
        third.approve_always = Some("sql-reads".to_owned());
        let mut other = approval("a4", "ag1", "pending", 400);
        other.approve_always = Some("email".to_owned());
        // once per kind
        assert_eq!(approve_always_on(&[first.clone(), second.clone(), third.clone(), other.clone()]), ["a1", "a4"]);
        // what it approves with
        assert_eq!(approve_always_also(&[first.clone(), second.clone(), third.clone()], &first), ["a2"]);
        assert_eq!(approve_always_also(&[first.clone()], &third), ["a1"]);
        // runs: the same kind in a row
        let runs = approval_runs(&[first.clone(), second.clone(), other.clone()], 500_000);
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].iter().map(|approval| approval.id.as_str()).collect::<Vec<_>>(), ["a1", "a2"]);
        assert_eq!(runs[1][0].id, "a4");
        // a run this person may decide only one of stands apart
        let mut blind = second.clone();
        blind.can_decide = false;
        let split = approval_runs(&[first.clone(), blind], 500_000);
        assert_eq!(split.len(), 2);
        // a run's key holds while its requests are decided one by one
        let keys = run_keys(&[vec![first.clone(), second.clone()], vec![other.clone()]]);
        assert_eq!(keys.len(), 2);
        assert!(keys[0].ends_with("#0"));
        assert_eq!(keys[1], "a4");
        assert_eq!(run_keys(&[vec![]]), [""]);
    }

    #[test]
    fn the_digest_and_the_phases() {
        let mut one = approval("a1", "ag2", "pending", 10);
        one.routine = true;
        one.title = "Send".to_owned();
        one.detail = "email".to_owned();
        let mut two = approval("a2", "ag2", "pending", 20);
        two.routine = true;
        two.title = "Send".to_owned();
        two.detail = "email".to_owned();
        let mut three = approval("a3", "ag2", "pending", 30);
        three.routine = true;
        three.title = "Send".to_owned();
        three.detail = "slack".to_owned();
        let items = vec![one.clone(), two.clone(), three.clone(), approval("b1", "ag2", "pending", 40)];
        let routine = digest_groups(&items, 500_000);
        assert_eq!(routine.iter().map(|approval| approval.id.as_str()).collect::<Vec<_>>(), ["a1", "a2", "a3"]);
        assert_eq!(digest_groups(&[one.clone()], 500_000), Vec::<Approval>::new());
        // one row per agent and title, its details while few
        let digest = digest_rows(&routine, false);
        assert_eq!(digest.rows.len(), 1);
        assert_eq!(digest.rows[0].count, 3);
        assert_eq!(digest.rows[0].detail, "email, slack");
        assert!(!digest.folds);
        // a group with two requests past their deadline has none
        let mut expired = one.clone();
        expired.expires_at = 5;
        assert!(digest_groups(&[expired, two.clone()], 500_000).is_empty());
        // where a request stands
        let mut queued = approval("q", "ag1", "approved", 100);
        queued.run_id = Some("r1".to_owned());
        queued.decided_at = Some(200);
        let waiting_on = LinePlace { id: "q".to_owned(), waits_on: Some("p".to_owned()), ..LinePlace::default() };
        assert_eq!(approval_phase(&queued, 500_000, Some(&waiting_on)), "queued");
        assert_eq!(approval_phase(&queued, 500_000, None), "running");
        assert_eq!(approval_phase(&queued, 5_000_000, None), "done");
        assert_eq!(approval_phase(&approval("p", "ag1", "pending", 1), 500_000, None), "waiting");
        // approved and its run was told another was refused before it
        let mut not_run = queued.clone();
        not_run.result = Some(Outcome { ok: false, not_run_after: true });
        assert_eq!(approval_phase(&not_run, 500_000, None), "notRun");
        let mut failed = queued.clone();
        failed.result = Some(Outcome { ok: false, not_run_after: false });
        assert_eq!(approval_phase(&failed, 500_000, None), "failed");
        // actions ahead
        let mut ahead = queued.clone();
        ahead.run_at = Some(600);
        assert_eq!(ahead_phase(&ahead), Some("scheduled"));
        assert_eq!(approval_phase(&ahead, 500_000, None), "scheduled");
        let mut asking = approval("ask", "ag1", "pending", 10);
        asking.run_at = Some(600);
        assert_eq!(ahead_phase(&asking), Some("asking"));
        let mut lapsed = queued.clone();
        lapsed.status = "expired".to_owned();
        lapsed.decided_at = Some(400);
        assert_eq!(ahead_phase(&lapsed), Some("lapsed"));
        let mut unapproved = lapsed.clone();
        unapproved.decided_at = None;
        assert_eq!(ahead_phase(&unapproved), Some("unapproved"));
        assert_eq!(ahead_phase(&queued), None);
        // the word each phase reads as
        assert_eq!(phase_status("done"), Some("approved"));
        assert_eq!(phase_status("notRun"), Some("notRun"));
        assert_eq!(phase_status("waiting"), None);
        assert_eq!(phase_status("nope"), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["card"], json!(["a1", "a2", "a3"]));
        assert_eq!(state["scope"]["ids"], json!(["a1", "a2"]));
        assert_eq!(state["byAgent"][0]["agentId"], "ag2");
        assert_eq!(state["byAgent"][1]["agentId"], "ag1");
        assert_eq!(state["deadline"], 800_000);
        assert_eq!(state["cards"].as_array().unwrap().len(), 7);
        assert_eq!(state["line"][2]["id"], "a3");
        assert_eq!(state["line"][2]["waitsOn"], "a1");
        assert_eq!(state["line"][2]["waitsOnAt"], 1);
        assert_eq!(state["ownWords"]["why"], "Needs the numbers first");
        assert_eq!(state["ownWords"]["origin"], "routine:Morning");
        assert_eq!(state["always"], json!(["a1", "a4"]));
        assert_eq!(state["alwaysAlso"], json!(["a2"]));
        assert_eq!(state["runs"].as_array().unwrap().len(), 2);
        assert_eq!(state["runKeys"][1], "a3");
        assert_eq!(state["digest"]["routine"], json!(["a4", "a5", "a6"]));
        assert_eq!(state["digest"]["rows"][0]["count"], 3);
        assert_eq!(state["digest"]["rows"][0]["detail"], "email, slack");
        assert_eq!(state["digest"]["hidden"], 0);
        assert_eq!(state["phases"]["queued"], "queued");
        assert_eq!(state["phases"]["running"], "running");
        assert_eq!(state["phases"]["ahead"], "scheduled");
        assert_eq!(state["ahead"]["lapsed"], "lapsed");
        assert_eq!(state["statuses"]["done"], "approved");
        assert_eq!(state["statuses"]["waiting"], null);
        assert_eq!(state["escaped"]["late"], "expired");
        assert_eq!(state["words"]["third"], "a1");
        assert_eq!(state["summary"][2]["key"], "routine");
    }
}
