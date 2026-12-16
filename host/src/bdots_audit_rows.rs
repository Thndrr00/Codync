#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/audit.ts` (Apache 2.0): an audit row read as the apps draw it.
//!
//! The actions the apps know by name (a tool call; whoever runs the server reading content, answering support and
//! disclosing a review), the shortcuts over the list ("all", "problems", "waiting", "people") and what each asks the
//! server (an agent's id asks what it did and what people applied from its cards). A text kept only when it says
//! something. What the tool said when a call didn't go through. What the row is about (its title, else its name, label,
//! subject or email); where it happened ("#geral", a private conversation); the routine behind it; and who is behind it
//! (a person by name, a routine, or nobody watching). How it ended, as each app draws it (a call's outcome, a waiting call
//! saying what became of its approval or the secret it asked for; an approval's decision) with its mark and the key of its
//! words. The heading a reason gets in the panel. A change's details worth showing (never an id, never the call's own
//! fields; nothing of a disclosure). A kept value as text, a nested one as JSON.
//!
//! Only `botInsights` uses this.

use serde_json::{Value, json};

/// A tool call.
pub const TOOL_CALL: &str = "tool.call";

/// Whoever runs the server read one piece of what the workspace wrote.
pub const OPERATOR_READ: &str = "operator.content_read";

/// Whoever runs the server answered a member's support request.
pub const OPERATOR_REPLIED: &str = "operator.support_replied";

/// Whoever runs the server tells the workspace it read content to investigate suspected abuse.
pub const OPERATOR_DISCLOSED: &str = "operator.content_review_disclosed";

/// A value the audit kept hidden (a secret-looking field's).
pub const AUDIT_HIDDEN: &str = "***";

/// The shortcuts over the list: one view at a time.
pub const AUDIT_SHOWS: &[&str] = &["all", "problems", "waiting", "people"];

/// How it ended, with the mark beside its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AuditOutcome {
    pub mood: &'static str,
    pub mark: &'static str,
    pub key: &'static str,
}

/// A channel an audit row happened in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuditChannel {
    pub kind: String,
    pub name: String,
}

/// The approval a call waited for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuditApproval {
    pub status: String,
    pub decided_by: Option<String>,
}

/// The secret a call asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AuditSecret {
    pub status: String,
}

/// An audit row, as its sentence and its panel read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AuditRow {
    pub action: String,
    pub target_id: Option<String>,
    pub outcome: Option<String>,
    pub details: Value,
    pub channel: Option<AuditChannel>,
    pub on_behalf_of: Option<String>,
    pub approval: Option<AuditApproval>,
    pub secret: Option<AuditSecret>,
}

/// Who is behind a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Behind {
    Person(String),
    Routine(Option<String>),
    Unattended,
}

/// What a shortcut and the agent filter ask the server.
pub fn audit_query_of(show: &str, agent_id: Option<&str>) -> Value {
    let mut query = serde_json::Map::new();
    if let Some(agent_id) = agent_id.filter(|id| !id.is_empty()) {
        query.insert("via".to_owned(), Value::String(agent_id.to_owned()));
    }
    match show {
        "problems" => {
            query.insert("outcome".to_owned(), json!(["refused", "failed"]));
        }
        "waiting" => {
            query.insert("waiting".to_owned(), Value::Bool(true));
        }
        "people" => {
            query.insert("actorType".to_owned(), Value::String("person".to_owned()));
            query.insert("kind".to_owned(), Value::String("change".to_owned()));
        }
        _ => {}
    }
    Value::Object(query)
}

/// A text kept only when it says something.
pub fn audit_str(value: Option<&Value>) -> Option<String> {
    value.and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
}

/// Whoever runs the server asked or answered this one.
pub fn is_operator(row: &AuditRow) -> bool {
    row.action == OPERATOR_READ || row.action == OPERATOR_REPLIED
}

