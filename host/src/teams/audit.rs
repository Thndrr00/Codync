//! The team-related lines from the computer's security log: who changed a role or a card, which
//! work was handed off and which interventions were made. Every client can read these, filtered
//! by what happened, which bot it touched and who did it; the full log stays with the computer
//! (`auditLog` is loopback-only).
//!
//! A line is `{at, action, detail, by}`: `by` is the caller's device key (`local` for this
//! computer itself), so the screen can say "Changed by phone". A line from before callers were
//! recorded has no `by` and reads as the computer.

use crate::hub::Hub;
use serde_json::{Value, json};

/// The action a line records, as the audit log names it.
const ROLE_CHANGED: &str = "A bot's role changed";
const ROLES_CHANGED: &str = "A bot's roles changed in a batch";
const CARD_ADDED: &str = "A team card was added";
const CARD_CHANGED: &str = "A team card changed";
const HANDED_OFF: &str = "Work was handed to another bot";
const HANDOFF_CLOSED: &str = "A handoff was closed";
const INTERVENED: &str = "The team was intervened in";
const ACTIONS: [&str; 7] =
    [ROLE_CHANGED, ROLES_CHANGED, CARD_ADDED, CARD_CHANGED, HANDED_OFF, HANDOFF_CLOSED, INTERVENED];

/// The newest lines the team screen reads when no `limit` is asked for.
const DEFAULT_LIMIT: usize = 30;
const MAX_LIMIT: usize = 200;

/// What a client may narrow the log to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Roles,
    Cards,
    Handoffs,
    Interventions,
}

impl Kind {
    fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "roles" | "role" => Some(Self::Roles),
            "cards" | "card" | "tasks" | "task" => Some(Self::Cards),
            "handoffs" | "handoff" => Some(Self::Handoffs),
            "interventions" | "intervention" | "actions" => Some(Self::Interventions),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Roles => "roles",
            Self::Cards => "cards",
            Self::Handoffs => "handoffs",
            Self::Interventions => "interventions",
        }
    }

    fn keeps(self, action: &str) -> bool {
        match self {
            Self::Roles => matches!(action, ROLE_CHANGED | ROLES_CHANGED),
            Self::Cards => matches!(action, CARD_ADDED | CARD_CHANGED),
            // Closing a handoff is still work that left a bot.
            Self::Handoffs => matches!(action, HANDED_OFF | HANDOFF_CLOSED),
            Self::Interventions => action == INTERVENED,
        }
    }
}

/// A line as the screen reads it: the raw fields, plus the filter it answers.
fn row(line: &Value) -> Option<Value> {
    let action = line["action"].as_str()?;
    if !ACTIONS.contains(&action) {
        return None;
    }
    let kind =
        [Kind::Roles, Kind::Cards, Kind::Handoffs, Kind::Interventions].into_iter().find(|kind| kind.keeps(action))?;
    let mut out = line.clone();
    out["kind"] = json!(kind.label());
    // A line from before callers were recorded is the computer's own.
    if out.get("by").is_none_or(Value::is_null) {
        out["by"] = json!("local");
    }
    Some(out)
}

/// The bot a line names, when it names one: `setTeamRole`/`setTeamRoles` keep it first, cards and
/// handoffs keep an owner or a target.
fn names_bot(line: &Value, bot: &str) -> bool {
    let detail = line["detail"].as_str().unwrap_or_default();
    detail.split_whitespace().any(|part| {
        part.split(',').any(|part| part == bot)
            || part.strip_prefix("owner ").is_some_and(|owner| owner == bot)
            || part.split_once(':').is_some_and(|(actor, _)| actor == bot)
    })
}

