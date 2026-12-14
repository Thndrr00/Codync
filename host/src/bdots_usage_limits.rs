#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/usage-pause.ts` and `lib/limits.ts` (Apache 2.0): long work paused near a
//! plan's or a budget's limit, and a workspace's own limits.
//!
//! A paused card read from `meta.actionCard` (`usage_paused`), with its run, the person behind the work, the source
//! (a plan or the budget), the percent, the window, the plan and when it resets. Who may press Continuar agora (the
//! person behind the work, the agent's owner or an admin). An agent's note that it waits on its plan or budget, with the
//! run it holds and the turns behind it; the way out of a wait (a higher limit for a spent budget, an admin; another
//! model for a model's own limit, its owner or an admin; a plan's limit only time ends). A skipped catch-up, its reason,
//! who answered it, whether it may still be answered anyway (for a week) and who may (anyone who asked, the agent's
//! owner, admins). A note waiting on a whole plan's limit, read again every few minutes.
//!
//! Limits without a plan, price or currency: the people and the limit when no one more fits, and the files against the
//! storage limit (`near` from 80%, `full` at it, nothing on its own bucket). A refusal by a limit as the key of its
//! words. Times are epoch milliseconds, already read from the server's timestamps. Only `botInsights` uses this.

use serde_json::{Value, json};

/// "Responder mesmo assim" stays this long after a skip (the server's own window).
pub const ANSWER_ANYWAY_MS: i64 = 7 * 24 * 3600_000;

/// From this share of the storage limit, the meter says that uploads pause at the limit.
pub const STORAGE_NEAR: f64 = 0.8;

/// A routing decision's reason past the workspace's platform AI for the month: only @mentions start agents.
pub const PLATFORM_CAP: &str = "platform_cap";

/// A workspace's limits: the people and the files.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Limits {
    pub members_used: i64,
    pub members_limit: Option<i64>,
    pub storage_used_bytes: i64,
    pub storage_limit_bytes: Option<i64>,
    pub own_storage: bool,
}

/// The workspace's files against its storage limit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StorageLevel {
    pub used_bytes: i64,
    pub limit_bytes: i64,
    pub level: String,
}

/// Long work paused near a plan's or a budget's limit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UsagePauseCard {
    pub kind: String,
    pub state: String,
    pub run_id: Option<String>,
    pub agent_id: String,
    pub for_user_id: Option<String>,
    pub source: String,
    pub percent: i64,
    pub window: Option<String>,
    pub plan: String,
    pub resets_at: Option<String>,
    pub continued_by_user_id: Option<String>,
    pub continued_at: Option<String>,
}

/// A skipped catch-up: why, who handled it, who asked and when.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CatchUpClosed {
    pub reason: String,
    pub who_name: Option<String>,
    pub askers: Vec<String>,
    pub at: i64,
}

/// An agent's note that it waits on its plan or budget.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UsageWait {
    pub run_id: String,
    pub count: i64,
    pub for_user_id: Option<String>,
    pub canceled: bool,
    pub ended: bool,
    pub closed: Option<CatchUpClosed>,
    pub continued_by_user_id: Option<String>,
}

fn str_of(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).filter(|text| !text.is_empty()).map(str::to_owned)
}

/// The paused card of a message, or none.
pub fn usage_pause_card_of(meta: &Value) -> Option<UsagePauseCard> {
    let raw = meta.get("actionCard")?.as_object()?;
    if raw.get("kind").and_then(Value::as_str) != Some("usage_paused") {
        return None;
    }
    let agent_id = raw.get("agentId")?.as_str()?;
    let percent = raw.get("percent")?.as_f64()?;
    let state = match raw.get("state").and_then(Value::as_str) {
        Some(state @ ("continued" | "resumed" | "ended" | "canceled")) => state.to_owned(),
        _ => "paused".to_owned(),
    };
    Some(UsagePauseCard {
        kind: "usage_paused".to_owned(),
        state,
        run_id: str_of(raw.get("runId")),
        agent_id: agent_id.to_owned(),
        for_user_id: str_of(raw.get("forUserId")),
        source: if raw.get("source").and_then(Value::as_str) == Some("budget") {
            "budget".to_owned()
        } else {
            "plan".to_owned()
        },
        percent: percent as i64,
        window: str_of(raw.get("window")),
        plan: raw.get("plan").and_then(Value::as_str).unwrap_or("").to_owned(),
        resets_at: str_of(raw.get("resetsAt")),
        continued_by_user_id: str_of(raw.get("continuedByUserId")),
        continued_at: str_of(raw.get("continuedAt")),
    })
}

