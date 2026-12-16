#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/approval-kind.ts` and `lib/approval-review.ts` (Apache 2.0): what an
//! approval would do, and a request as its review reads it.
//!
//! Its verb (the primary button: merge, deploy, rollback, publish, delete, send, draft or other) from the tool and scope
//! the agent asked for (a mailbox's scopes say exactly what a mail tool does); how risky it is (a deploy, rollback, delete
//! or send takes a hold); what an "approve always reads" rule is kept by; whether "approve always" shows; where an action
//! prepared ahead stands (asking, scheduled, ran, lapsed, unapproved, canceled) and when a request ended; what it touches
//! (production from the action or a value naming the environment, never from words in a text it writes); a mail approval's
//! title's key and values; the text it will publish (the longest of its text values); where it lands and where it acts
//! (a repository and its number, a channel, a path); the run's steps split at the request; what a card says under its title
//! (a connector's place, once, never the values it runs with); the text a request will write, by kind; and its one warning.
//!
//! Reuses `bdots_approval_words` for reads-only and a connector's letter, and `bdots_tool_labels::tool_key` for a call's
//! own name. Text is joined with " · " and a card's connector with " · " (the app's separator). Times are epoch
//! milliseconds, already parsed. Only `botInsights` uses this.

use serde_json::{Value, json};

/// An "approve always reads" rule's action prefix; mirrors the engine's `approval-rules.ts`.
pub const SQL_READS_PREFIX: &str = "sql-read:";

/// The values that name where an action runs: only these say it goes to production.
pub const PRODUCTION_KEYS: [&str; 6] =
    ["environment", "env", "stage", "target_env", "deploy_env", "deployment_environment"];

/// Values that hold the text the action writes: the longest one wins.
const TEXT_KEYS: [&str; 8] = ["body", "text", "content", "comment", "message", "markdown", "description", "note"];

/// The verb of an approved action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Action {
    Merge,
    Deploy,
    Rollback,
    Publish,
    Delete,
    Send,
    Draft,
    #[default]
    Other,
}

impl Action {
    /// The word the verb is drawn and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            Action::Merge => "merge",
            Action::Deploy => "deploy",
            Action::Rollback => "rollback",
            Action::Publish => "publish",
            Action::Delete => "delete",
            Action::Send => "send",
            Action::Draft => "draft",
            Action::Other => "other",
        }
    }
}

/// What an action touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trait {
    Production,
    Irreversible,
    Reversible,
    External,
    Unsent,
    Deletable,
}

impl Trait {
    /// The word the trait is drawn and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            Trait::Production => "production",
            Trait::Irreversible => "irreversible",
            Trait::Reversible => "reversible",
            Trait::External => "external",
            Trait::Unsent => "unsent",
            Trait::Deletable => "deletable",
        }
    }
}

/// What the action does to the outside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    External,
    Production,
    Unsent,
    ReadsOnly,
}

impl Effect {
    /// The word the effect is drawn and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            Effect::External => "external",
            Effect::Production => "production",
            Effect::Unsent => "unsent",
            Effect::ReadsOnly => "readsOnly",
        }
    }
}

/// Whether it can be undone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undo {
    Irreversible,
    Reversible,
    Deletable,
}

impl Undo {
    /// The word the undo is drawn and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            Undo::Irreversible => "irreversible",
            Undo::Reversible => "reversible",
            Undo::Deletable => "deletable",
        }
    }
}

/// What the text a request writes is, for its label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Description,
    Comment,
    Message,
    Text,
}

impl ChangeKind {
    /// The word the kind is drawn and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            ChangeKind::Description => "description",
            ChangeKind::Comment => "comment",
            ChangeKind::Message => "message",
            ChangeKind::Text => "text",
        }
    }
}

/// The one warning a request carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    Production,
    Leaves,
    NoUndo,
    Revert,
    Unsent,
}

impl Warning {
    /// The word the warning is drawn and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            Warning::Production => "production",
            Warning::Leaves => "leaves",
            Warning::NoUndo => "noUndo",
            Warning::Revert => "revert",
            Warning::Unsent => "unsent",
        }
    }
}

/// A mail approval, so its title reads as the mail.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Email {
    /// `draft`, `send`, `reply` or `forward`.
    pub verb: String,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    /// A draft written as a reply.
    pub original: bool,
}

/// A request to approve an agent's action, as its review reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Request {
    pub tool: String,
    pub scope: String,
    pub params: Value,
    /// The connection's name, when a connector's call.
    pub connector: Option<String>,
    pub email: Option<Email>,
    /// The call's own line, as the server wrote it.
    pub detail: String,
}

/// A request's decision and the times around it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Decision {
    pub status: String,
    pub created_at: i64,
    /// An action prepared ahead (`run_at`, `schedule_action`).
    pub run_at: Option<i64>,
    pub executed_at: Option<i64>,
    pub decided_at: Option<i64>,
    pub expires_at: Option<i64>,
    pub can_decide: bool,
    pub approve_always: bool,
}

/// One step of the run that asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Step {
    /// `tool_call`, `tool_result` or another kind.
    pub kind: String,
    pub created_at: i64,
    pub tool_use_id: Option<String>,
}

fn as_approval(request: &Request) -> crate::bdots_approval_words::Approval {
    crate::bdots_approval_words::Approval {
        tool: request.tool.clone(),
        scope: request.scope.clone(),
        params: request.params.clone(),
        connector: request.connector.clone(),
        ..crate::bdots_approval_words::Approval::default()
    }
}

fn text_of(value: &Value) -> Option<String> {
    value.as_str().map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
}

