#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/approval-words.ts` (Apache 2.0): an approval's own details.
//!
//! Whether a request only looks (a read scope, or a tool whose name starts with a reading verb); a connector's call
//! that sends or answers a message, read as the message it is (subject, text, recipients, a reply) and to whom it goes;
//! its values in words, label and value, one level into objects, without ids a person can't read and, on a card, without
//! a message's subject, recipients and text. A routine's own action that lets its commands use a Vault key, and its own
//! actions split into connected apps and keys. Who answers for a request; who it waits for, and who a shared card's
//! requests wait for; the keys that let someone decide one (turning on access for good needs the agent's page keys too);
//! whether the person whose request it is decides it too; and how a decided one ended, as the key of its words ("Approved
//! by you", "Refused by Ana, covering Theo", "Expired").
//!
//! Only `botInsights` uses this. `bdots_tool_labels` humanizes a key, `bdots_markdown` recognises an id.

use serde_json::{Value, json};

/// A reading verb: a tool whose name starts with one only looks.
pub const READ_VERBS: &[&str] = &[
    "get", "list", "search", "read", "describe", "query", "check", "estimate", "fetch", "find", "view", "show",
    "count", "preview", "lookup",
];

/// Where a connector's send or reply call carries the message's text.
pub const BODY_KEYS: &[&str] = &["text", "body", "html", "message", "content"];

/// A connector's call that sends or answers a message.
pub const LETTER_VERBS: &[&str] = &["send", "reply", "forward", "draft"];

/// A routine's own action that lets its commands use a Vault key (`vault:NAME`).
pub const VAULT_ACTION_PREFIX: &str = "vault:";

/// Who an approval asked (a `request_approval`, ADR 0126).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Approvers {
    pub label: Option<String>,
    pub requester_decides: bool,
    pub requested_by_user_id: Option<String>,
}

/// A request to approve an agent's action, as its words read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Approval {
    pub tool: String,
    pub scope: String,
    pub params: Value,
    pub connector: Option<String>,
    pub email: bool,
    pub approvers: Option<Approvers>,
    pub owner_user_id: Option<String>,
    pub owner_role_id: Option<String>,
    pub status: String,
    pub decided_by_user_id: Option<String>,
    pub decided_for_user_id: Option<String>,
    pub superseded_by_id: Option<String>,
}

/// A connector's message, so its card reads as the message.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Letter {
    pub subject: String,
    pub body: String,
    pub to: String,
    pub reply: bool,
}

/// Who answers for a request: a person or a role.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Owner {
    pub user_id: Option<String>,
    pub role_id: Option<String>,
}

/// A routine's own actions, split.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnActions {
    pub apps: Vec<String>,
    pub keys: Vec<String>,
}

fn object_of(params: &Value) -> Option<&serde_json::Map<String, Value>> {
    params.as_object()
}

/// A connector tool that runs another one by name (`{ name, arguments }`): that tool's name.
fn inner_tool(approval: &Approval) -> Option<String> {
    if approval.connector.is_none() {
        return None;
    }
    let name = approval.params.get("name")?.as_str()?;
    let valid = name.chars().next().is_some_and(|ch| ch.is_ascii_alphabetic())
        && name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
    let segments = name.split('_').filter(|segment| !segment.is_empty()).count();
    if valid && segments >= 2 { Some(name.to_owned()) } else { None }
}

/// It only looks: asked under a read scope, or one of its tool's name's words is a reading verb.
pub fn approval_reads_only(approval: &Approval) -> bool {
    if approval.scope.ends_with(":read") {
        return true;
    }
    let name = inner_tool(approval).unwrap_or_else(|| approval.tool.clone());
    name.split('_').any(|segment| READ_VERBS.contains(&segment.to_lowercase().as_str()))
}

fn plain_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.trim().to_owned()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn strip_tags(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut inside = false;
    for ch in text.chars() {
        match ch {
            '<' => inside = true,
            '>' => {
                inside = false;
                out.push(' ');
            }
            _ if !inside => out.push(ch),
            _ => {}
        }
    }
    out
}

