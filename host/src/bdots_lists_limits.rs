#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/context-limits.ts`, `lib/field-limits.ts`, `lib/owner-split.ts` and
//! `lib/busy-retry.ts` (Apache 2.0): the small rules lists and fields share.
//!
//! How much context an agent reads: the three limits ("200K", "400K", "1M", as the apps write them), the limits worth
//! offering under a model's window (one at or past it reads the same as none), the window a run reads (the model's, or the
//! agent's limit when smaller), "Automatic" summarizing at 200K on Claude Code and Codex, and a coding plan's `[1m]` on a
//! model id saying a million-token window.
//!
//! How much the server takes in its long text fields, in characters. A list split as the Vault splits its items: the
//! team's, the person's own personal ones, and other people's; whether a list shows "Team | Personal"; and the tab it
//! opens on.
//!
//! A read the server was too busy for, tried again up to six times; one the server didn't answer (restarting, the proxy's
//! 502, 503 or 504) up to eight; anything else as the caller says. The wait: the server's `Retry-After` when it gave one,
//! else doubling up to 30 s.
//!
//! Only `botInsights` uses this. `bdots_error_facts` tells a proxy's answer from the server's own.

use serde_json::{Value, json};

/// How much context an agent may read.
pub const CONTEXT_LIMITS: &[i64] = &[200_000, 400_000, 1_000_000];

/// "Automatic" summarizing, on Claude Code and Codex.
pub const AUTO_CONTEXT: i64 = 200_000;

/// How much the server takes in its long text fields, in characters.
pub const FIELD_LIMITS: &[(&str, i64)] = &[
    ("instructions", 50_000),
    ("memory", 8_000),
    ("notebook", 8_000),
    ("workspaceContext", 20_000),
    ("routinePrompt", 50_000),
    ("eventDescription", 10_000),
    ("issueDescription", 50_000),
    ("rightHandGuidance", 2_000),
];

/// Tries of a read an overloaded server turned away.
pub const BUSY_RETRIES: i64 = 6;

/// Tries of a read that got no answer, or a proxy's 502, 503 or 504.
pub const RESTART_RETRIES: i64 = 8;

/// Which tab of "Team | Personal" a thing is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerScope {
    Team,
    Mine,
    Others,
}

impl OwnerScope {
    pub fn as_str(self) -> &'static str {
        match self {
            OwnerScope::Team => "team",
            OwnerScope::Mine => "mine",
            OwnerScope::Others => "others",
        }
    }
}

/// A list split as the Vault splits its items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Split {
    pub team: Vec<String>,
    pub mine: Vec<String>,
    pub others: Vec<String>,
}

/// Whether a number is one of the context limits.
pub fn is_context_limit(tokens: i64) -> bool {
    CONTEXT_LIMITS.contains(&tokens)
}

/// "Automatic" on Claude Code and Codex summarizes here; other programs take no limit.
pub fn auto_context_for(kind: Option<&str>) -> Option<i64> {
    match kind {
        Some("claude_code") | Some("codex") => Some(AUTO_CONTEXT),
        _ => None,
    }
}

/// The limits worth offering under a window: one at or past it reads the same as none.
pub fn context_limits_for(window_tokens: i64) -> Vec<i64> {
    CONTEXT_LIMITS.iter().copied().filter(|limit| *limit <= window_tokens).collect()
}

/// The window a run reads: the model's, or the agent's limit when smaller.
pub fn context_window_within(window_tokens: i64, limit: Option<i64>) -> i64 {
    match limit.filter(|limit| *limit > 0) {
        Some(limit) => window_tokens.min(limit),
        None => window_tokens,
    }
}

/// A context size as the apps write it, in every language: "200K", "400K", "1M".
pub fn context_size(tokens: i64) -> String {
    if tokens >= 1_000_000 {
        format!("{}M", tokens as f64 / 1_000_000.0)
    } else {
        format!("{}K", (tokens as f64 / 1_000.0).round() as i64)
    }
}

/// A coding plan's model id says a million-token window with `[1m]`; else the catalog doesn't know it here.
pub fn plan_window_of(model_id: Option<&str>) -> Option<i64> {
    model_id.filter(|id| id.ends_with("[1m]")).map(|_| 1_000_000)
}

/// The limits "Advanced" offers with a model: those under its window, else every limit.
pub fn context_choices(model_window: Option<i64>, model_id: Option<&str>) -> Vec<i64> {
    match model_window.or_else(|| plan_window_of(model_id)).filter(|window| *window > 0) {
        Some(window) => context_limits_for(window),
        None => CONTEXT_LIMITS.to_vec(),
    }
}