/// Continuar agora and "Don't run it" are for the person behind the work, the agent's owner or an admin.
pub fn may_continue_usage(for_user_id: Option<&str>, me_id: Option<&str>, owner_id: Option<&str>, admin: bool) -> bool {
    admin || me_id.is_some_and(|me| for_user_id == Some(me) || owner_id == Some(me))
}

const CLOSED_REASONS: &[&str] = &["solved", "withdrawn", "task_canceled", "mixed"];

fn closed_of(raw: Option<&Value>) -> Option<CatchUpClosed> {
    let closed = raw?.as_object()?;
    let reason = closed.get("reason")?.as_str()?;
    if !CLOSED_REASONS.contains(&reason) {
        return None;
    }
    let who_name = closed.get("who").and_then(|who| who.get("name")).and_then(Value::as_str).map(str::to_owned);
    let askers: Vec<String> = closed
        .get("askers")
        .and_then(Value::as_array)
        .map(|askers| askers.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .unwrap_or_default();
    let at = closed.get("at").and_then(Value::as_i64).unwrap_or(0);
    Some(CatchUpClosed { reason: reason.to_owned(), who_name, askers, at })
}

/// An agent's note that it waits on its plan or budget, with the run it holds; none for a paused card or a note from
/// before notes named their run.
pub fn usage_wait_of(meta: &Value) -> Option<UsageWait> {
    let raw = meta.get("usageWait")?.as_object()?;
    let run_id = str_of(raw.get("runId"))?;
    if usage_pause_card_of(meta).is_some() {
        return None;
    }
    let joined = raw.get("runIds").and_then(Value::as_array).map_or(0, Vec::len) as i64;
    Some(UsageWait {
        run_id,
        count: 1 + joined,
        for_user_id: str_of(raw.get("forUserId")),
        canceled: raw.get("canceled").and_then(Value::as_bool) == Some(true),
        ended: raw.get("ended").and_then(Value::as_bool) == Some(true),
        closed: closed_of(raw.get("closed")),
        continued_by_user_id: str_of(raw.get("continuedByUserId")),
    })
}

/// The way out of a wait on a spent budget (`raiseBudget`, an admin) or one model's own refusal (`changeModel`, its
/// owner or an admin); none for a plan's limit, which only time ends, or for anyone who couldn't do it.
pub fn wait_fix(on: Option<&str>, admin: bool, owner: bool) -> Option<&'static str> {
    match on {
        Some("budget") if admin => Some("raiseBudget"),
        Some("model") if admin || owner => Some("changeModel"),
        _ => None,
    }
}

/// The way out of a wait, by the note's body code.
pub fn usage_wait_fix(body_code: Option<&str>, admin: bool, owner: bool) -> Option<&'static str> {
    let on = match body_code {
        Some("budget_wait") => Some("budget"),
        Some(code) if code.starts_with("plan_model_") => Some("model"),
        _ => None,
    };
    wait_fix(on, admin, owner)
}

/// Who may press "Responder mesmo assim": anyone who asked in it, the agent's owner and admins.
pub fn may_answer_anyway(closed: &CatchUpClosed, me_id: Option<&str>, owner_id: Option<&str>, admin: bool) -> bool {
    admin || me_id.is_some_and(|me| closed.askers.iter().any(|asker| asker == me) || owner_id == Some(me))
}