fn collapse(text: &str) -> String {
    text.split(|ch| ch == ' ' || ch == '\t')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_owned()
}

/// A connector's call that sends or answers a message: its subject and text, so its card reads as the message.
pub fn approval_letter(approval: &Approval) -> Option<Letter> {
    if approval.email || approval.connector.is_none() {
        return None;
    }
    let name = inner_tool(approval).unwrap_or_else(|| approval.tool.clone());
    let lower = name.to_lowercase();
    let is_letter = lower.split('_').any(|segment| LETTER_VERBS.contains(&segment));
    if !is_letter {
        return None;
    }
    let params = approval.params.get("arguments").filter(|arguments| arguments.is_object()).unwrap_or(&approval.params);
    let key = BODY_KEYS
        .iter()
        .find(|key| params.get(**key).and_then(Value::as_str).is_some_and(|text| !text.trim().is_empty()))?;
    let text = params.get(*key).and_then(Value::as_str).unwrap_or("").trim();
    let body = if *key == "html" { collapse(&strip_tags(text)) } else { collapse(text) };
    let to = match params.get("to") {
        Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "),
        Some(value) => plain_text(value).unwrap_or_default(),
        None => String::new(),
    };
    Some(Letter {
        subject: params.get("subject").and_then(Value::as_str).unwrap_or("").trim().to_owned(),
        body,
        to,
        reply: lower.contains("reply"),
    })
}

/// Who a connector's message goes to, as the key of its words; "" when the letter says nothing.
pub fn approval_letter_to_key(letter: &Letter) -> &'static str {
    if !letter.to.is_empty() {
        "approval.email.toList"
    } else if letter.reply {
        "approval.email.toSender"
    } else {
        ""
    }
}

/// Its values in words, label and value, one level into objects, without the inner tool's name.
pub fn approval_values(approval: &Approval, max: usize, long: bool) -> Vec<(String, String)> {
    if approval.email {
        return Vec::new();
    }
    let inner = inner_tool(approval);
    let skip = inner.as_ref().map(|_| "name");
    let letter = if long { None } else { approval_letter(approval) };
    fn walk(
        object: &serde_json::Map<String, Value>,
        top: bool,
        skip: Option<&str>,
        letter: bool,
        long: bool,
        out: &mut Vec<(String, String)>,
    ) {
        for (key, value) in object {
            if top && skip == Some(key.as_str()) {
                continue;
            }
            if letter && (key == "subject" || key == "to" || BODY_KEYS.contains(&key.as_str())) {
                continue;
            }
            if let Some(text) = plain_text(value) {
                if !text.is_empty() && (long || (text.chars().count() <= 60 && !crate::bdots_markdown::is_uuid(&text)))
                {
                    out.push((crate::bdots_tool_labels::humanize(key), text));
                }
            } else if let Some(list) = value.as_array().filter(|list| !list.is_empty()) {
                let texts: Option<Vec<String>> = list.iter().map(plain_text).collect();
                if let Some(texts) = texts {
                    let text = texts.join(", ");
                    let shown = if long || text.chars().count() <= 60 {
                        text
                    } else {
                        format!("{}…", text.chars().take(59).collect::<String>())
                    };
                    out.push((crate::bdots_tool_labels::humanize(key), shown));
                }
            } else if top {
                if let Some(nested) = value.as_object() {
                    walk(nested, false, skip, letter, long, out);
                }
            }
        }
    }
    let mut out: Vec<(String, String)> = Vec::new();
    let Some(object) = object_of(&approval.params) else { return out };
    walk(object, true, skip, letter.is_some(), long, &mut out);
    out.truncate(max);
    out
}

/// The Vault key of a routine's own action, or none for a connected app's action.
pub fn routine_vault_key(action: &str) -> Option<String> {
    let key = action.strip_prefix(VAULT_ACTION_PREFIX).unwrap_or("");
    if action.starts_with(VAULT_ACTION_PREFIX) && !key.is_empty() { Some(key.to_owned()) } else { None }
}