/// A call that didn't go through: refused (by the gateway, a rule, a person) or failed.
fn not_through(row: &AuditRow) -> bool {
    row.action == TOOL_CALL && matches!(row.outcome.as_deref(), Some("refused") | Some("failed"))
}

/// What a call or a change didn't go through with, in the tool's own words.
pub fn audit_tool_said(row: &AuditRow) -> Option<String> {
    if not_through(row) { audit_str(row.details.get("reason")) } else { None }
}

/// What the row is about in its own words: its title, else its name, label, subject or email.
pub fn audit_hint(row: &AuditRow) -> Option<String> {
    ["title", "name", "label", "subject", "email"].iter().find_map(|key| audit_str(row.details.get(*key)))
}

/// Where it happened: "#geral", or a private conversation.
pub fn audit_where(row: &AuditRow) -> Option<String> {
    let channel = row.channel.as_ref()?;
    if channel.kind == "dm" { Some("dm".to_owned()) } else { Some(format!("#{}", channel.name)) }
}

/// The routine behind a call, by name.
pub fn audit_routine(row: &AuditRow) -> Option<String> {
    audit_str(row.details.get("routine").and_then(|routine| routine.get("name")))
}

/// Who is behind a call: a person by name, a routine, or nobody watching.
pub fn audit_behind(row: &AuditRow) -> Option<Behind> {
    match audit_str(row.details.get("behind")).as_deref() {
        Some("person") => Some(Behind::Person(row.on_behalf_of.clone().unwrap_or_default())),
        Some("routine") => Some(Behind::Routine(audit_routine(row))),
        Some("unattended") => Some(Behind::Unattended),
        _ => None,
    }
}

fn outcome(mood: &'static str, mark: &'static str, key: &'static str) -> AuditOutcome {
    AuditOutcome { mood, mark, key }
}

/// How it ended: a call's outcome (a waiting call says what became of its approval or of the secret it asked for); an
/// approval's decision. None for the rest.
pub fn audit_outcome(row: &AuditRow) -> Option<AuditOutcome> {
    if row.action == TOOL_CALL {
        let outcome_name = row.outcome.as_deref()?;
        if outcome_name == "pending" {
            if let Some(approval) = row.approval.as_ref().filter(|approval| approval.status != "pending") {
                return Some(match approval.status.as_str() {
                    "approved" => outcome("neutral", "check", "audit.outcome.approved"),
                    "refused" => outcome("refused", "block", "audit.outcome.refusedByPerson"),
                    "expired" => outcome("neutral", "clock", "audit.outcome.expired"),
                    _ => outcome("neutral", "stop", "audit.outcome.canceled"),
                });
            }
            if let Some(secret) = row.secret.as_ref().filter(|secret| secret.status != "pending") {
                return Some(match secret.status.as_str() {
                    "delivered" => outcome("neutral", "check", "audit.outcome.delivered"),
                    "declined" => outcome("refused", "block", "audit.outcome.declined"),
                    "expired" => outcome("neutral", "clock", "audit.outcome.expired"),
                    _ => outcome("neutral", "stop", "audit.outcome.canceled"),
                });
            }
        }
        return Some(match outcome_name {
            "done" => outcome("done", "check", "audit.outcome.done"),
            "failed" => outcome("failed", "alert", "audit.outcome.failed"),
            "refused" => outcome("refused", "block", "audit.outcome.refused"),
            "pending" => {
                if row.secret.is_some() {
                    outcome("waiting", "waiting", "audit.outcome.pendingSecret")
                } else {
                    outcome("waiting", "waiting", "audit.outcome.pending")
                }
            }
            _ => return None,
        });
    }
    match row.action.as_str() {
        "approval.approved" => Some(outcome("neutral", "check", "audit.outcome.approved")),
        "approval.refused" => Some(outcome("neutral", "block", "audit.outcome.refusedByPerson")),
        "approval.expired" => Some(outcome("neutral", "clock", "audit.outcome.expired")),
        _ => None,
    }
}