/// Whether the skip is recent enough to answer it anyway.
pub fn answer_anyway_open(closed: &CatchUpClosed, now: i64) -> bool {
    now - closed.at < ANSWER_ANYWAY_MS
}

/// A skipped catch-up's line, as the key of its words.
pub fn closed_note_key(closed: &CatchUpClosed) -> String {
    format!("chat.body.usage_wait_closed_{}", closed.reason)
}

const PLAN_LIMIT_NOTES: &[&str] = &[
    "plan_limit_wait",
    "plan_limit_wait_unknown",
    "plan_limit_wait_reset",
    "plan_limit_all_wait",
    "plan_limit_all_wait_unknown",
    "plan_limit_cut",
    "plan_limit_cut_unknown",
];

/// A note waiting on a whole plan's limit, which the server reads again every few minutes.
pub fn plan_limit_note(meta: &Value) -> bool {
    meta.get("bodyCode").and_then(Value::as_str).is_some_and(|code| PLAN_LIMIT_NOTES.contains(&code))
}

/// The people and the limit when no one more fits; none while a seat is free or the limit isn't known.
pub fn members_full(limits: &Limits) -> Option<(i64, i64)> {
    let limit = limits.members_limit?;
    if limits.members_used >= limit { Some((limits.members_used, limit)) } else { None }
}

/// The line under a full workspace, as the key of its words (one person has its own).
pub fn members_full_key(limit: i64) -> &'static str {
    if limit == 1 { "limits.members.fullOne" } else { "limits.members.full" }
}

/// The workspace's files against its storage limit; none without one, or on its own bucket.
pub fn storage_level(limits: &Limits) -> Option<StorageLevel> {
    if limits.own_storage {
        return None;
    }
    let limit = limits.storage_limit_bytes?;
    let level = if limits.storage_used_bytes >= limit {
        "full"
    } else if limits.storage_used_bytes as f64 >= limit as f64 * STORAGE_NEAR {
        "near"
    } else {
        "ok"
    };
    Some(StorageLevel { used_bytes: limits.storage_used_bytes, limit_bytes: limit, level: level.to_owned() })
}

/// A refusal by a limit, as the key of its words; none for any other code.
pub fn limit_refusal_key(code: Option<&str>, params: &Value) -> Option<&'static str> {
    let number = |key: &str| params.get(key).and_then(Value::as_f64);
    match code? {
        "org.members_full" => {
            number("members")?;
            let limit = number("limit")?;
            Some(members_full_key(limit as i64))
        }
        "message.too_long" => {
            number("length")?;
            number("max")?;
            Some("channel.tooLong")
        }
        "storage.full" => {
            number("limitBytes")?;
            Some("limits.storage.full")
        }
        "storage.daily_full" => {
            number("limitBytes")?;
            Some("limits.storage.dailyFull")
        }
        _ => None,
    }
}

fn pause_json(card: &UsagePauseCard) -> Value {
    json!({
        "kind": card.kind,
        "state": card.state,
        "runId": card.run_id,
        "agentId": card.agent_id,
        "forUserId": card.for_user_id,
        "source": card.source,
        "percent": card.percent,
        "window": card.window,
        "plan": card.plan,
        "resetsAt": card.resets_at,
        "continuedByUserId": card.continued_by_user_id,
        "continuedAt": card.continued_at,
    })
}

fn closed_json(closed: &CatchUpClosed) -> Value {
    json!({ "reason": closed.reason, "whoName": closed.who_name, "askers": closed.askers, "at": closed.at })
}