fn num_of(value: &Value) -> Option<String> {
    match value {
        Value::Number(number) => Some(number.to_string()),
        Value::String(text) => {
            let text = text.trim();
            (!text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())).then(|| text.to_owned())
        }
        _ => None,
    }
}

fn param(params: &Value, key: &str) -> Option<String> {
    params.get(key).and_then(text_of)
}

fn has_word(text: &str, word: &str) -> bool {
    text.split(|ch: char| !ch.is_alphanumeric() && ch != '_').any(|part| part == word)
}

/// A tool's code name: snake case or dotted, no spaces.
fn is_code_name(text: &str) -> bool {
    !text.is_empty()
        && (text.contains('.') || text.contains('_'))
        && text.chars().all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '-' || ch == '.')
}

/// A call's value after its own name (`owner=acme`).
fn is_call_value(text: &str) -> bool {
    match text.split_once('=') {
        Some((name, _)) => {
            !name.is_empty() && name.chars().all(|ch| ch.is_alphanumeric() || ch == '_' || ch == '-' || ch == '.')
        }
        None => false,
    }
}

fn tool_key_equal(first: &str, tool: &str) -> bool {
    crate::bdots_tool_labels::tool_key(first).get("key") == crate::bdots_tool_labels::tool_key(tool).get("key")
}

/// The verb of the action, from the tool and scope the agent asked for.
pub fn approval_action(request: &Request) -> Action {
    match request.scope.as_str() {
        "mail:draft" => return Action::Draft,
        "mail:send" => return Action::Send,
        "mail:delete" => return Action::Delete,
        "mail:organize" | "mail:read" => return Action::Other,
        _ => {}
    }
    let text = format!("{} {}", request.tool, request.scope).to_lowercase();
    if text.contains("merge") {
        return Action::Merge;
    }
    if text.contains("rollback") {
        return Action::Rollback;
    }
    if text.contains("deploy") || text.contains("workflow") || text.contains("actions.run") {
        return Action::Deploy;
    }
    if ["delete", "remove", "destroy", "drop", "purge"].iter().any(|word| text.contains(word)) {
        return Action::Delete;
    }
    if (text.contains("send") || text.contains("email") || has_word(&text, "mail") || text.contains("sms"))
        && !text.contains("post_message")
    {
        return Action::Send;
    }
    if text.contains("share") || text.contains("publish") {
        return Action::Publish;
    }
    Action::Other
}

/// Production, can't be undone, or leaves the company: approving takes a hold.
pub fn approval_risk(request: &Request) -> &'static str {
    match approval_action(request) {
        Action::Deploy | Action::Rollback | Action::Delete | Action::Send => "high",
        _ => "normal",
    }
}

/// What an "approve always reads" kind or rule is kept by (`project_id=abc`), or none when it isn't one.
pub fn sql_reads_target(action: Option<&str>) -> Option<String> {
    action?.strip_prefix(SQL_READS_PREFIX).map(str::to_owned)
}

/// "Approve always" shows on the card: the server offers it and the person may decide.
pub fn approve_always_offered(decision: &Decision) -> bool {
    decision.status == "pending" && decision.can_decide && decision.approve_always
}

/// Where an action prepared ahead stands; none for an action that runs once approved, or a refused one.
pub fn ahead_phase(decision: &Decision) -> Option<&'static str> {
    decision.run_at?;
    if decision.executed_at.is_some() {
        return Some("ran");
    }
    match decision.status.as_str() {
        "pending" => Some("asking"),
        "approved" => Some("scheduled"),
        "expired" => Some(if decision.decided_at.is_some() { "lapsed" } else { "unapproved" }),
        "canceled" => Some("canceled"),
        _ => None,
    }
}

/// When a request ended, as its decided card dates it: its decision, its deadline, or the time it was due.
pub fn approval_ended_at(decision: &Decision) -> Option<i64> {
    if decision.status == "pending" {
        return None;
    }
    if decision.status != "expired" {
        return decision.decided_at;
    }
    if ahead_phase(decision) == Some("lapsed") { decision.run_at.or(decision.expires_at) } else { decision.expires_at }
}

/// What the action touches: only what the request itself says, never words in a text it writes.
pub fn approval_traits(request: &Request) -> Vec<Trait> {
    let action = approval_action(request);
    if action == Action::Draft {
        return vec![Trait::Unsent, Trait::Deletable];
    }
    let to_production = request.params.as_object().is_some_and(|params| {
        params.iter().any(|(key, value)| {
            PRODUCTION_KEYS.contains(&key.to_lowercase().as_str())
                && value.as_str().is_some_and(|value| {
                    let value = value.trim();
                    value.eq_ignore_ascii_case("prod") || value.eq_ignore_ascii_case("production")
                })
        })
    });
    let mut traits = Vec::new();
    if matches!(action, Action::Deploy | Action::Rollback) || to_production {
        traits.push(Trait::Production);
    }
    if matches!(action, Action::Delete | Action::Send) {
        traits.push(Trait::Irreversible);
    } else if matches!(action, Action::Merge | Action::Deploy) {
        traits.push(Trait::Reversible);
    }
    if matches!(action, Action::Send | Action::Publish) {
        traits.push(Trait::External);
    }
    traits
}

/// What a mail approval does, in words: its key, the first person and how many more.
pub fn email_title_words(email: &Email) -> Value {
    let all: Vec<&String> = email.to.iter().chain(email.cc.iter()).chain(email.bcc.iter()).collect();
    let more = all.len().saturating_sub(1);
    let to = all.first().map(|value| (**value).clone()).unwrap_or_default();
    let tail = if more > 0 { "More" } else { "" };
    let key = if email.verb != "draft" {
        format!("approval.email.title.{}{tail}", email.verb)
    } else if all.is_empty() {
        "approval.email.title.draftNoTo".to_owned()
    } else {
        format!("approval.email.title.{}{tail}", if email.original { "draftReply" } else { "draft" })
    };
    json!({ "key": key, "to": to, "more": more })
}