/// A routine's own actions split: what it does in connected apps, and the Vault keys its commands may use.
pub fn split_own_actions(own: &[String]) -> OwnActions {
    let mut apps = Vec::new();
    let mut keys = Vec::new();
    for action in own {
        match routine_vault_key(action) {
            Some(key) => keys.push(key),
            None => apps.push(action.clone()),
        }
    }
    OwnActions { apps, keys }
}

/// Who answers for a request: the owner it was made with, else its agent's now.
pub fn approval_owner_of(approval: &Approval, agent: Option<&Owner>) -> Owner {
    if approval.owner_user_id.is_some() || approval.owner_role_id.is_some() {
        Owner { user_id: approval.owner_user_id.clone(), role_id: approval.owner_role_id.clone() }
    } else {
        agent.cloned().unwrap_or_default()
    }
}

/// Who an approval waits for, by name: the people it asked, else the agent's owner.
pub fn approval_waits_for(approval: &Approval, owner_name: Option<&str>) -> Option<String> {
    approval
        .approvers
        .as_ref()
        .and_then(|approvers| approvers.label.clone())
        .filter(|label| !label.is_empty())
        .or_else(|| owner_name.filter(|name| !name.is_empty()).map(str::to_owned))
}

/// Who a shared card's requests wait for: every distinct name of the waiting ones (all of them once none waits).
pub fn approval_group_waits_for(items: &[Approval], owner_name: Option<&str>) -> Option<String> {
    let waiting: Vec<&Approval> = items.iter().filter(|approval| approval.status == "pending").collect();
    let source = if waiting.is_empty() { items.iter().collect::<Vec<_>>() } else { waiting };
    let mut names: Vec<String> = Vec::new();
    for approval in source {
        if let Some(name) = approval_waits_for(approval, owner_name) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    if names.is_empty() { None } else { Some(names.join(", ")) }
}

/// The keys that let someone decide any approval of its kind, as the server's own.
pub fn approval_deciding_keys(approval: &Approval) -> Vec<&'static str> {
    if approval.tool != "request_permission" {
        return vec!["approve_actions"];
    }
    let permission = approval.params.get("permission").and_then(Value::as_str);
    if permission.is_some_and(|permission| permission.starts_with("browser-profile:")) {
        vec!["manage_agents", "manage_connectors"]
    } else {
        vec!["manage_agents"]
    }
}

/// The line saying the person whose request it is decides it too, while it waits and once they decided it.
pub fn requester_decides(approval: &Approval) -> bool {
    let Some(approvers) = &approval.approvers else { return false };
    if !approvers.requester_decides || approvers.requested_by_user_id.is_none() {
        return false;
    }
    approval.status == "pending" || approval.decided_by_user_id == approvers.requested_by_user_id
}

/// How a decided approval ended, as the key of the line that takes its card's place.
pub fn decision_outcome_key(approval: &Approval, me_id: Option<&str>, names: &[(String, String)]) -> String {
    if approval.status == "canceled" && approval.superseded_by_id.is_some() {
        return "approval.outcomeSuperseded".to_owned();
    }
    if approval.status == "expired" || approval.status == "canceled" {
        return format!("approvals.status.{}", approval.status);
    }
    let approved = approval.status == "approved";
    let verb = if approved { "Approved" } else { "Refused" };
    let by = approval.decided_by_user_id.as_deref();
    let covered = approval.decided_for_user_id.as_deref();
    let name_of = |id: &str| names.iter().find(|(known, _)| known == id).map(|(_, name)| name.clone());
    if let (Some(by), Some(covered)) = (by, covered) {
        return if Some(by) == me_id {
            format!("approval.outcome{verb}ByYouCovering")
        } else if Some(covered) == me_id {
            format!("approval.outcome{verb}CoveringYou")
        } else {
            format!("approval.outcome{verb}Covering")
        };
    }
    if by.is_some_and(|by| Some(by) == me_id) {
        return format!("approval.outcome{verb}ByYou");
    }
    if let Some(by) = by {
        if name_of(by).is_some() {
            return format!("approval.outcome{verb}By");
        }
    }
    format!("approvals.status.{}", if approved { "approved" } else { "refused" })
}