/// How much the server takes in one of its long text fields.
pub fn field_limit(field: &str) -> Option<i64> {
    FIELD_LIMITS.iter().find(|(known, _)| *known == field).map(|(_, limit)| *limit)
}

/// Which tab of "Team | Personal" a thing is in for that person.
pub fn owner_scope_of(owner_user_id: Option<&str>, user_id: &str) -> OwnerScope {
    match owner_user_id.filter(|owner| !owner.is_empty()) {
        None => OwnerScope::Team,
        Some(owner) if owner == user_id => OwnerScope::Mine,
        Some(_) => OwnerScope::Others,
    }
}

/// A list split as the Vault splits its items: the team's, the person's own, and other people's.
pub fn owner_split(items: &[(String, Option<String>)], user_id: &str) -> Split {
    let mut split = Split::default();
    for (id, owner) in items {
        match owner_scope_of(owner.as_deref(), user_id) {
            OwnerScope::Team => split.team.push(id.clone()),
            OwnerScope::Mine => split.mine.push(id.clone()),
            OwnerScope::Others => split.others.push(id.clone()),
        }
    }
    split
}

/// Whether a list shows "Team | Personal": a workspace of one person keeps one list, unless personal ones exist.
pub fn owner_tabs_shown(members: i64, owners: &[Option<&str>]) -> bool {
    members > 1 || owners.iter().any(|owner| owner.is_some_and(|owner| !owner.is_empty()))
}

/// The tab a split list opens on, the same on Skills and Conectores.
pub fn owner_tab_of(shown: bool, picked: Option<&str>, manages: bool, team: i64, mine: i64) -> &'static str {
    if !shown {
        return "team";
    }
    match picked {
        Some("team") => "team",
        Some("personal") => "personal",
        _ => {
            if manages && (team > 0 || mine == 0) {
                "team"
            } else {
                "personal"
            }
        }
    }
}

fn failure_parts(failure: Option<&crate::bdots_error_facts::Failure>) -> (bool, bool, Option<i64>) {
    let Some(failure) = failure else { return (false, false, None) };
    let busy = !failure.network && failure.status == 503 && failure.code == "server_busy";
    let restarting = failure.network
        || (!failure.network
            && matches!(failure.status, 502 | 503 | 504)
            && failure.code == format!("http_{}", failure.status));
    let retry_after = failure.params.get("retryAfterMs").and_then(Value::as_i64).filter(|ms| *ms > 0);
    (busy, restarting, retry_after)
}

/// A query's `retry`: a read the server was too busy for is tried again up to six times, one it didn't answer up to
/// eight, anything else as the caller says.
pub fn should_retry(failure: Option<&crate::bdots_error_facts::Failure>, failure_count: i64, otherwise: bool) -> bool {
    let (busy, restarting, _) = failure_parts(failure);
    if busy {
        failure_count < BUSY_RETRIES
    } else if restarting {
        failure_count < RESTART_RETRIES
    } else {
        otherwise
    }
}

/// A query's `retryDelay`: the server's `Retry-After` when it gave one, else doubling up to 30 s.
pub fn busy_retry_delay(failure: Option<&crate::bdots_error_facts::Failure>, failure_count: i64) -> i64 {
    let (busy, _, retry_after) = failure_parts(failure);
    if busy {
        if let Some(retry_after) = retry_after {
            return retry_after;
        }
    }
    let doublings = failure_count.clamp(0, 20) as u32;
    (1_000_i64.saturating_mul(1_i64 << doublings)).min(30_000)
}