/// The state the card reads.
pub fn view() -> Value {
    let pause = json!({
        "actionCard": {
            "kind": "usage_paused",
            "state": "paused",
            "runId": "r1",
            "agentId": "a1",
            "forUserId": "u2",
            "source": "plan",
            "percent": 96,
            "window": "fiveHours",
            "plan": "Claude",
            "resetsAt": "2026-12-14T15:40:00Z"
        }
    });
    let card = usage_pause_card_of(&pause);
    let wait_meta = json!({
        "usageWait": {
            "runId": "r2",
            "runIds": ["r3", "r4"],
            "forUserId": "u2",
            "closed": { "reason": "solved", "who": { "name": "Nina" }, "askers": ["u2", "u5"], "at": 1_000_000 },
            "continuedByUserId": "u2"
        }
    });
    let wait = usage_wait_of(&wait_meta);
    let old_meta = json!({ "usageWait": { "runIds": [] } });
    let closed = wait.as_ref().and_then(|wait| wait.closed.clone()).unwrap_or_default();
    let limits = Limits {
        members_used: 10,
        members_limit: Some(10),
        storage_used_bytes: 9_500,
        storage_limit_bytes: Some(10_000),
        own_storage: false,
    };
    let free = Limits { members_used: 3, members_limit: Some(10), ..limits.clone() };
    let own = Limits { own_storage: true, ..limits.clone() };
    let storage = storage_level(&limits);
    let mut refusal = serde_json::Map::new();
    refusal.insert("members".to_owned(), json!(10));
    refusal.insert("limit".to_owned(), json!(10));
    let mut length = serde_json::Map::new();
    length.insert("length".to_owned(), json!(900));
    length.insert("max".to_owned(), json!(800));
    let mut bytes = serde_json::Map::new();
    bytes.insert("limitBytes".to_owned(), json!(10_000));
    json!({
        "headline": format!("{}% · {} waiting", card.as_ref().map_or(0, |card| card.percent), wait.as_ref().map_or(0, |wait| wait.count)),
        "tone": "accent",
        "icon": "pause.circle",
        "constants": { "answerAnyway": ANSWER_ANYWAY_MS, "storageNear": STORAGE_NEAR, "platformCap": PLATFORM_CAP },
        "pause": card.as_ref().map(pause_json),
        "made": usage_pause_card_of(&json!({ "actionCard": { "kind": "other" } })),
        "canContinue": {
            "admin": may_continue_usage(Some("u2"), Some("u9"), Some("u8"), true),
            "forMe": may_continue_usage(Some("u2"), Some("u2"), None, false),
            "owner": may_continue_usage(Some("u2"), Some("u8"), Some("u8"), false),
            "other": may_continue_usage(Some("u2"), Some("u9"), Some("u8"), false),
        },
        "wait": wait.as_ref().map(|wait| json!({
            "runId": wait.run_id,
            "count": wait.count,
            "canceled": wait.canceled,
            "ended": wait.ended,
            "closed": wait.closed.as_ref().map(closed_json),
            "continuedByUserId": wait.continued_by_user_id,
        })),
        "old": usage_wait_of(&old_meta),
        "fix": {
            "budget": usage_wait_fix(Some("budget_wait"), true, false),
            "budgetOwner": usage_wait_fix(Some("budget_wait"), false, true),
            "model": usage_wait_fix(Some("plan_model_limit"), false, true),
            "modelOther": usage_wait_fix(Some("plan_model_limit"), false, false),
            "plan": usage_wait_fix(Some("plan_limit_wait"), true, true),
            "none": usage_wait_fix(None, true, true),
        },
        "accept": {
            "recent": answer_anyway_open(&closed, 1_000_000 + ANSWER_ANYWAY_MS - 1),
            "old": answer_anyway_open(&closed, 1_000_000 + ANSWER_ANYWAY_MS),
        },
        "closed": {
            "key": closed_note_key(&closed),
            "admin": may_answer_anyway(&closed, None, None, true),
            "asker": may_answer_anyway(&closed, Some("u5"), None, false),
            "other": may_answer_anyway(&closed, Some("u9"), Some("u8"), false),
            "owner": may_answer_anyway(&closed, Some("u8"), Some("u8"), false),
        },
        "plan": {
            "limit": plan_limit_note(&json!({ "bodyCode": "plan_limit_wait" })),
            "other": plan_limit_note(&json!({ "bodyCode": "budget_wait" })),
            "none": plan_limit_note(&json!({})),
        },
        "members": {
            "full": members_full(&limits),
            "room": members_full(&free),
            "key": members_full_key(10),
            "one": members_full_key(1),
        },
        "refusal": {
            "members": limit_refusal_key(Some("org.members_full"), &Value::Object(refusal)),
            "tooLong": limit_refusal_key(Some("message.too_long"), &Value::Object(length)),
            "storage": limit_refusal_key(Some("storage.full"), &Value::Object(bytes)),
            "daily": limit_refusal_key(Some("storage.daily_full"), &Value::Object(bytes)),
            "other": limit_refusal_key(Some("nope"), &Value::Object(bytes)),
            "missing": limit_refusal_key(Some("storage.full"), &json!({})),
        },
        "storage": {
            "level": storage.as_ref().map(|level| json!({ "used": level.used_bytes, "limit": level.limit_bytes, "level": level.level })),
            "own": storage_level(&own),
        },
        "line": format!("{} · {}", card.as_ref().map_or("", |card| card.state.as_str()), wait.as_ref().map_or(0, |wait| wait.count)),
        "summary": [
            { "key": "percent", "value": card.as_ref().map_or(0, |card| card.percent).to_string() },
            { "key": "waiting", "value": wait.as_ref().map_or(0, |wait| wait.count).to_string() },
            { "key": "members", "value": members_full(&limits).map_or(0, |(_, limit)| limit).to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pause() {
        let meta = json!({
            "actionCard": {
                "kind": "usage_paused",
                "state": "continued",
                "runId": "r1",
                "agentId": "a1",
                "forUserId": "u2",
                "source": "budget",
                "percent": 99.6,
                "window": "day",
                "plan": "Claude",
                "resetsAt": "2026-12-14T15:40:00Z",
                "continuedByUserId": "u2",
                "continuedAt": "2026-12-14T12:00:00Z"
            }
        });
        let card = usage_pause_card_of(&meta).unwrap_or_default();
        assert_eq!(card.kind, "usage_paused");
        assert_eq!(card.state, "continued");
        assert_eq!(card.run_id.as_deref(), Some("r1"));
        assert_eq!(card.source, "budget");
        assert_eq!(card.percent, 99);
        assert_eq!(card.window.as_deref(), Some("day"));
        assert_eq!(card.resets_at.as_deref(), Some("2026-12-14T15:40:00Z"));
        // a state the app doesn't know reads as paused, and the source as a plan
        let odd = usage_pause_card_of(
            &json!({ "actionCard": { "kind": "usage_paused", "agentId": "a1", "percent": 50, "state": "nope" } }),
        )
        .unwrap_or_default();
        assert_eq!(odd.state, "paused");
        assert_eq!(odd.source, "plan");
        assert_eq!(odd.run_id, None);
        assert_eq!(usage_pause_card_of(&json!({ "actionCard": { "kind": "other" } })), None);
        assert_eq!(usage_pause_card_of(&json!({})), None);
        // who may continue: admins, the person behind the work, the agent's owner
        assert!(may_continue_usage(Some("u2"), Some("u9"), Some("u8"), true));
        assert!(may_continue_usage(Some("u2"), Some("u2"), None, false));
        assert!(may_continue_usage(Some("u2"), Some("u8"), Some("u8"), false));
        assert!(!may_continue_usage(Some("u2"), Some("u9"), Some("u8"), false));
        assert!(!may_continue_usage(None, None, None, false));
    }

    #[test]
    fn the_wait() {
        let meta = json!({
            "usageWait": {
                "runId": "r2",
                "runIds": ["r3", "r4"],
                "forUserId": "u2",
                "canceled": true,
                "closed": { "reason": "solved", "who": { "name": "Nina" }, "askers": ["u2", "u5"], "at": 1_000 },
                "continuedByUserId": "u2"
            }
        });
        let wait = usage_wait_of(&meta).unwrap_or_default();
        assert_eq!(wait.run_id, "r2");
        assert_eq!(wait.count, 3);
        assert!(wait.canceled);
        assert!(!wait.ended);
        assert_eq!(wait.closed.as_ref().map(|closed| closed.reason.as_str()), Some("solved"));
        assert_eq!(wait.closed.as_ref().and_then(|closed| closed.who_name.as_deref()), Some("Nina"));
        // a note without its run, or one that is a paused card, waits on nothing
        assert_eq!(usage_wait_of(&json!({ "usageWait": { "runIds": [] } })), None);
        let both = json!({
            "usageWait": { "runId": "r2" },
            "actionCard": { "kind": "usage_paused", "agentId": "a1", "percent": 50 }
        });
        assert_eq!(usage_wait_of(&both), None);
        // the way out: a budget needs an admin, a model its owner or an admin, a plan only time
        assert_eq!(usage_wait_fix(Some("budget_wait"), true, false), Some("raiseBudget"));
        assert_eq!(usage_wait_fix(Some("budget_wait"), false, true), None);
        assert_eq!(usage_wait_fix(Some("plan_model_limit"), false, true), Some("changeModel"));
        assert_eq!(usage_wait_fix(Some("plan_model_limit"), false, false), None);
        assert_eq!(usage_wait_fix(Some("plan_limit_wait"), true, true), None);
        assert_eq!(usage_wait_fix(None, true, true), None);
        // answering anyway: for a week, by who asked or the owner or an admin
        let closed = CatchUpClosed {
            reason: "solved".to_owned(),
            who_name: Some("Nina".to_owned()),
            askers: vec!["u2".to_owned(), "u5".to_owned()],
            at: 1_000,
        };
        assert!(answer_anyway_open(&closed, 1_000 + ANSWER_ANYWAY_MS - 1));
        assert!(!answer_anyway_open(&closed, 1_000 + ANSWER_ANYWAY_MS));
        assert!(may_answer_anyway(&closed, None, None, true));
        assert!(may_answer_anyway(&closed, Some("u5"), None, false));
        assert!(!may_answer_anyway(&closed, Some("u9"), Some("u8"), false));
        assert!(may_answer_anyway(&closed, Some("u8"), Some("u8"), false));
        assert_eq!(closed_note_key(&closed), "chat.body.usage_wait_closed_solved");
        // a skipped catch-up with a reason the app doesn't know is not one
        assert_eq!(
            usage_wait_of(&json!({ "usageWait": { "runId": "r", "closed": { "reason": "nope" } } }))
                .unwrap_or_default()
                .closed,
            None
        );
        // a note waiting on a whole plan's limit
        assert!(plan_limit_note(&json!({ "bodyCode": "plan_limit_wait" })));
        assert!(plan_limit_note(&json!({ "bodyCode": "plan_limit_cut" })));
        assert!(!plan_limit_note(&json!({ "bodyCode": "budget_wait" })));
        assert!(!plan_limit_note(&json!({})));
    }

    #[test]
    fn the_limits() {
        // the people when no one more fits
        let full = Limits { members_used: 10, members_limit: Some(10), ..Limits::default() };
        assert_eq!(members_full(&full), Some((10, 10)));
        assert_eq!(members_full(&Limits { members_used: 3, members_limit: Some(10), ..Limits::default() }), None);
        assert_eq!(members_full(&Limits { members_used: 10, members_limit: None, ..Limits::default() }), None);
        assert_eq!(members_full_key(10), "limits.members.full");
        assert_eq!(members_full_key(1), "limits.members.fullOne");
        // the files: near from 80%, full at the limit, nothing on its own bucket
        let level = storage_level(&Limits {
            storage_used_bytes: 9_500,
            storage_limit_bytes: Some(10_000),
            ..Limits::default()
        })
        .unwrap_or_default();
        assert_eq!(level.level, "near");
        let at = storage_level(&Limits {
            storage_used_bytes: 10_000,
            storage_limit_bytes: Some(10_000),
            ..Limits::default()
        })
        .unwrap_or_default();
        assert_eq!(at.level, "full");
        let ok =
            storage_level(&Limits { storage_used_bytes: 100, storage_limit_bytes: Some(10_000), ..Limits::default() })
                .unwrap_or_default();
        assert_eq!(ok.level, "ok");
        assert_eq!(
            storage_level(&Limits {
                storage_used_bytes: 10_000,
                storage_limit_bytes: Some(10_000),
                own_storage: true,
                ..Limits::default()
            }),
            None
        );
        assert_eq!(
            storage_level(&Limits { storage_used_bytes: 10_000, storage_limit_bytes: None, ..Limits::default() }),
            None
        );
        // a refusal by a limit, as the key of its words
        let mut members = serde_json::Map::new();
        members.insert("members".to_owned(), json!(10));
        members.insert("limit".to_owned(), json!(10));
        assert_eq!(limit_refusal_key(Some("org.members_full"), &Value::Object(members)), Some("limits.members.full"));
        let mut one = serde_json::Map::new();
        one.insert("members".to_owned(), json!(1));
        one.insert("limit".to_owned(), json!(1));
        assert_eq!(limit_refusal_key(Some("org.members_full"), &Value::Object(one)), Some("limits.members.fullOne"));
        assert_eq!(limit_refusal_key(Some("org.members_full"), &json!({ "members": 1 })), None);
        let mut long = serde_json::Map::new();
        long.insert("length".to_owned(), json!(900));
        long.insert("max".to_owned(), json!(800));
        assert_eq!(limit_refusal_key(Some("message.too_long"), &Value::Object(long)), Some("channel.tooLong"));
        assert_eq!(limit_refusal_key(Some("message.too_long"), &json!({ "length": 900 })), None);
        let bytes = json!({ "limitBytes": 10_000 });
        assert_eq!(limit_refusal_key(Some("storage.full"), &bytes), Some("limits.storage.full"));
        assert_eq!(limit_refusal_key(Some("storage.daily_full"), &bytes), Some("limits.storage.dailyFull"));
        assert_eq!(limit_refusal_key(Some("storage.full"), &json!({})), None);
        assert_eq!(limit_refusal_key(Some("nope"), &bytes), None);
        assert_eq!(limit_refusal_key(None, &bytes), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["pause"]["state"], "paused");
        assert_eq!(state["pause"]["percent"], 96);
        assert_eq!(state["pause"]["source"], "plan");
        assert_eq!(state["made"], null);
        assert_eq!(state["canContinue"]["admin"], true);
        assert_eq!(state["canContinue"]["forMe"], true);
        assert_eq!(state["canContinue"]["other"], false);
        assert_eq!(state["wait"]["count"], 3);
        assert_eq!(state["wait"]["closed"]["reason"], "solved");
        assert_eq!(state["old"], null);
        assert_eq!(state["fix"]["budget"], "raiseBudget");
        assert_eq!(state["fix"]["plan"], null);
        assert_eq!(state["accept"]["recent"], true);
        assert_eq!(state["accept"]["old"], false);
        assert_eq!(state["closed"]["key"], "chat.body.usage_wait_closed_solved");
        assert_eq!(state["closed"]["asker"], true);
        assert_eq!(state["plan"]["limit"], true);
        assert_eq!(state["members"]["full"], json!([10, 10]));
        assert_eq!(state["members"]["one"], "limits.members.fullOne");
        assert_eq!(state["refusal"]["tooLong"], "channel.tooLong");
        assert_eq!(state["refusal"]["missing"], null);
        assert_eq!(state["storage"]["level"]["level"], "near");
        assert_eq!(state["storage"]["own"], null);
        assert_eq!(state["summary"][2]["key"], "members");
    }
}