fn owner_json(owner: &Owner) -> Value {
    json!({ "userId": owner.user_id, "roleId": owner.role_id })
}

/// The state the card reads.
pub fn view() -> Value {
    let email = Approval {
        tool: "slack_send_message".to_owned(),
        scope: "slack:messages.write".to_owned(),
        connector: Some("slack".to_owned()),
        params: json!({
            "arguments": {
                "to": ["ana@acme.dev", "theo@acme.dev"],
                "subject": "November",
                "body": "  Hello   there  ",
                "channel": "#team"
            }
        }),
        status: "pending".to_owned(),
        ..Approval::default()
    };
    let letter = approval_letter(&email);
    let values = approval_values(&email, 10, false);
    let long = approval_values(&email, 10, true);
    let read =
        Approval { tool: "github_list_prs".to_owned(), scope: "github:pulls.read".to_owned(), ..Approval::default() };
    let write =
        Approval { tool: "github_merge_pr".to_owned(), scope: "github:pulls.write".to_owned(), ..Approval::default() };
    let owned = Approval { owner_user_id: Some("u1".to_owned()), ..Approval::default() };
    let agent_owner = Owner { user_id: Some("u9".to_owned()), role_id: None };
    let asked = Approval {
        approvers: Some(Approvers { label: Some("Ana, Theo".to_owned()), ..Approvers::default() }),
        ..Approval::default()
    };
    let permission = Approval {
        tool: "request_permission".to_owned(),
        params: json!({ "permission": "browser-profile:acme" }),
        ..Approval::default()
    };
    let decided = Approval {
        status: "approved".to_owned(),
        decided_by_user_id: Some("u2".to_owned()),
        decided_for_user_id: Some("u3".to_owned()),
        ..Approval::default()
    };
    let mine =
        Approval { status: "refused".to_owned(), decided_by_user_id: Some("u1".to_owned()), ..Approval::default() };
    let names = vec![("u2".to_owned(), "Ana".to_owned()), ("u3".to_owned(), "Theo".to_owned())];
    json!({
        "headline": format!("{} verbs · {} values", READ_VERBS.len(), values.len()),
        "tone": "accent",
        "icon": "checkmark.bubble",
        "reads": { "scope": approval_reads_only(&read), "write": approval_reads_only(&write) },
        "letter": letter.as_ref().map(|letter| json!({
            "subject": letter.subject, "body": letter.body, "to": letter.to,
            "reply": letter.reply, "toKey": approval_letter_to_key(letter),
        })),
        "noLetter": approval_letter(&Approval { email: true, ..email.clone() }),
        "values": values.iter().map(|(label, value)| json!([label, value])).collect::<Vec<_>>(),
        "long": long.len(),
        "vault": {
            "key": routine_vault_key("vault:GITHUB_TOKEN"),
            "app": routine_vault_key("github:create_issue"),
            "empty": routine_vault_key("vault:"),
        },
        "split": {
            "apps": split_own_actions(&["github:issue", "vault:A", "vault:B"]).apps,
            "keys": split_own_actions(&["github:issue", "vault:A", "vault:B"]).keys,
        },
        "owner": {
            "own": owner_json(&approval_owner_of(&owned, Some(&agent_owner))),
            "agent": owner_json(&approval_owner_of(&Approval::default(), Some(&agent_owner))),
            "none": owner_json(&approval_owner_of(&Approval::default(), None)),
        },
        "waits": {
            "asked": approval_waits_for(&asked, Some("Engineering")),
            "owner": approval_waits_for(&Approval::default(), Some("Engineering")),
            "group": approval_group_waits_for(&[asked.clone(), Approval::default()], Some("Engineering")),
        },
        "deciding": {
            "plain": approval_deciding_keys(&write),
            "profile": approval_deciding_keys(&permission),
            "permission": approval_deciding_keys(&Approval { tool: "request_permission".to_owned(), ..Approval::default() }),
        },
        "requester": {
            "yes": requester_decides(&Approval {
                approvers: Some(Approvers {
                    requester_decides: true,
                    requested_by_user_id: Some("u2".to_owned()),
                    ..Approvers::default()
                }),
                status: "pending".to_owned(),
                ..Approval::default()
            }),
            "no": requester_decides(&Approval::default()),
        },
        "outcome": {
            "covering": decision_outcome_key(&decided, Some("u1"), &names),
            "mine": decision_outcome_key(&mine, Some("u1"), &names),
            "superseded": decision_outcome_key(&Approval { status: "canceled".to_owned(), superseded_by_id: Some("x".to_owned()), ..Approval::default() }, None, &names),
            "expired": decision_outcome_key(&Approval { status: "expired".to_owned(), ..Approval::default() }, None, &names),
            "plain": decision_outcome_key(&Approval { status: "approved".to_owned(), ..Approval::default() }, None, &names),
        },
        "line": format!("{} · {}", values.len(), long.len()),
        "summary": [
            { "key": "values", "value": values.len().to_string() },
            { "key": "verbs", "value": READ_VERBS.len().to_string() },
            { "key": "letter", "value": letter.is_some().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reads_and_the_letter() {
        // a read scope, or a reading verb
        let read = Approval {
            tool: "github_list_prs".to_owned(),
            scope: "github:pulls.write".to_owned(),
            ..Approval::default()
        };
        assert!(approval_reads_only(&read));
        let scope =
            Approval { tool: "something".to_owned(), scope: "github:pulls.read".to_owned(), ..Approval::default() };
        assert!(approval_reads_only(&scope));
        let write = Approval {
            tool: "github_merge_pr".to_owned(),
            scope: "github:pulls.write".to_owned(),
            ..Approval::default()
        };
        assert!(!approval_reads_only(&write));
        // a connector's message: its subject, text and recipients
        let mail = Approval {
            tool: "slack_send_message".to_owned(),
            connector: Some("slack".to_owned()),
            params: json!({
                "arguments": { "to": ["ana@acme.dev", "theo@acme.dev"], "subject": " November ", "body": "  Hello   there  " }
            }),
            ..Approval::default()
        };
        let letter = approval_letter(&mail).unwrap_or_default();
        assert_eq!(letter.subject, "November");
        assert_eq!(letter.body, "Hello there");
        assert_eq!(letter.to, "ana@acme.dev, theo@acme.dev");
        assert!(!letter.reply);
        assert_eq!(approval_letter_to_key(&letter), "approval.email.toList");
        // an html body loses its tags
        let html = Approval {
            tool: "mail_reply".to_owned(),
            connector: Some("mail".to_owned()),
            params: json!({ "html": "<p>Hello <b>there</b></p>" }),
            ..Approval::default()
        };
        let letter = approval_letter(&html).unwrap_or_default();
        assert_eq!(letter.body, "Hello there");
        assert!(letter.reply);
        assert_eq!(approval_letter_to_key(&letter), "approval.email.toSender");
        let blank = Letter { subject: String::new(), body: String::new(), to: String::new(), reply: false };
        assert_eq!(approval_letter_to_key(&blank), "");
        // a call that isn't a message, or a built-in mailbox, is no letter
        assert_eq!(
            approval_letter(&Approval {
                tool: "github_merge_pr".to_owned(),
                connector: Some("github".to_owned()),
                params: json!({ "body": "x" }),
                ..Approval::default()
            }),
            None
        );
        assert_eq!(approval_letter(&Approval { email: true, ..mail.clone() }), None);
        assert_eq!(
            approval_letter(&Approval {
                tool: "slack_send_message".to_owned(),
                params: json!({ "body": "x" }),
                ..Approval::default()
            }),
            None
        );
        // its values: labels and values, one level in, no ids a person can't read
        let values = approval_values(&mail, 10, false);
        assert!(values.iter().any(|(label, value)| label == "Channel" && value == "#team"));
        assert!(!values.iter().any(|(label, _)| label == "Body"));
        let long = approval_values(&mail, 10, true);
        assert!(long.len() > values.len());
        let id = Approval { params: json!({ "id": "3f2504e0-4f89-11d3-9a0c-0305e82c3301" }), ..Approval::default() };
        assert!(approval_values(&id, 10, false).is_empty());
        let list = Approval { params: json!({ "branches": ["a", "b"] }), ..Approval::default() };
        assert_eq!(approval_values(&list, 10, false), [("Branches".to_owned(), "a, b".to_owned())]);
        assert!(approval_values(&Approval { email: true, ..mail.clone() }, 10, true).is_empty());
        assert_eq!(approval_values(&mail, 0, true).len(), 0);
    }

    #[test]
    fn the_own_actions_and_the_owners() {
        // a Vault key in a routine's own action
        assert_eq!(routine_vault_key("vault:GITHUB_TOKEN").as_deref(), Some("GITHUB_TOKEN"));
        assert_eq!(routine_vault_key("vault:"), None);
        assert_eq!(routine_vault_key("github:create_issue"), None);
        let split = split_own_actions(&["github:issue".to_owned(), "vault:A".to_owned(), "vault:B".to_owned()]);
        assert_eq!(split.apps, ["github:issue"]);
        assert_eq!(split.keys, ["A", "B"]);
        // who answers for a request
        let owned = Approval { owner_user_id: Some("u1".to_owned()), ..Approval::default() };
        let agent = Owner { role_id: Some("r1".to_owned()), ..Owner::default() };
        assert_eq!(approval_owner_of(&owned, Some(&agent)).user_id.as_deref(), Some("u1"));
        assert_eq!(approval_owner_of(&Approval::default(), Some(&agent)).role_id.as_deref(), Some("r1"));
        assert_eq!(approval_owner_of(&Approval::default(), None), Owner::default());
        // who it waits for
        let asked = Approval {
            approvers: Some(Approvers { label: Some("Ana, Theo".to_owned()), ..Approvers::default() }),
            ..Approval::default()
        };
        assert_eq!(approval_waits_for(&asked, Some("Engineering")).as_deref(), Some("Ana, Theo"));
        assert_eq!(approval_waits_for(&Approval::default(), Some("Engineering")).as_deref(), Some("Engineering"));
        assert_eq!(approval_waits_for(&Approval::default(), Some("")), None);
        let group =
            approval_group_waits_for(&[asked.clone(), Approval::default()], Some("Engineering")).unwrap_or_default();
        assert_eq!(group, "Ana, Theo, Engineering");
        assert_eq!(approval_group_waits_for(&[], Some("Engineering")), None);
        // the keys that decide: turning on access for good needs the agent's page keys too
        assert_eq!(
            approval_deciding_keys(&Approval { tool: "run_code".to_owned(), ..Approval::default() }),
            ["approve_actions"]
        );
        assert_eq!(
            approval_deciding_keys(&Approval { tool: "request_permission".to_owned(), ..Approval::default() }),
            ["manage_agents"]
        );
        let profile = Approval {
            tool: "request_permission".to_owned(),
            params: json!({ "permission": "browser-profile:acme" }),
            ..Approval::default()
        };
        assert_eq!(approval_deciding_keys(&profile), ["manage_agents", "manage_connectors"]);
        // the person whose request it is decides it too
        let approvers =
            Approvers { requester_decides: true, requested_by_user_id: Some("u2".to_owned()), ..Approvers::default() };
        assert!(requester_decides(&Approval {
            approvers: Some(approvers.clone()),
            status: "pending".to_owned(),
            ..Approval::default()
        }));
        let decided = Approval {
            approvers: Some(approvers.clone()),
            status: "approved".to_owned(),
            decided_by_user_id: Some("u2".to_owned()),
            ..Approval::default()
        };
        assert!(requester_decides(&decided));
        let other = Approval { decided_by_user_id: Some("u9".to_owned()), ..decided.clone() };
        assert!(!requester_decides(&other));
        assert!(!requester_decides(&Approval::default()));
    }

    #[test]
    fn the_outcomes() {
        let names = vec![("u2".to_owned(), "Ana".to_owned()), ("u3".to_owned(), "Theo".to_owned())];
        let covering = Approval {
            status: "approved".to_owned(),
            decided_by_user_id: Some("u2".to_owned()),
            decided_for_user_id: Some("u3".to_owned()),
            ..Approval::default()
        };
        assert_eq!(decision_outcome_key(&covering, Some("u1"), &names), "approval.outcomeApprovedCovering");
        assert_eq!(decision_outcome_key(&covering, Some("u2"), &names), "approval.outcomeApprovedByYouCovering");
        assert_eq!(decision_outcome_key(&covering, Some("u3"), &names), "approval.outcomeApprovedCoveringYou");
        // by me, by a named person, or with no name known
        let mine =
            Approval { status: "refused".to_owned(), decided_by_user_id: Some("u1".to_owned()), ..Approval::default() };
        assert_eq!(decision_outcome_key(&mine, Some("u1"), &names), "approval.outcomeRefusedByYou");
        let theirs = Approval {
            status: "approved".to_owned(),
            decided_by_user_id: Some("u2".to_owned()),
            ..Approval::default()
        };
        assert_eq!(decision_outcome_key(&theirs, Some("u1"), &names), "approval.outcomeApprovedBy");
        let unknown = Approval {
            status: "approved".to_owned(),
            decided_by_user_id: Some("u7".to_owned()),
            ..Approval::default()
        };
        assert_eq!(decision_outcome_key(&unknown, None, &names), "approvals.status.approved");
        let quiet = Approval { status: "refused".to_owned(), ..Approval::default() };
        assert_eq!(decision_outcome_key(&quiet, None, &names), "approvals.status.refused");
        // expired, canceled and superseded
        let expired = Approval { status: "expired".to_owned(), ..Approval::default() };
        assert_eq!(decision_outcome_key(&expired, None, &names), "approvals.status.expired");
        let superseded =
            Approval { status: "canceled".to_owned(), superseded_by_id: Some("x".to_owned()), ..Approval::default() };
        assert_eq!(decision_outcome_key(&superseded, None, &names), "approval.outcomeSuperseded");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["reads"]["scope"], true);
        assert_eq!(state["reads"]["write"], false);
        assert_eq!(state["letter"]["subject"], "November");
        assert_eq!(state["letter"]["toKey"], "approval.email.toList");
        assert_eq!(state["noLetter"], null);
        assert!(state["values"].as_array().unwrap().iter().any(|pair| pair[0] == "Channel"));
        assert!(state["long"].as_u64().unwrap_or(0) > 0);
        assert_eq!(state["vault"]["key"], "GITHUB_TOKEN");
        assert_eq!(state["vault"]["empty"], null);
        assert_eq!(state["split"]["apps"], json!(["github:issue"]));
        assert_eq!(state["split"]["keys"], json!(["A", "B"]));
        assert_eq!(state["owner"]["own"]["userId"], "u1");
        assert_eq!(state["owner"]["agent"]["roleId"], "r1");
        assert_eq!(state["waits"]["asked"], "Ana, Theo");
        assert_eq!(state["waits"]["group"], "Ana, Theo, Engineering");
        assert_eq!(state["deciding"]["profile"], json!(["manage_agents", "manage_connectors"]));
        assert_eq!(state["requester"]["yes"], true);
        assert_eq!(state["requester"]["no"], false);
        assert_eq!(state["outcome"]["covering"], "approval.outcomeApprovedCovering");
        assert_eq!(state["outcome"]["mine"], "approval.outcomeRefusedByYou");
        assert_eq!(state["outcome"]["expired"], "approvals.status.expired");
        assert_eq!(state["summary"][2]["key"], "letter");
    }
}