/// The state the card reads.
pub fn view() -> Value {
    use crate::bdots_error_facts::Failure;
    let busy = Failure {
        status: 503,
        code: "server_busy".to_owned(),
        params: json!({ "retryAfterMs": 5_000 }),
        ..Failure::default()
    };
    let proxy = Failure { status: 503, code: "http_503".to_owned(), ..Failure::default() };
    let offline = Failure { network: true, ..Failure::default() };
    let refused = Failure { status: 422, code: "message.too_long".to_owned(), ..Failure::default() };
    let items = vec![
        ("skill".to_owned(), None),
        ("mine".to_owned(), Some("u1".to_owned())),
        ("theirs".to_owned(), Some("u2".to_owned())),
        ("empty".to_owned(), Some(String::new())),
    ];
    let split = owner_split(&items, "u1");
    json!({
        "headline": format!("{} limits · {} fields", CONTEXT_LIMITS.len(), FIELD_LIMITS.len()),
        "tone": "accent",
        "icon": "slider.horizontal.3",
        "context": {
            "limits": CONTEXT_LIMITS,
            "sizes": CONTEXT_LIMITS.iter().map(|limit| context_size(*limit)).collect::<Vec<_>>(),
            "under400": context_limits_for(400_000),
            "under100": context_limits_for(100_000),
            "within": context_window_within(1_000_000, Some(200_000)),
            "withinNone": context_window_within(1_000_000, None),
            "auto": { "claude": auto_context_for(Some("claude_code")), "codex": auto_context_for(Some("codex")), "agent": auto_context_for(Some("agent")) },
            "choicesWindow": context_choices(Some(400_000), None),
            "choicesPlan": context_choices(None, Some("sonnet[1m]")),
            "choicesNone": context_choices(None, None),
            "isLimit": { "yes": is_context_limit(400_000), "no": is_context_limit(300_000) },
        },
        "fields": {
            "instructions": field_limit("instructions"),
            "memory": field_limit("memory"),
            "unknown": field_limit("nope"),
        },
        "owners": {
            "scope": {
                "team": owner_scope_of(None, "u1").as_str(),
                "mine": owner_scope_of(Some("u1"), "u1").as_str(),
                "theirs": owner_scope_of(Some("u2"), "u1").as_str(),
                "empty": owner_scope_of(Some(""), "u1").as_str(),
            },
            "split": { "team": split.team, "mine": split.mine, "others": split.others },
            "tabs": {
                "one": owner_tabs_shown(1, &[None]),
                "many": owner_tabs_shown(3, &[None]),
                "personal": owner_tabs_shown(1, &[Some("u1")]),
            },
            "tab": {
                "hidden": owner_tab_of(false, None, true, 2, 0),
                "picked": owner_tab_of(true, Some("personal"), false, 2, 0),
                "manager": owner_tab_of(true, None, true, 2, 0),
                "member": owner_tab_of(true, None, false, 2, 0),
                "empty": owner_tab_of(true, None, true, 0, 0),
            },
        },
        "retry": {
            "busy": should_retry(Some(&busy), 5, false),
            "busyOut": should_retry(Some(&busy), 6, false),
            "proxy": should_retry(Some(&proxy), 7, false),
            "proxyOut": should_retry(Some(&proxy), 8, false),
            "offline": should_retry(Some(&offline), 0, false),
            "refused": should_retry(Some(&refused), 0, false),
            "otherwise": should_retry(Some(&refused), 0, true),
            "delayBusy": busy_retry_delay(Some(&busy), 0),
            "delayProxy": busy_retry_delay(Some(&proxy), 3),
            "delayCapped": busy_retry_delay(Some(&proxy), 10),
        },
        "line": format!("{} · {}", CONTEXT_LIMITS.len(), BUSY_RETRIES),
        "summary": [
            { "key": "limits", "value": CONTEXT_LIMITS.len().to_string() },
            { "key": "fields", "value": FIELD_LIMITS.len().to_string() },
            { "key": "retries", "value": BUSY_RETRIES.to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bdots_error_facts::Failure;

    #[test]
    fn the_context() {
        // the three limits, as the apps write them
        assert_eq!(CONTEXT_LIMITS, [200_000, 400_000, 1_000_000]);
        assert_eq!(context_size(200_000), "200K");
        assert_eq!(context_size(400_000), "400K");
        assert_eq!(context_size(1_000_000), "1M");
        assert_eq!(context_size(1_500_000), "1.5M");
        assert_eq!(context_size(1_250), "1K");
        assert!(is_context_limit(1_000_000));
        assert!(!is_context_limit(300_000));
        // "Automatic" summarizes at 200K on Claude Code and Codex only
        assert_eq!(auto_context_for(Some("claude_code")), Some(AUTO_CONTEXT));
        assert_eq!(auto_context_for(Some("codex")), Some(AUTO_CONTEXT));
        assert_eq!(auto_context_for(Some("agent")), None);
        assert_eq!(auto_context_for(None), None);
        // the limits worth offering under a window
        assert_eq!(context_limits_for(400_000), [200_000, 400_000]);
        assert!(context_limits_for(100_000).is_empty());
        assert_eq!(context_limits_for(1_000_000).len(), 3);
        assert_eq!(context_window_within(1_000_000, Some(200_000)), 200_000);
        assert_eq!(context_window_within(1_000_000, None), 1_000_000);
        assert_eq!(context_window_within(500_000, Some(0)), 500_000);
        // a plan's [1m] says a million, and the choices follow the window
        assert_eq!(plan_window_of(Some("sonnet[1m]")), Some(1_000_000));
        assert_eq!(plan_window_of(Some("sonnet")), None);
        assert_eq!(context_choices(Some(400_000), None), [200_000, 400_000]);
        assert_eq!(context_choices(None, Some("sonnet[1m]")).len(), 3);
        assert_eq!(context_choices(None, None).len(), 3);
    }

    #[test]
    fn the_fields_and_the_owners() {
        // long text fields
        assert_eq!(field_limit("instructions"), Some(50_000));
        assert_eq!(field_limit("memory"), Some(8_000));
        assert_eq!(field_limit("rightHandGuidance"), Some(2_000));
        assert_eq!(field_limit("nope"), None);
        assert_eq!(FIELD_LIMITS.len(), 8);
        // the team's, mine and someone else's
        assert_eq!(owner_scope_of(None, "u1"), OwnerScope::Team);
        assert_eq!(owner_scope_of(Some("u1"), "u1"), OwnerScope::Mine);
        assert_eq!(owner_scope_of(Some("u2"), "u1"), OwnerScope::Others);
        assert_eq!(owner_scope_of(Some(""), "u1"), OwnerScope::Team);
        assert_eq!(OwnerScope::Others.as_str(), "others");
        let items = vec![
            ("a".to_owned(), None),
            ("b".to_owned(), Some("u1".to_owned())),
            ("c".to_owned(), Some("u2".to_owned())),
        ];
        let split = owner_split(&items, "u1");
        assert_eq!(split.team, ["a"]);
        assert_eq!(split.mine, ["b"]);
        assert_eq!(split.others, ["c"]);
        // whether a list shows both tabs
        assert!(!owner_tabs_shown(1, &[None]));
        assert!(owner_tabs_shown(3, &[None]));
        assert!(owner_tabs_shown(1, &[Some("u1")]));
        // the tab it opens on
        assert_eq!(owner_tab_of(false, None, true, 2, 0), "team");
        assert_eq!(owner_tab_of(true, Some("personal"), false, 2, 0), "personal");
        assert_eq!(owner_tab_of(true, None, true, 2, 0), "team");
        assert_eq!(owner_tab_of(true, None, false, 2, 0), "personal");
        assert_eq!(owner_tab_of(true, None, true, 0, 0), "team");
    }

    #[test]
    fn the_retries() {
        let busy = Failure {
            status: 503,
            code: "server_busy".to_owned(),
            params: json!({ "retryAfterMs": 5_000 }),
            ..Failure::default()
        };
        let proxy = Failure { status: 503, code: "http_503".to_owned(), ..Failure::default() };
        let offline = Failure { network: true, ..Failure::default() };
        let refused = Failure { status: 422, code: "message.too_long".to_owned(), ..Failure::default() };
        // six tries for a busy server, eight for one that didn't answer
        assert!(should_retry(Some(&busy), 0, false));
        assert!(should_retry(Some(&busy), 5, false));
        assert!(!should_retry(Some(&busy), 6, false));
        assert!(should_retry(Some(&proxy), 7, false));
        assert!(!should_retry(Some(&proxy), 8, false));
        assert!(should_retry(Some(&offline), 0, false));
        assert!(!should_retry(Some(&refused), 0, false));
        assert!(should_retry(Some(&refused), 0, true));
        assert!(!should_retry(None, 0, false));
        // the wait: the server's hint, else doubling up to 30 s
        assert_eq!(busy_retry_delay(Some(&busy), 0), 5_000);
        assert_eq!(busy_retry_delay(Some(&proxy), 0), 1_000);
        assert_eq!(busy_retry_delay(Some(&proxy), 3), 8_000);
        assert_eq!(busy_retry_delay(Some(&proxy), 10), 30_000);
        assert_eq!(busy_retry_delay(None, 0), 1_000);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["context"]["limits"], json!([200_000, 400_000, 1_000_000]));
        assert_eq!(state["context"]["sizes"], json!(["200K", "400K", "1M"]));
        assert_eq!(state["context"]["under400"], json!([200_000, 400_000]));
        assert_eq!(state["context"]["auto"]["claude"], 200_000);
        assert_eq!(state["context"]["auto"]["agent"], null);
        assert_eq!(state["context"]["choicesPlan"].as_array().unwrap().len(), 3);
        assert_eq!(state["fields"]["instructions"], 50_000);
        assert_eq!(state["fields"]["unknown"], null);
        assert_eq!(state["owners"]["scope"]["theirs"], "others");
        assert_eq!(state["owners"]["split"]["mine"], json!(["mine"]));
        assert_eq!(state["owners"]["split"]["team"], json!(["skill", "empty"]));
        assert_eq!(state["owners"]["tabs"]["personal"], true);
        assert_eq!(state["owners"]["tab"]["member"], "personal");
        assert_eq!(state["retry"]["busyOut"], false);
        assert_eq!(state["retry"]["proxyOut"], false);
        assert_eq!(state["retry"]["otherwise"], true);
        assert_eq!(state["retry"]["delayBusy"], 5_000);
        assert_eq!(state["retry"]["delayCapped"], 30_000);
        assert_eq!(state["summary"][2]["key"], "retries");
    }
}