/// The text the action will publish: the longest of its text values, and which value it was.
pub fn approval_text(request: &Request) -> Option<(String, String)> {
    if request.email.is_some() {
        return None;
    }
    let params = request.params.as_object()?;
    let mut best: Option<(String, String)> = None;
    for (key, value) in params {
        if !TEXT_KEYS.contains(&key.to_lowercase().as_str()) {
            continue;
        }
        let Some(text) = value.as_str() else { continue };
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        if best.as_ref().is_none_or(|(_, known)| text.len() > known.len()) {
            best = Some((key.clone(), text.to_owned()));
        }
    }
    best
}

/// Where the action lands, short: "acme/loja #45", "acme/loja", "#infra", a path.
pub fn approval_target(request: &Request) -> Option<String> {
    let params = &request.params;
    let owner = param(params, "owner").or_else(|| param(params, "org"));
    let repo = param(params, "repo").or_else(|| param(params, "repository"));
    let number = ["issue_number", "issueNumber", "pull_number", "pullNumber", "number", "pr"]
        .iter()
        .find_map(|key| params.get(*key).and_then(num_of));
    if let Some(repo) = repo {
        let full = match owner.filter(|owner| !repo.contains('/')) {
            Some(owner) => format!("{owner}/{repo}"),
            None => repo,
        };
        return Some(match number {
            Some(number) => format!("{full} #{number}"),
            None => full,
        });
    }
    if let Some(channel) = param(params, "channel") {
        return Some(if channel.starts_with('#') { channel } else { format!("#{channel}") });
    }
    param(params, "path").or_else(|| param(params, "project"))
}

/// Where a request acts, for the line under its title: the repository, the channel or the path, without the number.
pub fn approval_place(request: &Request) -> Option<String> {
    let params = &request.params;
    let owner = param(params, "owner").or_else(|| param(params, "org"));
    let repo = param(params, "repo").or_else(|| param(params, "repository"));
    if let Some(repo) = repo {
        return Some(match owner.filter(|owner| !repo.contains('/')) {
            Some(owner) => format!("{owner}/{repo}"),
            None => repo,
        });
    }
    if let Some(channel) = param(params, "channel") {
        return Some(if channel.starts_with('#') { channel } else { format!("#{channel}") });
    }
    param(params, "path").or_else(|| param(params, "project"))
}

/// What the action does to the outside, and whether it can be undone.
pub fn approval_effects(request: &Request) -> (Option<Effect>, Option<Undo>) {
    let traits = approval_traits(request);
    let effect = if traits.contains(&Trait::Production) {
        Some(Effect::Production)
    } else if traits.contains(&Trait::External) {
        Some(Effect::External)
    } else if traits.contains(&Trait::Unsent) {
        Some(Effect::Unsent)
    } else if crate::bdots_approval_words::approval_reads_only(&as_approval(request)) {
        Some(Effect::ReadsOnly)
    } else if request.connector.is_some() && approval_action(request) == Action::Other {
        Some(Effect::External)
    } else {
        None
    };
    let undo = if traits.contains(&Trait::Irreversible) {
        Some(Undo::Irreversible)
    } else if traits.contains(&Trait::Deletable) {
        Some(Undo::Deletable)
    } else if traits.contains(&Trait::Reversible) {
        Some(Undo::Reversible)
    } else {
        None
    };
    (effect, undo)
}

/// Where a request acts, as its card says it under the title: only for a connector, and only what the title doesn't say.
pub fn where_on_card(place: Option<&str>, title: &str, kind: &str, name: &str, logo: bool) -> (Option<String>, bool) {
    if kind != "connector" {
        return (None, false);
    }
    let untold = place.filter(|place| !title.contains(*place));
    if logo {
        return (Some(untold.unwrap_or(name).to_owned()), true);
    }
    let card = untold.map_or_else(|| name.to_owned(), |place| format!("{place} · {name}"));
    (Some(card), false)
}

/// The run's steps split at the request: what the agent did before it asked, and after the decision.
pub fn steps_around(steps: &[Step], decision: &Decision) -> (Vec<Step>, Vec<Step>) {
    let later: Vec<Step> = if decision.status == "approved" {
        decision
            .decided_at
            .map_or_else(Vec::new, |decided| steps.iter().filter(|step| step.created_at >= decided).cloned().collect())
    } else {
        Vec::new()
    };
    let answered: Vec<&str> =
        later.iter().filter(|step| step.kind == "tool_result").filter_map(|step| step.tool_use_id.as_deref()).collect();
    let held =
        |step: &Step| step.kind == "tool_call" && step.tool_use_id.as_deref().is_some_and(|id| answered.contains(&id));
    let before: Vec<Step> =
        steps.iter().filter(|step| step.created_at <= decision.created_at && !held(step)).cloned().collect();
    let mut after: Vec<Step> =
        steps.iter().filter(|step| step.created_at < decision.decided_at.unwrap_or(0) && held(step)).cloned().collect();
    after.extend(later);
    (before, after)
}