/// Which heading the reason gets in the panel.
pub fn audit_reason_key(row: &AuditRow) -> &'static str {
    match row.outcome.as_deref() {
        Some("refused") => "refused",
        Some("failed") => "failed",
        Some("pending") => "pending",
        _ => "other",
    }
}

const HIDDEN_DETAILS: &[&str] = &["kind", "behind", "input", "reason", "refusal", "routine", "cloud"];

fn is_an_id(key: &str) -> bool {
    key == "id"
        || key == "ids"
        || key.ends_with("Id")
        || key.ends_with("Ids")
        || key.ends_with("_id")
        || key.ends_with("_ids")
}

/// A change's details worth showing: never an id, nor the call's own fields; none of a disclosure.
pub fn audit_detail_entries(details: &Value, action: Option<&str>) -> Vec<(String, Value)> {
    if action == Some(OPERATOR_DISCLOSED) {
        return Vec::new();
    }
    let Some(object) = details.as_object() else { return Vec::new() };
    object
        .iter()
        .filter(|(key, value)| {
            !HIDDEN_DETAILS.contains(&key.as_str()) && !is_an_id(key) && !value.is_null() && value.as_str() != Some("")
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

/// A kept value as text (a nested one as JSON).
pub fn audit_value_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn behind_json(behind: &Behind) -> Value {
    match behind {
        Behind::Person(name) => json!({ "kind": "person", "name": name }),
        Behind::Routine(name) => json!({ "kind": "routine", "name": name }),
        Behind::Unattended => json!({ "kind": "unattended" }),
    }
}

fn outcome_json(outcome: &AuditOutcome) -> Value {
    json!({ "mood": outcome.mood, "mark": outcome.mark, "key": outcome.key })
}

/// The state the card reads.
pub fn view() -> Value {
    let call = AuditRow {
        action: TOOL_CALL.to_owned(),
        target_id: Some("slack_send_message".to_owned()),
        outcome: Some("refused".to_owned()),
        details: json!({
            "title": "Send message",
            "reason": "the channel is archived",
            "behind": "routine",
            "routine": { "name": "Resumo" },
            "connector": "Slack",
            "connectionId": "c1",
            "channel": "general",
            "empty": "",
            "count": 3
        }),
        channel: Some(AuditChannel { kind: "channel".to_owned(), name: "geral".to_owned() }),
        ..AuditRow::default()
    };
    let pending = AuditRow {
        action: TOOL_CALL.to_owned(),
        outcome: Some("pending".to_owned()),
        approval: Some(AuditApproval { status: "approved".to_owned(), decided_by: Some("Ana".to_owned()) }),
        details: json!({ "title": "Run code", "behind": "person" }),
        on_behalf_of: Some("Ana".to_owned()),
        channel: Some(AuditChannel { kind: "dm".to_owned(), name: "ada".to_owned() }),
        ..AuditRow::default()
    };
    let decided =
        AuditRow { action: "approval.refused".to_owned(), outcome: Some("refused".to_owned()), ..AuditRow::default() };
    let disclosure = AuditRow {
        action: OPERATOR_DISCLOSED.to_owned(),
        details: json!({ "count": 3, "days": ["2026-12-01"], "reason": "review" }),
        ..AuditRow::default()
    };
    let quiet =
        AuditRow { action: "member.joined".to_owned(), details: json!({ "name": "Theo" }), ..AuditRow::default() };
    json!({
        "headline": format!("{} shortcuts · {} actions", AUDIT_SHOWS.len(), 4),
        "tone": "accent",
        "icon": "list.bullet.rectangle.portrait",
        "actions": { "tool": TOOL_CALL, "read": OPERATOR_READ, "replied": OPERATOR_REPLIED, "disclosed": OPERATOR_DISCLOSED },
        "shows": AUDIT_SHOWS,
        "hidden": AUDIT_HIDDEN,
        "queries": {
            "all": audit_query_of("all", None),
            "agent": audit_query_of("all", Some("a1")),
            "problems": audit_query_of("problems", Some("a1")),
            "waiting": audit_query_of("waiting", None),
            "people": audit_query_of("people", None),
        },
        "row": {
            "operator": is_operator(&call),
            "disclosed": is_operator(&disclosure),
            "said": audit_tool_said(&call),
            "quietSaid": audit_tool_said(&quiet),
            "hint": audit_hint(&call),
            "where": audit_where(&call),
            "dm": audit_where(&pending),
            "routine": audit_routine(&call),
        },
        "behind": {
            "routine": audit_behind(&call).as_ref().map(behind_json),
            "person": audit_behind(&pending).as_ref().map(behind_json),
            "none": audit_behind(&quiet),
        },
        "outcomes": {
            "refused": audit_outcome(&call).map(|outcome| outcome_json(&outcome)),
            "approved": audit_outcome(&pending).map(|outcome| outcome_json(&outcome)),
            "decided": audit_outcome(&decided).map(|outcome| outcome_json(&outcome)),
            "none": audit_outcome(&quiet),
            "reason": audit_reason_key(&call),
            "reasonOther": audit_reason_key(&quiet),
        },
        "details": {
            "call": audit_detail_entries(&call.details, Some(TOOL_CALL)),
            "disclosure": audit_detail_entries(&disclosure.details, Some(OPERATOR_DISCLOSED)),
            "values": { "text": audit_value_text(&json!("Ana")), "number": audit_value_text(&json!(3)), "list": audit_value_text(&json!([1, 2])) },
        },
        "line": format!("{} · {}", audit_reason_key(&call), audit_reason_key(&pending)),
        "summary": [
            { "key": "shows", "value": AUDIT_SHOWS.len().to_string() },
            { "key": "hint", "value": audit_hint(&call).map_or(String::new(), |hint| hint) },
            { "key": "outcome", "value": audit_outcome(&call).map_or("", |outcome| outcome.mood).to_owned() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(action: &str, details: Value) -> AuditRow {
        AuditRow { action: action.to_owned(), details, ..AuditRow::default() }
    }

    #[test]
    fn the_queries_and_the_texts() {
        // what each shortcut asks the server
        assert_eq!(audit_query_of("all", None), json!({}));
        assert_eq!(audit_query_of("all", Some("a1")), json!({ "via": "a1" }));
        assert_eq!(audit_query_of("problems", Some("a1")), json!({ "via": "a1", "outcome": ["refused", "failed"] }));
        assert_eq!(audit_query_of("waiting", None), json!({ "waiting": true }));
        assert_eq!(audit_query_of("people", None), json!({ "actorType": "person", "kind": "change" }));
        assert_eq!(audit_query_of("all", Some("")), json!({}));
        // a text kept only when it says something
        assert_eq!(audit_str(Some(&json!("  Ana  "))).as_deref(), Some("Ana"));
        assert_eq!(audit_str(Some(&json!("   "))), None);
        assert_eq!(audit_str(Some(&json!(3))), None);
        assert_eq!(audit_str(None), None);
        // a call's own failure, and what it was about
        let call = AuditRow {
            action: TOOL_CALL.to_owned(),
            outcome: Some("refused".to_owned()),
            details: json!({ "title": "Send message", "reason": "archived", "name": "other", "routine": { "name": "Resumo" } }),
            channel: Some(AuditChannel { kind: "channel".to_owned(), name: "geral".to_owned() }),
            ..AuditRow::default()
        };
        assert!(is_operator(&call));
        assert!(is_operator(&row(OPERATOR_READ, json!({}))));
        assert!(!is_operator(&row("member.joined", json!({}))));
        assert_eq!(audit_tool_said(&call).as_deref(), Some("archived"));
        assert_eq!(audit_tool_said(&row(TOOL_CALL, json!({ "reason": "x" }))), None);
        assert_eq!(audit_hint(&call).as_deref(), Some("Send message"));
        assert_eq!(audit_hint(&row("member.joined", json!({ "name": "Theo" }))).as_deref(), Some("Theo"));
        assert_eq!(audit_hint(&row("member.joined", json!({}))), None);
        assert_eq!(audit_where(&call).as_deref(), Some("#geral"));
        let dm = AuditRow {
            channel: Some(AuditChannel { kind: "dm".to_owned(), name: "ada".to_owned() }),
            ..AuditRow::default()
        };
        assert_eq!(audit_where(&dm).as_deref(), Some("dm"));
        assert_eq!(audit_where(&AuditRow::default()), None);
        assert_eq!(audit_routine(&call).as_deref(), Some("Resumo"));
        assert_eq!(audit_routine(&row("member.joined", json!({}))), None);
        // who is behind it
        let person = AuditRow { on_behalf_of: Some("Ana".to_owned()), ..call.clone() };
        assert_eq!(audit_behind(&person), Some(Behind::Person("Ana".to_owned())));
        let routine = row(TOOL_CALL, json!({ "behind": "routine", "routine": { "name": "Resumo" } }));
        assert_eq!(audit_behind(&routine), Some(Behind::Routine(Some("Resumo".to_owned()))));
        assert_eq!(audit_behind(&row(TOOL_CALL, json!({ "behind": "unattended" }))), Some(Behind::Unattended));
        assert_eq!(audit_behind(&row(TOOL_CALL, json!({}))), None);
    }

    #[test]
    fn the_outcomes() {
        // a waiting call says what became of its approval
        let approved = AuditRow {
            action: TOOL_CALL.to_owned(),
            outcome: Some("pending".to_owned()),
            approval: Some(AuditApproval { status: "approved".to_owned(), ..AuditApproval::default() }),
            ..AuditRow::default()
        };
        assert_eq!(
            audit_outcome(&approved),
            Some(AuditOutcome { mood: "neutral", mark: "check", key: "audit.outcome.approved" })
        );
        let refused = AuditRow {
            approval: Some(AuditApproval { status: "refused".to_owned(), ..AuditApproval::default() }),
            ..approved.clone()
        };
        assert_eq!(audit_outcome(&refused).map(|outcome| outcome.mark), Some("block"));
        // or of the secret it asked for
        let delivered = AuditRow {
            action: TOOL_CALL.to_owned(),
            outcome: Some("pending".to_owned()),
            secret: Some(AuditSecret { status: "delivered".to_owned() }),
            ..AuditRow::default()
        };
        assert_eq!(audit_outcome(&delivered).map(|outcome| outcome.key), Some("audit.outcome.delivered"));
        let declined = AuditRow { secret: Some(AuditSecret { status: "declined".to_owned() }), ..delivered.clone() };
        assert_eq!(audit_outcome(&declined).map(|outcome| outcome.mood), Some("refused"));
        let waiting = AuditRow { secret: Some(AuditSecret { status: "pending".to_owned() }), ..delivered.clone() };
        assert_eq!(audit_outcome(&waiting).map(|outcome| outcome.key), Some("audit.outcome.pendingSecret"));
        // a call's own outcome
        let done = AuditRow { action: TOOL_CALL.to_owned(), outcome: Some("done".to_owned()), ..AuditRow::default() };
        assert_eq!(audit_outcome(&done), Some(AuditOutcome { mood: "done", mark: "check", key: "audit.outcome.done" }));
        let failed =
            AuditRow { action: TOOL_CALL.to_owned(), outcome: Some("failed".to_owned()), ..AuditRow::default() };
        assert_eq!(audit_outcome(&failed).map(|outcome| outcome.mark), Some("alert"));
        let pending =
            AuditRow { action: TOOL_CALL.to_owned(), outcome: Some("pending".to_owned()), ..AuditRow::default() };
        assert_eq!(audit_outcome(&pending).map(|outcome| outcome.mood), Some("waiting"));
        assert_eq!(audit_outcome(&row(TOOL_CALL, json!({}))), None);
        // an approval's decision
        let approved_action = row("approval.approved", json!({}));
        assert_eq!(audit_outcome(&approved_action).map(|outcome| outcome.key), Some("audit.outcome.approved"));
        assert_eq!(audit_outcome(&row("approval.expired", json!({}))).map(|outcome| outcome.mark), Some("clock"));
        assert_eq!(audit_outcome(&row("member.joined", json!({}))), None);
        // the heading a reason gets
        assert_eq!(audit_reason_key(&row(TOOL_CALL, json!({}))), "other");
        let refused_row = AuditRow { outcome: Some("refused".to_owned()), ..AuditRow::default() };
        assert_eq!(audit_reason_key(&refused_row), "refused");
        assert_eq!(
            audit_reason_key(&AuditRow { outcome: Some("pending".to_owned()), ..AuditRow::default() }),
            "pending"
        );
    }

    #[test]
    fn the_details() {
        let details = json!({
            "name": "Ada",
            "agentId": "a1",
            "connectionId": "c1",
            "role_ids": ["r1"],
            "ids": ["x"],
            "empty": "",
            "nothing": null,
            "kind": "change",
            "routine": { "name": "Resumo" },
            "role": "owner",
            "count": 3
        });
        let entries = audit_detail_entries(&details, Some("member.role_changed"));
        assert_eq!(entries.iter().map(|(key, _)| key.as_str()).collect::<Vec<_>>(), ["name", "role", "count"]);
        assert!(audit_detail_entries(&details, Some(OPERATOR_DISCLOSED)).is_empty());
        assert!(audit_detail_entries(&json!([1]), None).is_empty());
        // a kept value as text, a nested one as JSON
        assert_eq!(audit_value_text(&json!("Ana")), "Ana");
        assert_eq!(audit_value_text(&json!(3)), "3");
        assert_eq!(audit_value_text(&json!([1, 2])), "[1,2]");
        assert_eq!(audit_value_text(&json!({ "a": true })), "{\"a\":true}");
        assert_eq!(is_an_id("agentIds"), true);
        assert_eq!(is_an_id("role_ids"), true);
        assert_eq!(is_an_id("role"), false);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["actions"]["tool"], "tool.call");
        assert_eq!(state["shows"].as_array().unwrap().len(), 4);
        assert_eq!(state["hidden"], "***");
        assert_eq!(state["queries"]["problems"], json!({ "via": "a1", "outcome": ["refused", "failed"] }));
        assert_eq!(state["queries"]["people"]["actorType"], "person");
        assert_eq!(state["row"]["operator"], true);
        assert_eq!(state["row"]["said"], "the channel is archived");
        assert_eq!(state["row"]["quietSaid"], null);
        assert_eq!(state["row"]["where"], "#geral");
        assert_eq!(state["row"]["dm"], "dm");
        assert_eq!(state["behind"]["routine"]["kind"], "routine");
        assert_eq!(state["behind"]["person"]["name"], "Ana");
        assert_eq!(state["behind"]["none"], null);
        assert_eq!(state["outcomes"]["refused"]["mood"], "refused");
        assert_eq!(state["outcomes"]["approved"]["key"], "audit.outcome.approved");
        assert_eq!(state["outcomes"]["none"], null);
        assert_eq!(state["outcomes"]["reason"], "refused");
        assert_eq!(state["details"]["call"].as_array().unwrap().len(), 3);
        assert_eq!(state["details"]["disclosure"], json!([]));
        assert_eq!(state["details"]["values"]["list"], "[1,2]");
        assert_eq!(state["summary"][2]["key"], "outcome");
    }
}