/// The team's recent lines, newest first, narrowed by `kind`, `botId`, `by` and a `since` instant.
pub fn list(hub: &Hub, b: &Value) -> Value {
    let kind = b["kind"].as_str().and_then(Kind::parse);
    let bot = b["botId"].as_str().filter(|bot| !bot.is_empty());
    let by = b["by"].as_str().filter(|by| !by.is_empty());
    let since = b["since"].as_i64().filter(|since| *since > 0);
    let limit =
        b["limit"].as_u64().map_or(DEFAULT_LIMIT, |n| usize::try_from(n).unwrap_or(DEFAULT_LIMIT)).clamp(1, MAX_LIMIT);
    let mut lines: Vec<Value> = crate::audit::lines(hub)
        .iter()
        .filter_map(row)
        .filter(|line| kind.is_none_or(|kind| line["kind"] == kind.label()))
        .filter(|line| bot.is_none_or(|bot| names_bot(line, bot)))
        .filter(|line| by.is_none_or(|by| line["by"] == by))
        .filter(|line| since.is_none_or(|since| line["at"].as_i64().is_some_and(|at| at >= since)))
        .collect();
    lines.reverse();
    let total = lines.len();
    lines.truncate(limit);
    let kinds: Vec<Value> = [Kind::Roles, Kind::Cards, Kind::Handoffs, Kind::Interventions]
        .into_iter()
        .map(|kind| (kind, count(hub, kind)))
        .filter(|(_, n)| *n > 0)
        .map(|(kind, n)| json!({"id": kind.label(), "count": n}))
        .collect();
    json!({"lines": lines, "total": total, "kinds": kinds})
}

/// How many lines of one kind the log holds, so a filter can show a count.
fn count(hub: &Hub, kind: Kind) -> usize {
    crate::audit::lines(hub).iter().filter_map(row).filter(|line| line["kind"] == kind.label()).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;
    use std::path::Path;

    fn hub() -> std::sync::Arc<Hub> {
        let dir = std::env::temp_dir().join(format!("codync-team-audit-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(Path::new(":memory:")).unwrap();
        let identity = crate::remote::identity::Identity::load_or_create(&dir).unwrap();
        Hub::new(store, "h".into(), identity, "t".into(), 0)
    }

    fn line(hub: &Hub, action: &str, detail: &str, by: &str) {
        let mut body = crate::audit::lines(hub);
        body.push(json!({"at": crate::store::now_ms(), "action": action, "detail": detail, "by": by}));
        hub.store.kv_set("audit.log", &serde_json::to_string(&body).unwrap()).unwrap();
    }

    #[test]
    fn each_kind_keeps_its_own_lines() {
        assert!(Kind::Roles.keeps(ROLE_CHANGED) && Kind::Roles.keeps(ROLES_CHANGED));
        assert!(Kind::Cards.keeps(CARD_ADDED) && Kind::Cards.keeps(CARD_CHANGED));
        assert!(Kind::Handoffs.keeps(HANDED_OFF) && Kind::Handoffs.keeps(HANDOFF_CLOSED));
        assert!(Kind::Interventions.keeps(INTERVENED));
        assert!(!Kind::Roles.keeps(CARD_ADDED));
        assert_eq!(Kind::parse("tasks"), Some(Kind::Cards));
        assert_eq!(Kind::parse("nope"), None);
    }

    #[test]
    fn the_view_narrows_by_kind_bot_and_who_did_it() {
        let hub = hub();
        line(&hub, ROLE_CHANGED, "builder phone reader", "phone");
        line(&hub, CARD_ADDED, "builder todo", "local");
        line(&hub, HANDED_OFF, "builder → reviewer", "local");
        line(&hub, ROLES_CHANGED, "builder phone:editor,tablet:reader", "local");
        line(&hub, "A device paired", "phone", "local");

        let all = list(&hub, &json!({}));
        let lines = all["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 4, "a security line that isn't the team's is left out");
        assert_eq!(lines[0]["action"], ROLES_CHANGED, "newest first");
        assert_eq!(all["total"], 4);

        let roles = list(&hub, &json!({"kind": "roles"}));
        assert_eq!(roles["lines"].as_array().unwrap().len(), 2);

        let by_phone = list(&hub, &json!({"by": "phone"}));
        assert_eq!(by_phone["lines"].as_array().unwrap().len(), 1);

        let builder = list(&hub, &json!({"botId": "builder"}));
        assert_eq!(builder["lines"].as_array().unwrap().len(), 4);
        let reviewer = list(&hub, &json!({"botId": "reviewer"}));
        assert_eq!(reviewer["lines"].as_array().unwrap().len(), 1, "the handoff's target counts too");
        assert_eq!(reviewer["lines"][0]["action"], HANDED_OFF);
    }

    #[test]
    fn a_line_from_before_callers_reads_as_the_computer() {
        let hub = hub();
        let mut body = crate::audit::lines(&hub);
        body.push(json!({"at": crate::store::now_ms(), "action": ROLE_CHANGED, "detail": "builder phone reader"}));
        hub.store.kv_set("audit.log", &serde_json::to_string(&body).unwrap()).unwrap();
        let lines = list(&hub, &json!({}));
        assert_eq!(lines["lines"][0]["by"], "local");
    }
}