/// A request's line under its title wherever it is listed with others.
pub fn approval_detail(request: &Request, title: &str, service: &str) -> String {
    if let Some(email) = &request.email {
        return [email.to.join(", "), email.subject.clone()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
    }
    let where_at = |name: &str| {
        where_on_card(approval_place(request).as_deref(), title, "connector", name, true).0.unwrap_or_default()
    };
    if request.connector.is_some() {
        return where_at(service);
    }
    let mut parts = request.detail.split(" · ");
    let first = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts.collect();
    if rest.is_empty() {
        return request.detail.clone();
    }
    let named = tool_key_equal(first, &request.tool);
    if (named || is_code_name(first)) && is_call_value(rest[0]) {
        return where_at("");
    }
    if named {
        let place = where_at("");
        return if place.is_empty() { rest.join(" · ") } else { place };
    }
    request.detail.clone()
}

/// The text a request will write, shown before anyone decides: an email and a letter show as themselves instead.
pub fn approval_change(request: &Request) -> Option<(ChangeKind, String, String)> {
    if request.email.is_some() || crate::bdots_approval_words::approval_letter(&as_approval(request)).is_some() {
        return None;
    }
    let (key, text) = approval_text(request)?;
    let tool = request.tool.to_lowercase();
    let key_lower = key.to_lowercase();
    let kind = if tool.contains("comment") || tool.contains("review") {
        ChangeKind::Comment
    } else if (tool.contains("pull_request") || tool.contains("issue"))
        && (key_lower == "body" || key_lower == "description")
    {
        ChangeKind::Description
    } else if ["message", "post", "send", "chat"].iter().any(|word| tool.contains(word)) {
        ChangeKind::Message
    } else {
        ChangeKind::Text
    };
    Some((kind, key, text))
}

/// Its warning line: what approving does that can't be taken back or reaches outside, and its tone.
pub fn approval_warning(request: &Request) -> Option<(Warning, &'static str)> {
    let traits = approval_traits(request);
    let action = approval_action(request);
    if traits.contains(&Trait::Production) {
        return Some((Warning::Production, "warn"));
    }
    if traits.contains(&Trait::External) {
        return Some((Warning::Leaves, "warn"));
    }
    if traits.contains(&Trait::Irreversible) {
        return Some((Warning::NoUndo, "warn"));
    }
    if action == Action::Merge {
        return Some((Warning::Revert, "quiet"));
    }
    if traits.contains(&Trait::Unsent) {
        return Some((Warning::Unsent, "quiet"));
    }
    None
}

fn case_json(request: &Request) -> Value {
    let (effect, undo) = approval_effects(request);
    let warning = approval_warning(request);
    json!({
        "action": approval_action(request).as_str(),
        "risk": approval_risk(request),
        "traits": approval_traits(request).iter().map(|trait_| trait_.as_str()).collect::<Vec<_>>(),
        "effect": effect.map(Effect::as_str),
        "undo": undo.map(Undo::as_str),
        "warning": warning.map(|(warning, _)| warning.as_str()),
        "tone": warning.map(|(_, tone)| tone),
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_700_000_000_000;
    let merge = Request {
        tool: "github_merge_pull_request".to_owned(),
        scope: "connector:github:write".to_owned(),
        params: json!({ "owner": "acme", "repo": "loja", "pull_number": 45 }),
        connector: Some("github".to_owned()),
        ..Request::default()
    };
    let deploy = Request {
        tool: "deploy_service".to_owned(),
        scope: String::new(),
        params: json!({ "environment": "Production" }),
        ..Request::default()
    };
    let delete = Request { tool: "drive_delete_file".to_owned(), scope: String::new(), ..Request::default() };
    let send = Request { tool: "mail_send".to_owned(), scope: "mail:send".to_owned(), ..Request::default() };
    let draft = Request { tool: "mail_draft".to_owned(), scope: "mail:draft".to_owned(), ..Request::default() };
    let read = Request {
        tool: "github_list_issues".to_owned(),
        scope: "connector:github:read".to_owned(),
        connector: Some("github".to_owned()),
        ..Request::default()
    };
    let widget = Request {
        tool: "acme_create_widget".to_owned(),
        scope: "connector:acme:write".to_owned(),
        connector: Some("acme".to_owned()),
        ..Request::default()
    };
    let email = Email {
        verb: "send".to_owned(),
        to: vec!["ana@acme.com".to_owned(), "bia@acme.com".to_owned(), "caio@acme.com".to_owned()],
        subject: "Hello".to_owned(),
        ..Email::default()
    };
    let drafted =
        Email { verb: "draft".to_owned(), original: true, to: vec!["ana@acme.com".to_owned()], ..Email::default() };
    let asking = Decision {
        status: "pending".to_owned(),
        created_at: now - 60_000,
        run_at: Some(now + 3_600_000),
        can_decide: true,
        approve_always: true,
        ..Decision::default()
    };
    let scheduled = Decision { status: "approved".to_owned(), decided_at: Some(now - 30_000), ..asking.clone() };
    let ran = Decision { executed_at: Some(now - 10_000), ..scheduled.clone() };
    let lapsed = Decision {
        status: "expired".to_owned(),
        run_at: Some(now - 5_000),
        decided_at: Some(now - 20_000),
        expires_at: Some(now - 1_000),
        ..Decision::default()
    };
    let unapproved = Decision { decided_at: None, ..lapsed.clone() };
    let canceled = Decision { status: "canceled".to_owned(), decided_at: Some(now - 7_000), ..Decision::default() };
    let steps = vec![
        Step { kind: "tool_call".to_owned(), created_at: 100, tool_use_id: Some("c1".to_owned()) },
        Step { kind: "tool_call".to_owned(), created_at: 300, tool_use_id: Some("c2".to_owned()) },
        Step { kind: "tool_result".to_owned(), created_at: 350, tool_use_id: Some("c2".to_owned()) },
        Step { kind: "tool_call".to_owned(), created_at: 400, tool_use_id: Some("c3".to_owned()) },
    ];
    let holding =
        Decision { status: "approved".to_owned(), created_at: 200, decided_at: Some(320), ..Decision::default() };
    let (before, after) = steps_around(&steps, &holding);
    let commentary = Request {
        tool: "github_create_pull_request".to_owned(),
        params: json!({ "body": "New body", "comment": "Longer text here" }),
        ..Request::default()
    };
    let pulled = Request {
        tool: "github_create_pull_request".to_owned(),
        params: json!({ "body": "New body" }),
        ..Request::default()
    };
    let values = Request {
        tool: "github_merge_pull_request".to_owned(),
        params: json!({ "owner": "acme", "repo": "loja" }),
        detail: "github_merge_pull_request · owner=acme · number=45".to_owned(),
        ..Request::default()
    };
    let (found, target, place) = (approval_text(&commentary), approval_target(&merge), approval_place(&merge));
    let change = approval_change(&pulled);
    let warning = approval_warning(&deploy);
    let title = email_title_words(&email);
    let draft_title = email_title_words(&drafted);
    let (marked, _) = where_on_card(place.as_deref(), "Merge pull request", "connector", "GitHub", true);
    let (named, _) = where_on_card(place.as_deref(), "Merge pull request", "connector", "GitHub", false);
    let (builtin, _) = where_on_card(place.as_deref(), "Merge pull request", "builtin", "Drive", false);
    json!({
        "headline": "8 actions · 6 traits",
        "tone": "accent",
        "icon": "checkmark.shield",
        "sqlPrefix": SQL_READS_PREFIX,
        "productionKeys": PRODUCTION_KEYS,
        "actions": [
            Action::Merge.as_str(),
            Action::Deploy.as_str(),
            Action::Rollback.as_str(),
            Action::Publish.as_str(),
            Action::Delete.as_str(),
            Action::Send.as_str(),
            Action::Draft.as_str(),
            Action::Other.as_str(),
        ],
        "traits": [
            Trait::Production.as_str(),
            Trait::Irreversible.as_str(),
            Trait::Reversible.as_str(),
            Trait::External.as_str(),
            Trait::Unsent.as_str(),
            Trait::Deletable.as_str(),
        ],
        "kinds": {
            "merge": case_json(&merge),
            "deploy": case_json(&deploy),
            "delete": case_json(&delete),
            "send": case_json(&send),
            "draft": case_json(&draft),
            "read": case_json(&read),
            "widget": case_json(&widget),
        },
        "sql": {
            "target": sql_reads_target(Some("sql-read:project_id=abc")),
            "none": sql_reads_target(Some("tool:run")),
        },
        "always": {
            "offered": approve_always_offered(&asking),
            "decided": approve_always_offered(&Decision { status: "approved".to_owned(), ..asking.clone() }),
            "undeclared": approve_always_offered(&Decision { approve_always: false, ..asking.clone() }),
        },
        "phase": {
            "asking": ahead_phase(&asking),
            "scheduled": ahead_phase(&scheduled),
            "ran": ahead_phase(&ran),
            "lapsed": ahead_phase(&lapsed),
            "unapproved": ahead_phase(&unapproved),
            "canceled": ahead_phase(&canceled),
            "none": ahead_phase(&Decision::default()),
        },
        "ended": {
            "pending": approval_ended_at(&asking),
            "decided": approval_ended_at(&scheduled),
            "expired": approval_ended_at(&unapproved),
            "lapsed": approval_ended_at(&lapsed),
            "canceled": approval_ended_at(&canceled),
        },
        "email": { "key": title["key"], "to": title["to"], "more": title["more"] },
        "draft": { "key": draft_title["key"], "to": draft_title["to"], "more": draft_title["more"] },
        "text": { "key": found.as_ref().map(|(key, _)| key.clone()), "text": found.as_ref().map(|(_, text)| text.clone()) },
        "target": { "repo": target, "channel": approval_target(&Request { params: json!({ "channel": "infra" }), ..Request::default() }), "none": approval_target(&Request::default()) },
        "place": place,
        "card": { "marked": marked, "named": named, "builtin": builtin },
        "detail": {
            "connector": approval_detail(&merge, "Merge pull request", "GitHub"),
            "email": approval_detail(&Request { email: Some(email.clone()), ..Request::default() }, "", ""),
            "values": approval_detail(&values, "Merge pull request", ""),
        },
        "change": {
            "kind": change.as_ref().map(|(kind, _, _)| kind.as_str()),
            "key": change.as_ref().map(|(_, key, _)| key.clone()),
            "text": change.as_ref().map(|(_, _, text)| text.clone()),
            "none": approval_change(&draft),
        },
        "warning": { "warning": warning.map(|(warning, _)| warning.as_str()), "tone": warning.map(|(_, tone)| tone) },
        "steps": { "before": before.len(), "after": after.len() },
        "line": format!("{} · {}", Action::Merge.as_str(), Trait::Reversible.as_str()),
        "summary": [
            { "key": "actions", "value": "8" },
            { "key": "traits", "value": "6" },
            { "key": "steps", "value": (before.len() + after.len()).to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(tool: &str, scope: &str, params: Value) -> Request {
        Request { tool: tool.to_owned(), scope: scope.to_owned(), params, ..Request::default() }
    }

    #[test]
    fn the_verb_and_the_risk() {
        // a mailbox's scopes say exactly what a mail tool does
        assert_eq!(approval_action(&request("mail_draft", "mail:draft", json!({}))), Action::Draft);
        assert_eq!(approval_action(&request("mail_send", "mail:send", json!({}))), Action::Send);
        assert_eq!(approval_action(&request("mail_delete", "mail:delete", json!({}))), Action::Delete);
        assert_eq!(approval_action(&request("mail_organize", "mail:organize", json!({}))), Action::Other);
        // the tool and scope's words
        assert_eq!(approval_action(&request("github_merge_pull_request", "", json!({}))), Action::Merge);
        assert_eq!(approval_action(&request("db_rollback", "", json!({}))), Action::Rollback);
        assert_eq!(approval_action(&request("deploy_service", "", json!({}))), Action::Deploy);
        assert_eq!(approval_action(&request("github_actions.run", "", json!({}))), Action::Deploy);
        assert_eq!(approval_action(&request("drive_delete_file", "", json!({}))), Action::Delete);
        assert_eq!(approval_action(&request("db_purge", "", json!({}))), Action::Delete);
        assert_eq!(approval_action(&request("mail_send_message", "", json!({}))), Action::Send);
        assert_eq!(approval_action(&request("chat_post_message", "", json!({}))), Action::Other);
        assert_eq!(approval_action(&request("drive_share_file", "", json!({}))), Action::Publish);
        assert_eq!(approval_action(&request("github_list_issues", "", json!({}))), Action::Other);
        assert_eq!(Action::Publish.as_str(), "publish");
        // the risk a hold takes
        assert_eq!(approval_risk(&request("deploy_service", "", json!({}))), "high");
        assert_eq!(approval_risk(&request("drive_delete_file", "", json!({}))), "high");
        assert_eq!(approval_risk(&request("mail_send", "mail:send", json!({}))), "high");
        assert_eq!(approval_risk(&request("github_merge_pull_request", "", json!({}))), "normal");
        assert_eq!(approval_risk(&request("drive_share_file", "", json!({}))), "normal");
        // an "approve always reads" rule
        assert_eq!(sql_reads_target(Some("sql-read:project_id=abc")).as_deref(), Some("project_id=abc"));
        assert_eq!(sql_reads_target(Some("tool:run")), None);
        assert_eq!(sql_reads_target(None), None);
    }

    #[test]
    fn the_traits_and_the_effects() {
        // a draft stays in the mailbox
        assert_eq!(approval_traits(&request("mail_draft", "mail:draft", json!({}))), [Trait::Unsent, Trait::Deletable]);
        // production from the action or a value naming the environment, never from a text it writes
        assert_eq!(approval_traits(&request("deploy_service", "", json!({}))), [Trait::Production, Trait::Reversible]);
        assert_eq!(
            approval_traits(&request("deploy_service", "", json!({ "environment": " Production " }))),
            [Trait::Production, Trait::Reversible]
        );
        assert_eq!(
            approval_traits(&request("github_merge_pull_request", "", json!({ "body": "deploy to production" }))),
            [Trait::Reversible]
        );
        assert_eq!(approval_traits(&request("drive_delete_file", "", json!({}))), [Trait::Irreversible]);
        assert_eq!(
            approval_traits(&request("mail_send", "mail:send", json!({}))),
            [Trait::Irreversible, Trait::External]
        );
        assert_eq!(approval_traits(&request("github_list_issues", "", json!({}))), Vec::<Trait>::new());
        assert_eq!(Trait::Deletable.as_str(), "deletable");
        // what it does to the outside, and whether it can be undone
        let (effect, undo) = approval_effects(&request("deploy_service", "", json!({ "env": "prod" })));
        assert_eq!((effect, undo), (Some(Effect::Production), Some(Undo::Reversible)));
        let (effect, undo) = approval_effects(&request("github_list_issues", "connector:github:read", json!({})));
        assert_eq!((effect, undo), (Some(Effect::ReadsOnly), None));
        let (effect, undo) = approval_effects(&Request {
            connector: Some("acme".to_owned()),
            ..request("acme_create_widget", "connector:acme:write", json!({}))
        });
        assert_eq!((effect, undo), (Some(Effect::External), None));
        let (effect, undo) = approval_effects(&request("mail_send", "mail:send", json!({})));
        assert_eq!((effect, undo), (Some(Effect::External), Some(Undo::Irreversible)));
        let (effect, undo) = approval_effects(&request("mail_draft", "mail:draft", json!({})));
        assert_eq!((effect, undo), (Some(Effect::Unsent), Some(Undo::Deletable)));
        assert_eq!(
            approval_effects(&request("github_merge_pull_request", "", json!({}))),
            (None, Some(Undo::Reversible))
        );
        assert_eq!(Effect::ReadsOnly.as_str(), "readsOnly");
        assert_eq!(Undo::Irreversible.as_str(), "irreversible");
    }

    #[test]
    fn where_and_when() {
        // an action prepared ahead, and when a request ended
        let asking = Decision { status: "pending".to_owned(), run_at: Some(10), ..Decision::default() };
        let scheduled = Decision { status: "approved".to_owned(), decided_at: Some(3), ..asking.clone() };
        let ran = Decision { executed_at: Some(5), ..scheduled.clone() };
        let lapsed = Decision { status: "expired".to_owned(), decided_at: Some(3), run_at: Some(9), ..asking.clone() };
        let unapproved = Decision { status: "expired".to_owned(), decided_at: None, ..lapsed.clone() };
        let canceled = Decision { status: "canceled".to_owned(), decided_at: Some(7), ..Decision::default() };
        assert_eq!(ahead_phase(&asking), Some("asking"));
        assert_eq!(ahead_phase(&scheduled), Some("scheduled"));
        assert_eq!(ahead_phase(&ran), Some("ran"));
        assert_eq!(ahead_phase(&lapsed), Some("lapsed"));
        assert_eq!(ahead_phase(&unapproved), Some("unapproved"));
        assert_eq!(ahead_phase(&canceled), Some("canceled"));
        assert_eq!(ahead_phase(&Decision::default()), None);
        assert_eq!(approval_ended_at(&asking), None);
        assert_eq!(approval_ended_at(&scheduled), Some(3));
        assert_eq!(approval_ended_at(&lapsed), Some(9));
        assert_eq!(approval_ended_at(&unapproved), None);
        assert_eq!(approval_ended_at(&canceled), Some(7));
        // "approve always"
        let offered =
            Decision { status: "pending".to_owned(), can_decide: true, approve_always: true, ..Decision::default() };
        assert!(approve_always_offered(&offered));
        assert!(!approve_always_offered(&Decision { status: "approved".to_owned(), ..offered.clone() }));
        assert!(!approve_always_offered(&Decision { can_decide: false, ..offered.clone() }));
        assert!(!approve_always_offered(&Decision { approve_always: false, ..offered.clone() }));
        // a mail approval's title
        let email = Email {
            verb: "send".to_owned(),
            to: vec!["ana@acme.com".to_owned(), "bia@acme.com".to_owned()],
            subject: "Hello".to_owned(),
            ..Email::default()
        };
        assert_eq!(
            email_title_words(&email),
            json!({ "key": "approval.email.title.sendMore", "to": "ana@acme.com", "more": 1 })
        );
        assert_eq!(
            email_title_words(&Email { verb: "draft".to_owned(), ..email.clone() })["key"],
            "approval.email.title.draftMore"
        );
        assert_eq!(
            email_title_words(&Email { verb: "draft".to_owned(), original: true, ..email.clone() })["key"],
            "approval.email.title.draftReplyMore"
        );
        assert_eq!(
            email_title_words(&Email { verb: "draft".to_owned(), ..Email::default() })["key"],
            "approval.email.title.draftNoTo"
        );
        // where it lands, and where it acts
        assert_eq!(
            approval_target(&request(
                "github_merge_pull_request",
                "",
                json!({ "owner": "acme", "repo": "loja", "pull_number": 45 })
            ))
            .as_deref(),
            Some("acme/loja #45")
        );
        assert_eq!(
            approval_target(&request("", "", json!({ "repository": "acme/loja", "number": "7" }))).as_deref(),
            Some("acme/loja #7")
        );
        assert_eq!(approval_target(&request("", "", json!({ "channel": "infra" }))).as_deref(), Some("#infra"));
        assert_eq!(approval_target(&request("", "", json!({ "path": "/r/x" }))).as_deref(), Some("/r/x"));
        assert_eq!(approval_target(&request("", "", json!({}))), None);
        assert_eq!(
            approval_place(&request("", "", json!({ "owner": "acme", "repo": "loja" }))).as_deref(),
            Some("acme/loja")
        );
        assert_eq!(approval_place(&request("", "", json!({ "channel": "#infra" }))).as_deref(), Some("#infra"));
        assert_eq!(approval_place(&request("", "", json!({ "project": "Acme" }))).as_deref(), Some("Acme"));
        // the text it will publish: the longest of its values
        let change =
            request("github_create_pull_request", "", json!({ "body": " Short ", "comment": "A longer text" }));
        assert_eq!(approval_text(&change), Some(("comment".to_owned(), "A longer text".to_owned())));
        assert_eq!(approval_text(&Request { email: Some(email.clone()), ..change.clone() }), None);
        assert_eq!(approval_text(&request("", "", json!({ "body": "   " }))), None);
        // and what it is
        let pulled = request("github_create_pull_request", "", json!({ "body": " Short " }));
        assert_eq!(approval_change(&pulled), Some((ChangeKind::Description, "body".to_owned(), "Short".to_owned())));
        assert_eq!(
            approval_change(&request("github_add_comment", "", json!({ "body": "Hi" }))).map(|(kind, _, _)| kind),
            Some(ChangeKind::Comment)
        );
        assert_eq!(
            approval_change(&request("chat_send_message", "", json!({ "text": "Hi" }))).map(|(kind, _, _)| kind),
            Some(ChangeKind::Message)
        );
        assert_eq!(
            approval_change(&request("drive_write", "", json!({ "content": "Hi" }))).map(|(kind, _, _)| kind),
            Some(ChangeKind::Text)
        );
        assert_eq!(approval_change(&Request { email: Some(email), ..pulled.clone() }), None);
    }

    #[test]
    fn the_card_and_the_steps() {
        // a connector's card: the place its title doesn't say, once; never a monogram on a tile
        let place = Some("acme/loja");
        assert_eq!(
            where_on_card(place, "Merge pull request", "connector", "GitHub", true),
            (Some("acme/loja".to_owned()), true)
        );
        assert_eq!(
            where_on_card(place, "Merge acme/loja", "connector", "GitHub", true),
            (Some("GitHub".to_owned()), true)
        );
        assert_eq!(
            where_on_card(place, "Merge pull request", "connector", "GitHub", false),
            (Some("acme/loja · GitHub".to_owned()), false)
        );
        assert_eq!(where_on_card(place, "x", "builtin", "Drive", false), (None, false));
        assert_eq!(where_on_card(place, "x", "mail", "Mail", true), (None, false));
        // its line under the title: a connector's place, an email's people and subject, or where a call acted
        let merge = Request {
            tool: "github_merge_pull_request".to_owned(),
            params: json!({ "owner": "acme", "repo": "loja" }),
            connector: Some("github".to_owned()),
            ..Request::default()
        };
        assert_eq!(approval_detail(&merge, "Merge pull request", "GitHub"), "acme/loja");
        let email = Email { to: vec!["ana@acme.com".to_owned()], subject: "Hello".to_owned(), ..Email::default() };
        assert_eq!(
            approval_detail(&Request { email: Some(email), ..Request::default() }, "", ""),
            "ana@acme.com · Hello"
        );
        let values = Request {
            tool: "github_merge_pull_request".to_owned(),
            params: json!({ "owner": "acme", "repo": "loja" }),
            detail: "github_merge_pull_request · owner=acme · number=45".to_owned(),
            ..Request::default()
        };
        assert_eq!(approval_detail(&values, "Merge pull request", ""), "acme/loja");
        let words = Request { detail: "Sent to Ada · about the deploy".to_owned(), ..Request::default() };
        assert_eq!(approval_detail(&words, "", ""), "Sent to Ada · about the deploy");
        // the run's steps split at the request, the approved call answered after the decision reading after
        let steps = vec![
            Step { kind: "tool_call".to_owned(), created_at: 100, tool_use_id: Some("c1".to_owned()) },
            Step { kind: "tool_call".to_owned(), created_at: 300, tool_use_id: Some("c2".to_owned()) },
            Step { kind: "tool_result".to_owned(), created_at: 350, tool_use_id: Some("c2".to_owned()) },
            Step { kind: "tool_call".to_owned(), created_at: 400, tool_use_id: Some("c3".to_owned()) },
        ];
        let decision =
            Decision { status: "approved".to_owned(), created_at: 200, decided_at: Some(320), ..Decision::default() };
        let (before, after) = steps_around(&steps, &decision);
        assert_eq!(before.iter().map(|step| step.created_at).collect::<Vec<_>>(), [100]);
        assert_eq!(after.iter().map(|step| step.created_at).collect::<Vec<_>>(), [300, 350, 400]);
        let waiting = Decision { status: "pending".to_owned(), created_at: 300, ..Decision::default() };
        let (before, after) = steps_around(&steps, &waiting);
        assert_eq!(before.len(), 2);
        assert!(after.is_empty());
        // its warning
        assert_eq!(approval_warning(&request("deploy_service", "", json!({}))), Some((Warning::Production, "warn")));
        assert_eq!(approval_warning(&request("mail_send", "mail:send", json!({}))), Some((Warning::Leaves, "warn")));
        assert_eq!(approval_warning(&request("drive_delete_file", "", json!({}))), Some((Warning::NoUndo, "warn")));
        assert_eq!(
            approval_warning(&request("github_merge_pull_request", "", json!({}))),
            Some((Warning::Revert, "quiet"))
        );
        assert_eq!(approval_warning(&request("mail_draft", "mail:draft", json!({}))), Some((Warning::Unsent, "quiet")));
        assert_eq!(approval_warning(&request("github_list_issues", "", json!({}))), None);
        assert_eq!(Warning::NoUndo.as_str(), "noUndo");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["sqlPrefix"], "sql-read:");
        assert_eq!(state["productionKeys"].as_array().unwrap().len(), 6);
        assert_eq!(state["actions"].as_array().unwrap().len(), 8);
        assert_eq!(state["traits"].as_array().unwrap().len(), 6);
        assert_eq!(state["kinds"]["merge"]["action"], "merge");
        assert_eq!(state["kinds"]["merge"]["traits"], json!(["reversible"]));
        assert_eq!(state["kinds"]["merge"]["undo"], "reversible");
        assert_eq!(state["kinds"]["deploy"]["effect"], "production");
        assert_eq!(state["kinds"]["deploy"]["risk"], "high");
        assert_eq!(state["kinds"]["delete"]["warning"], "noUndo");
        assert_eq!(state["kinds"]["send"]["traits"], json!(["irreversible", "external"]));
        assert_eq!(state["kinds"]["draft"]["effect"], "unsent");
        assert_eq!(state["kinds"]["read"]["effect"], "readsOnly");
        assert_eq!(state["kinds"]["widget"]["effect"], "external");
        assert_eq!(state["sql"]["target"], "project_id=abc");
        assert_eq!(state["sql"]["none"], null);
        assert_eq!(state["always"]["offered"], true);
        assert_eq!(state["always"]["decided"], false);
        assert_eq!(state["always"]["undeclared"], false);
        assert_eq!(state["phase"]["asking"], "asking");
        assert_eq!(state["phase"]["ran"], "ran");
        assert_eq!(state["phase"]["lapsed"], "lapsed");
        assert_eq!(state["phase"]["none"], null);
        assert_eq!(state["ended"]["pending"], null);
        assert_eq!(state["ended"]["expired"], 1_699_999_999_000_i64);
        assert_eq!(state["email"]["key"], "approval.email.title.sendMore");
        assert_eq!(state["email"]["more"], 2);
        assert_eq!(state["draft"]["key"], "approval.email.title.draftReply");
        assert_eq!(state["text"]["key"], "comment");
        assert_eq!(state["text"]["text"], "Longer text here");
        assert_eq!(state["target"]["repo"], "acme/loja #45");
        assert_eq!(state["target"]["channel"], "#infra");
        assert_eq!(state["target"]["none"], null);
        assert_eq!(state["place"], "acme/loja");
        assert_eq!(state["card"]["marked"], "acme/loja");
        assert_eq!(state["card"]["named"], "acme/loja · GitHub");
        assert_eq!(state["card"]["builtin"], null);
        assert_eq!(state["detail"]["connector"], "acme/loja");
        assert_eq!(state["detail"]["email"], "ana@acme.com, bia@acme.com, caio@acme.com · Hello");
        assert_eq!(state["detail"]["values"], "acme/loja");
        assert_eq!(state["change"]["kind"], "description");
        assert_eq!(state["change"]["key"], "body");
        assert_eq!(state["change"]["none"], null);
        assert_eq!(state["warning"]["warning"], "production");
        assert_eq!(state["warning"]["tone"], "warn");
        assert_eq!(state["steps"]["before"], 1);
        assert_eq!(state["steps"]["after"], 3);
        assert_eq!(state["line"], "merge · reversible");
        assert_eq!(state["summary"][0]["key"], "actions");
    }
}
