#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/agent-setup.ts` and `lib/agent-facts.ts` (Apache 2.0): an agent's "who
//! thinks" and autonomy, and a teammate's private agent seen by its facts.
//!
//! The setup an agent's saved "who thinks" and autonomy say for a computer brain; whether a change takes the AI or only its
//! autonomy; who takes it all first, then only the autonomy, then who already has it, then who can't; the agents "all"
//! picks; how a "use" went (thought with it, autonomy only, unchanged); an autonomy's key and its change's words; the line
//! under an agent (what it thinks with now, what it keeps, that it already thinks so, or why it can't, then the autonomy);
//! and the setup a new agent starts with (the API's model while it is usable, with its key where the person sees it, or a
//! plan on the person's own computer with room for one more agent). Its facts: whether a teammate's private agent shows
//! its facts only; this month's usage as facts (who thinks for it, runs, tokens, budget as a percent, last activity); the
//! usage card's title key; who made it and when; and the locked block's words.
//!
//! Words reuse `bdots_routine_view::Words`; the model's "automatic" reuses `bdots_providers::is_auto`, and the numbers
//! `bdots_localfmt` (short tokens, percent, relative time, short date). Times are epoch milliseconds. Only `botInsights`
//! uses this.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::bdots_localfmt::{format_percent, format_short_date, format_tokens_short, ms_to_iso, relative_time};
use crate::bdots_routine_view::Words;

/// A new agent's Autonomia when nobody chose one, as the engine's `DEFAULT_MISSION_COMMAND_APPROVAL`.
pub const DEFAULT_AUTONOMY: &str = "low_risk_auto";

/// The setup an agent's "who thinks" and autonomy say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentSetup {
    pub brain: String,
    pub machine_id: String,
    pub account: Option<String>,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub speed: Option<String>,
    pub context_tokens: Option<i64>,
    pub only_owner: bool,
    pub autonomy: Option<String>,
}

/// An agent's saved "who thinks", as its page holds it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrainView {
    pub brain: String,
    /// None: the API's model, not a computer.
    pub machine_id: Option<String>,
    pub account: Option<String>,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub speed: Option<String>,
    /// Its speed applies to what it thinks with now.
    pub speed_fits: bool,
    pub context_tokens: Option<i64>,
    pub only_owner: bool,
    pub autonomy: Option<String>,
}

/// What an agent keeps when it takes a setup.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keeps {
    /// The account it keeps using; none: its own sign-in.
    pub account: Option<String>,
}

/// One agent's answer to a setup.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetupResult {
    pub agent_id: String,
    /// `applied`, `skipped`, `same` or a refusal.
    pub status: String,
    /// The autonomy it changed, from and to.
    pub autonomy: Option<(String, String)>,
    pub keeps: Option<Keeps>,
    /// `not_allowed`, `admins_only`, `account_owner`, `account_single`, `other_computer`, `model_missing`.
    pub reason: Option<String>,
    pub params: Value,
}

/// An account a new agent could use, as its setup offers it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewAccount {
    pub id: String,
    pub label: String,
    pub named: bool,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub mine: bool,
    /// The account has room for one more agent.
    pub free: bool,
    pub provider: String,
}

/// A new agent's saved choice, as the server offers it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewSetup {
    pub brain: String,
    pub model: Option<String>,
    pub key: Option<String>,
    pub context_tokens: Option<i64>,
    pub autonomy: Option<String>,
    pub machine_id: Option<String>,
    pub computer_name: Option<String>,
    pub account: Option<NewAccount>,
    /// The computer signs in for it.
    pub own_sign_in: bool,
    pub effort: Option<String>,
}

/// What a new agent saves as its "who thinks" once it exists.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrainInput {
    pub brain: String,
    pub account: Option<String>,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub context_tokens: Option<i64>,
}

/// The account a new agent starts on, as its setup saves it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartAccount {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub named: bool,
    pub email: Option<String>,
    pub plan: Option<String>,
    pub mine: bool,
    pub provider: String,
}

/// The setup a new agent starts with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum NewStart {
    Model {
        model: String,
        key: Option<String>,
        context_tokens: Option<i64>,
        autonomy: Option<String>,
    },
    Computer {
        brain: String,
        machine_id: String,
        computer: String,
        account: Option<StartAccount>,
        input: BrainInput,
        autonomy: Option<String>,
    },
    #[default]
    None,
}

impl NewStart {
    /// The setup as the client sends it.
    pub fn to_json(&self) -> Value {
        match self {
            NewStart::Model { model, key, context_tokens, autonomy } => json!({
                "brain": "model",
                "model": model,
                "key": key,
                "contextTokens": context_tokens,
                "autonomy": autonomy,
            }),
            NewStart::Computer { brain, machine_id, computer, account, input, autonomy } => json!({
                "brain": brain,
                "machineId": machine_id,
                "computer": computer,
                "account": account.as_ref().map(|account| json!({
                    "id": account.id,
                    "kind": account.kind,
                    "label": account.label,
                    "named": account.named,
                    "email": account.email,
                    "plan": account.plan,
                    "mine": account.mine,
                    "keyHint": null,
                    "provider": account.provider,
                })),
                "input": {
                    "brain": input.brain,
                    "account": input.account,
                    "model": input.model,
                    "effort": input.effort,
                    "contextTokens": input.context_tokens,
                },
                "autonomy": autonomy,
            }),
            NewStart::None => Value::Null,
        }
    }
}

/// A fact's value: a text to show, or a key to say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FactValue {
    Text(String),
    Key(&'static str),
}

/// One fact on a private agent's page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    /// `thinks`, `runs`, `tokens`, `budget` or `last`.
    pub key: &'static str,
    pub value: FactValue,
}

fn words(key: &str) -> Words {
    Words { key: key.to_owned(), values: BTreeMap::new(), fallback: None }
}

fn words_with(key: &str, values: BTreeMap<String, String>) -> Words {
    Words { key: key.to_owned(), values, fallback: None }
}

fn named(key: &str, name: &str) -> Words {
    let mut values = BTreeMap::new();
    values.insert("name".to_owned(), name.to_owned());
    words_with(key, values)
}

fn param<'a>(params: &'a Value, key: &str) -> Option<&'a str> {
    params.get(key).and_then(Value::as_str)
}

/// The setup an agent's saved "who thinks" and autonomy say, for a computer brain.
pub fn setup_of_brain(view: &BrainView) -> Option<AgentSetup> {
    if view.brain == "model" {
        return None;
    }
    let machine_id = view.machine_id.clone()?;
    Some(AgentSetup {
        brain: view.brain.clone(),
        machine_id,
        account: view.account.clone(),
        model: view.model.clone(),
        effort: view.effort.clone(),
        speed: view.speed.clone().filter(|_| view.speed_fits),
        context_tokens: view.context_tokens,
        only_owner: view.only_owner,
        autonomy: view.autonomy.clone(),
    })
}

/// It changes: it takes the AI, or its Autonomia (even where its AI can't change).
pub fn changes(result: &SetupResult) -> bool {
    result.status == "applied" || result.autonomy.is_some()
}

fn rank(result: &SetupResult) -> u8 {
    if !changes(result) {
        return if result.status == "same" { 2 } else { 3 };
    }
    if result.status == "skipped" { 1 } else { 0 }
}

/// Who takes it all first, then only the autonomy, then who already has it, then who can't; each group in the order asked.
pub fn sorted_results(results: &[SetupResult]) -> Vec<SetupResult> {
    let mut sorted: Vec<SetupResult> = results.to_vec();
    sorted.sort_by_key(rank);
    sorted
}

/// The agents "all" picks: those that change.
pub fn takers(results: &[SetupResult]) -> Vec<String> {
    results.iter().filter(|result| changes(result)).map(|result| result.agent_id.clone()).collect()
}

/// After "use": how many think with the setup now, how many took only its autonomy, how many didn't change.
pub fn setup_outcome(results: &[SetupResult], asked: i64) -> (i64, i64, i64) {
    let done = results.iter().filter(|result| result.status != "skipped").count() as i64;
    let autonomy_only =
        results.iter().filter(|result| result.status == "skipped" && result.autonomy.is_some()).count() as i64;
    (done, autonomy_only, asked - done - autonomy_only)
}

/// An autonomy's key.
pub fn autonomy_key(autonomy: &str) -> String {
    format!("missions.commandApproval.{autonomy}")
}

/// "Autonomy: doesn't ask", the last of a setup's words: its value is the autonomy's own key.
pub fn autonomy_words(autonomy: &str) -> Words {
    let mut values = BTreeMap::new();
    values.insert("value".to_owned(), autonomy_key(autonomy));
    words_with("missions.commandApproval.changed", values)
}

/// The line under an agent: what it thinks with now, what it keeps, that it already thinks so, or why it can't.
pub fn setup_result_words(result: &SetupResult, now: &str, owner: Option<&str>) -> Words {
    if result.status == "same" {
        return words("agentPage.work.brain.copy.same");
    }
    if result.status == "applied" {
        return match &result.keeps {
            None => {
                let mut values = BTreeMap::new();
                values.insert("brain".to_owned(), now.to_owned());
                words_with("agentPage.work.brain.copy.now", values)
            }
            Some(Keeps { account: Some(account) }) => {
                let mut values = BTreeMap::new();
                values.insert("account".to_owned(), account.clone());
                words_with("agentPage.work.brain.copy.keeps", values)
            }
            Some(Keeps { account: None }) => words("agentPage.work.brain.copy.keepsOwn"),
        };
    }
    match result.reason.as_deref() {
        Some("not_allowed") => match owner {
            Some(owner) => named("agentPage.work.brain.copy.reasons.not_allowed", owner),
            None => words("agentPage.work.brain.copy.reasons.not_allowedNobody"),
        },
        Some("admins_only") => words("agentPage.work.brain.copy.reasons.admins_only"),
        Some("account_owner") => match param(&result.params, "owner") {
            Some(owner) => named("agentPage.work.brain.copy.reasons.account_ownerOf", owner),
            None => words("agentPage.work.brain.copy.reasons.account_owner"),
        },
        Some("account_single") => {
            let mut values = BTreeMap::new();
            values.insert("agent".to_owned(), param(&result.params, "agent").unwrap_or("").to_owned());
            words_with("agentPage.work.brain.copy.reasons.account_single", values)
        }
        Some("other_computer") => match param(&result.params, "computer") {
            Some(computer) => named("agentPage.work.brain.copy.reasons.other_computer", computer),
            None => words("agentPage.work.brain.copy.reasons.other_computerNone"),
        },
        Some("model_missing") => {
            let mut values = BTreeMap::new();
            values.insert("plan".to_owned(), param(&result.params, "plan").unwrap_or("").to_owned());
            values.insert("model".to_owned(), param(&result.params, "model").unwrap_or("").to_owned());
            words_with("agentPage.work.brain.copy.reasons.model_missing", values)
        }
        _ => words("agentPage.work.brain.copy.reasons.failed"),
    }
}

/// The setup a new agent starts with, where it can think for it.
pub fn new_agent_start(
    setup: Option<&NewSetup>,
    owner_is_me: bool,
    admin: bool,
    usable: &[String],
    keys: &[String],
) -> Option<NewStart> {
    let setup = setup?;
    let autonomy = setup.autonomy.clone().filter(|_| owner_is_me || admin);
    if setup.brain == "model" {
        let model = setup.model.clone()?;
        let ok = if crate::bdots_providers::is_auto(Some(&model)) {
            !usable.is_empty()
        } else {
            usable.iter().any(|known| known == &model)
        };
        if !ok {
            return None;
        }
        let key = setup.key.clone().filter(|key| keys.iter().any(|known| known == key));
        return Some(NewStart::Model { model, key, context_tokens: setup.context_tokens, autonomy });
    }
    if !owner_is_me {
        return None;
    }
    let machine_id = setup.machine_id.clone()?;
    let computer = setup.computer_name.clone()?;
    let room = match &setup.account {
        Some(account) => account.mine && account.free,
        None => setup.own_sign_in,
    };
    if !room {
        return None;
    }
    let account = setup.account.as_ref().map(|account| StartAccount {
        id: account.id.clone(),
        kind: setup.brain.clone(),
        label: account.label.clone(),
        named: account.named,
        email: account.email.clone(),
        plan: account.plan.clone(),
        mine: account.mine,
        provider: account.provider.clone(),
    });
    Some(NewStart::Computer {
        brain: setup.brain.clone(),
        machine_id,
        computer,
        input: BrainInput {
            brain: setup.brain.clone(),
            account: setup.account.as_ref().map(|account| account.id.clone()),
            model: setup.model.clone(),
            effort: setup.effort.clone(),
            context_tokens: setup.context_tokens,
        },
        account,
        autonomy,
    })
}

/// A teammate's private agent seen by its facts alone.
pub fn sees_facts_only(facts_only: Option<bool>) -> bool {
    facts_only == Some(true)
}

/// This month's usage on a facts page: who thinks for it, runs, tokens, budget as a percent, last activity.
pub fn agent_usage_facts(
    locale: &str,
    now: i64,
    thinks: Option<&str>,
    runs: i64,
    tokens: i64,
    budget_percent: f64,
    last_at: Option<i64>,
) -> Vec<Fact> {
    let mut facts = Vec::new();
    if let Some(thinks) = thinks {
        facts.push(Fact { key: "thinks", value: FactValue::Text(thinks.to_owned()) });
    }
    facts.push(Fact { key: "runs", value: FactValue::Text(runs.to_string()) });
    facts.push(Fact { key: "tokens", value: FactValue::Text(format_tokens_short(locale, tokens as f64)) });
    facts.push(Fact { key: "budget", value: FactValue::Text(format_percent(locale, budget_percent)) });
    facts.push(Fact {
        key: "last",
        value: match last_at {
            Some(at) => FactValue::Text(relative_time(locale, &ms_to_iso(at), &ms_to_iso(now))),
            None => FactValue::Key("agentPage.facts.never"),
        },
    });
    facts
}

/// "Usage in November": the facts page's usage card title key.
pub fn usage_title_key() -> &'static str {
    "agentPage.facts.usage"
}

/// Who made it and when ("Ada, Nov 13"), or only when when its maker is gone.
pub fn created_text(locale: &str, created_at: i64, created_by: Option<&str>) -> String {
    let date = format_short_date(locale, &ms_to_iso(created_at), false);
    match created_by {
        Some(name) => format!("{name}, {date}"),
        None => date,
    }
}

/// The locked block's words: its workings stay with its owner, else with whoever edits it and the admins.
pub fn locked_words(owner: Option<&str>) -> Words {
    match owner {
        Some(owner) => named("agentPage.facts.locked", owner),
        None => words("agentPage.facts.lockedNoOwner"),
    }
}

fn words_json(words: &Words) -> Value {
    json!({ "key": words.key, "values": words.values, "fallback": words.fallback })
}

fn fact_json(fact: &Fact) -> Value {
    match &fact.value {
        FactValue::Text(text) => json!({ "key": fact.key, "text": text, "keyValue": null }),
        FactValue::Key(key) => json!({ "key": fact.key, "text": null, "keyValue": key }),
    }
}

fn setup_json(setup: &AgentSetup) -> Value {
    json!({
        "brain": setup.brain,
        "machineId": setup.machine_id,
        "account": setup.account,
        "model": setup.model,
        "effort": setup.effort,
        "speed": setup.speed,
        "contextTokens": setup.context_tokens,
        "onlyOwner": setup.only_owner,
        "autonomy": setup.autonomy,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let now = 1_700_000_000_000;
    let view_of_brain = BrainView {
        brain: "claude_code".to_owned(),
        machine_id: Some("m1".to_owned()),
        account: Some("a1".to_owned()),
        model: Some("opus".to_owned()),
        effort: Some("high".to_owned()),
        speed: Some("fast".to_owned()),
        speed_fits: true,
        context_tokens: Some(200_000),
        only_owner: true,
        autonomy: Some(DEFAULT_AUTONOMY.to_owned()),
    };
    let no_speed = BrainView { speed_fits: false, ..view_of_brain.clone() };
    let model_view = BrainView { brain: "model".to_owned(), machine_id: None, ..BrainView::default() };
    let applied = SetupResult { agent_id: "a1".to_owned(), status: "applied".to_owned(), ..SetupResult::default() };
    let kept = SetupResult {
        agent_id: "a2".to_owned(),
        status: "applied".to_owned(),
        keeps: Some(Keeps { account: Some("Pro".to_owned()) }),
        ..SetupResult::default()
    };
    let kept_own = SetupResult {
        agent_id: "a3".to_owned(),
        status: "applied".to_owned(),
        keeps: Some(Keeps::default()),
        ..SetupResult::default()
    };
    let same = SetupResult { agent_id: "a4".to_owned(), status: "same".to_owned(), ..SetupResult::default() };
    let autonomy_only = SetupResult {
        agent_id: "a5".to_owned(),
        status: "skipped".to_owned(),
        autonomy: Some(("low_risk_auto".to_owned(), "ask".to_owned())),
        ..SetupResult::default()
    };
    let denied = SetupResult {
        agent_id: "a6".to_owned(),
        status: "denied".to_owned(),
        reason: Some("not_allowed".to_owned()),
        ..SetupResult::default()
    };
    let owner_denied = SetupResult {
        agent_id: "a7".to_owned(),
        status: "denied".to_owned(),
        reason: Some("account_owner".to_owned()),
        params: json!({ "owner": "ada@acme.com" }),
        ..SetupResult::default()
    };
    let single = SetupResult {
        agent_id: "a8".to_owned(),
        status: "denied".to_owned(),
        reason: Some("account_single".to_owned()),
        params: json!({ "agent": "Atlas" }),
        ..SetupResult::default()
    };
    let other_computer = SetupResult {
        agent_id: "a9".to_owned(),
        status: "denied".to_owned(),
        reason: Some("other_computer".to_owned()),
        params: json!({ "computer": "Mac" }),
        ..SetupResult::default()
    };
    let missing = SetupResult {
        agent_id: "a10".to_owned(),
        status: "denied".to_owned(),
        reason: Some("model_missing".to_owned()),
        params: json!({ "plan": "Claude Pro", "model": "Opus" }),
        ..SetupResult::default()
    };
    let admins = SetupResult {
        agent_id: "a11".to_owned(),
        status: "denied".to_owned(),
        reason: Some("admins_only".to_owned()),
        ..SetupResult::default()
    };
    let failed = SetupResult {
        agent_id: "a12".to_owned(),
        status: "denied".to_owned(),
        reason: Some("x".to_owned()),
        ..SetupResult::default()
    };
    let results = vec![
        applied.clone(),
        kept.clone(),
        kept_own.clone(),
        same.clone(),
        autonomy_only.clone(),
        denied.clone(),
        owner_denied.clone(),
        single.clone(),
        other_computer.clone(),
        missing.clone(),
        admins.clone(),
        failed.clone(),
    ];
    let account = NewAccount {
        id: "a1".to_owned(),
        label: "Claude Pro".to_owned(),
        named: true,
        email: Some("ada@acme.com".to_owned()),
        plan: Some("Pro".to_owned()),
        mine: true,
        free: true,
        provider: "anthropic".to_owned(),
    };
    let computer_setup = NewSetup {
        brain: "claude_code".to_owned(),
        model: Some("opus".to_owned()),
        context_tokens: Some(200_000),
        autonomy: Some(DEFAULT_AUTONOMY.to_owned()),
        machine_id: Some("m1".to_owned()),
        computer_name: Some("Mac".to_owned()),
        account: Some(account.clone()),
        own_sign_in: false,
        effort: Some("high".to_owned()),
        ..NewSetup::default()
    };
    let model_setup = NewSetup {
        brain: "model".to_owned(),
        model: Some("auto".to_owned()),
        key: Some("k1".to_owned()),
        context_tokens: Some(400_000),
        autonomy: Some(DEFAULT_AUTONOMY.to_owned()),
        ..NewSetup::default()
    };
    let usable = vec!["gpt-5".to_owned()];
    let keys = vec!["k1".to_owned()];
    let start_model = new_agent_start(Some(&model_setup), true, false, &usable, &keys);
    let start_computer = new_agent_start(Some(&computer_setup), true, false, &usable, &keys);
    let not_owner = new_agent_start(Some(&computer_setup), false, false, &usable, &keys);
    let no_room = new_agent_start(
        Some(&NewSetup { account: Some(NewAccount { free: false, ..account.clone() }), ..computer_setup.clone() }),
        true,
        false,
        &usable,
        &keys,
    );
    let facts = agent_usage_facts("en-US", now, Some("Opus"), 12, 12_000, 45.0, Some(now - 300_000));
    let facts_quiet = agent_usage_facts("en-US", now, None, 0, 0, 0.0, None);
    let created_at = now - 30 * 86_400_000;
    json!({
        "headline": format!("{} results · {} facts", results.len(), facts.len()),
        "tone": "accent",
        "icon": "brain.head.profile",
        "defaultAutonomy": DEFAULT_AUTONOMY,
        "setup": {
            "computer": setup_of_brain(&view_of_brain).as_ref().map(setup_json),
            "noSpeed": setup_of_brain(&no_speed).as_ref().map(setup_json),
            "model": setup_of_brain(&model_view).as_ref().map(setup_json),
        },
        "results": {
            "changes": [changes(&applied), changes(&autonomy_only), changes(&same)],
            "sorted": sorted_results(&results).iter().map(|result| result.agent_id.clone()).collect::<Vec<_>>(),
            "takers": takers(&results),
            "outcome": {
                "done": setup_outcome(&results, 12).0,
                "autonomyOnly": setup_outcome(&results, 12).1,
                "missed": setup_outcome(&results, 12).2,
            },
            "words": {
                "same": words_json(&setup_result_words(&same, "Opus", None)),
                "now": words_json(&setup_result_words(&applied, "Opus", None)),
                "keeps": words_json(&setup_result_words(&kept, "Opus", None)),
                "keepsOwn": words_json(&setup_result_words(&kept_own, "Opus", None)),
                "notAllowed": words_json(&setup_result_words(&denied, "Opus", Some("Ada"))),
                "notAllowedNobody": words_json(&setup_result_words(&denied, "Opus", None)),
                "admins": words_json(&setup_result_words(&admins, "Opus", None)),
                "ownerOf": words_json(&setup_result_words(&owner_denied, "Opus", None)),
                "single": words_json(&setup_result_words(&single, "Opus", None)),
                "otherComputer": words_json(&setup_result_words(&other_computer, "Opus", None)),
                "missing": words_json(&setup_result_words(&missing, "Opus", None)),
                "failed": words_json(&setup_result_words(&failed, "Opus", None)),
            },
        },
        "autonomy": {
            "name": autonomy_key(DEFAULT_AUTONOMY),
            "words": words_json(&autonomy_words(DEFAULT_AUTONOMY)),
        },
        "start": {
            "model": start_model.as_ref().map(NewStart::to_json),
            "computer": start_computer.as_ref().map(NewStart::to_json),
            "notOwner": not_owner.as_ref().map(NewStart::to_json),
            "noRoom": no_room.as_ref().map(NewStart::to_json),
        },
        "facts": {
            "sees": [sees_facts_only(Some(true)), sees_facts_only(None)],
            "title": usage_title_key(),
            "list": facts.iter().map(fact_json).collect::<Vec<_>>(),
            "quiet": facts_quiet.iter().map(fact_json).collect::<Vec<_>>(),
            "created": {
                "named": created_text("en-US", created_at, Some("Ada")),
                "anonymous": created_text("en-US", created_at, None),
            },
            "locked": {
                "owner": words_json(&locked_words(Some("Ada"))),
                "nobody": words_json(&locked_words(None)),
            },
        },
        "line": format!("{} · {}", DEFAULT_AUTONOMY, usage_title_key()),
        "summary": [
            { "key": "results", "value": results.len().to_string() },
            { "key": "facts", "value": facts.len().to_string() },
            { "key": "autonomy", "value": DEFAULT_AUTONOMY.to_owned() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(agent_id: &str, status: &str) -> SetupResult {
        SetupResult { agent_id: agent_id.to_owned(), status: status.to_owned(), ..SetupResult::default() }
    }

    #[test]
    fn the_setup_and_the_results() {
        // the setup a saved "who thinks" says, for a computer brain
        let view = BrainView {
            brain: "claude_code".to_owned(),
            machine_id: Some("m1".to_owned()),
            account: Some("a1".to_owned()),
            model: Some("opus".to_owned()),
            effort: Some("high".to_owned()),
            speed: Some("fast".to_owned()),
            speed_fits: true,
            context_tokens: Some(200_000),
            only_owner: true,
            autonomy: Some(DEFAULT_AUTONOMY.to_owned()),
        };
        let setup = setup_of_brain(&view).unwrap_or_default();
        assert_eq!((setup.brain.as_str(), setup.machine_id.as_str()), ("claude_code", "m1"));
        assert_eq!(setup.speed.as_deref(), Some("fast"));
        assert_eq!(setup.autonomy.as_deref(), Some("low_risk_auto"));
        assert_eq!(
            setup_of_brain(&BrainView { speed_fits: false, ..view.clone() }).and_then(|setup| setup.speed),
            None
        );
        assert_eq!(setup_of_brain(&BrainView { brain: "model".to_owned(), ..view.clone() }), None);
        assert_eq!(setup_of_brain(&BrainView { machine_id: None, ..view.clone() }), None);
        // what changes, and the order
        let applied = result("a1", "applied");
        let skipped = SetupResult { autonomy: Some(("a".to_owned(), "b".to_owned())), ..result("a2", "skipped") };
        let same = result("a3", "same");
        let denied = result("a4", "denied");
        assert!(changes(&applied));
        assert!(changes(&skipped));
        assert!(!changes(&same));
        assert!(!changes(&denied));
        let results = vec![denied.clone(), same.clone(), skipped.clone(), applied.clone()];
        assert_eq!(
            sorted_results(&results).iter().map(|result| result.agent_id.as_str()).collect::<Vec<_>>(),
            ["a1", "a2", "a3", "a4"]
        );
        assert_eq!(takers(&results), ["a1", "a2"]);
        assert_eq!(setup_outcome(&results, 6), (3, 1, 2));
        // an autonomy's key and words
        assert_eq!(autonomy_key(DEFAULT_AUTONOMY), "missions.commandApproval.low_risk_auto");
        let autonomy = autonomy_words(DEFAULT_AUTONOMY);
        assert_eq!(autonomy.key, "missions.commandApproval.changed");
        assert_eq!(autonomy.values.get("value").map(String::as_str), Some("missions.commandApproval.low_risk_auto"));
        // the line under an agent
        assert_eq!(setup_result_words(&same, "Opus", None).key, "agentPage.work.brain.copy.same");
        let now_words = setup_result_words(&applied, "Opus", None);
        assert_eq!(now_words.key, "agentPage.work.brain.copy.now");
        assert_eq!(now_words.values.get("brain").map(String::as_str), Some("Opus"));
        let keeps = SetupResult { keeps: Some(Keeps { account: Some("Pro".to_owned()) }), ..applied.clone() };
        assert_eq!(setup_result_words(&keeps, "Opus", None).values.get("account").map(String::as_str), Some("Pro"));
        let own = SetupResult { keeps: Some(Keeps::default()), ..applied.clone() };
        assert_eq!(setup_result_words(&own, "Opus", None).key, "agentPage.work.brain.copy.keepsOwn");
        let denied = SetupResult { reason: Some("not_allowed".to_owned()), ..result("a1", "denied") };
        assert_eq!(
            setup_result_words(&denied, "Opus", Some("Ada")).values.get("name").map(String::as_str),
            Some("Ada")
        );
        assert_eq!(
            setup_result_words(&denied, "Opus", None).key,
            "agentPage.work.brain.copy.reasons.not_allowedNobody"
        );
        let admins = SetupResult { reason: Some("admins_only".to_owned()), ..denied.clone() };
        assert_eq!(setup_result_words(&admins, "Opus", None).key, "agentPage.work.brain.copy.reasons.admins_only");
        let owner = SetupResult {
            reason: Some("account_owner".to_owned()),
            params: json!({ "owner": "ada@acme.com" }),
            ..denied.clone()
        };
        assert_eq!(
            setup_result_words(&owner, "Opus", None).values.get("name").map(String::as_str),
            Some("ada@acme.com")
        );
        let single = SetupResult {
            reason: Some("account_single".to_owned()),
            params: json!({ "agent": "Atlas" }),
            ..denied.clone()
        };
        assert_eq!(setup_result_words(&single, "Opus", None).values.get("agent").map(String::as_str), Some("Atlas"));
        let other = SetupResult {
            reason: Some("other_computer".to_owned()),
            params: json!({ "computer": "Mac" }),
            ..denied.clone()
        };
        assert_eq!(setup_result_words(&other, "Opus", None).values.get("computer").map(String::as_str), Some("Mac"));
        let missing = SetupResult {
            reason: Some("model_missing".to_owned()),
            params: json!({ "plan": "Pro", "model": "Opus" }),
            ..denied.clone()
        };
        assert_eq!(setup_result_words(&missing, "Opus", None).values.get("plan").map(String::as_str), Some("Pro"));
        let failed = SetupResult { reason: Some("x".to_owned()), ..denied.clone() };
        assert_eq!(setup_result_words(&failed, "Opus", None).key, "agentPage.work.brain.copy.reasons.failed");
    }

    #[test]
    fn the_new_agent_and_the_facts() {
        // where a new agent can think for it
        let account = NewAccount {
            id: "a1".to_owned(),
            label: "Claude Pro".to_owned(),
            named: true,
            email: Some("ada@acme.com".to_owned()),
            plan: Some("Pro".to_owned()),
            mine: true,
            free: true,
            provider: "anthropic".to_owned(),
        };
        let computer = NewSetup {
            brain: "claude_code".to_owned(),
            model: Some("opus".to_owned()),
            context_tokens: Some(200_000),
            autonomy: Some(DEFAULT_AUTONOMY.to_owned()),
            machine_id: Some("m1".to_owned()),
            computer_name: Some("Mac".to_owned()),
            account: Some(account.clone()),
            own_sign_in: false,
            effort: Some("high".to_owned()),
            ..NewSetup::default()
        };
        let start = new_agent_start(Some(&computer), true, false, &[], &[]).unwrap_or_default();
        match start {
            NewStart::Computer { brain, machine_id, computer: name, account: saved, input, autonomy } => {
                assert_eq!((brain.as_str(), machine_id.as_str(), name.as_str()), ("claude_code", "m1", "Mac"));
                assert_eq!(saved.as_ref().map(|account| account.kind.as_str()), Some("claude_code"));
                assert_eq!(input.effort.as_deref(), Some("high"));
                assert_eq!(autonomy.as_deref(), Some(DEFAULT_AUTONOMY));
            }
            NewStart::Model { .. } | NewStart::None => panic!("expected a computer setup"),
        }
        // only the person's own agent, on their account with room or a sign-in of its own
        assert_eq!(new_agent_start(Some(&computer), false, false, &[], &[]), None);
        assert_eq!(
            new_agent_start(
                Some(&NewSetup { account: Some(NewAccount { free: false, ..account.clone() }), ..computer.clone() }),
                true,
                false,
                &[],
                &[]
            ),
            None
        );
        let own_sign_in = NewSetup { account: None, own_sign_in: true, ..computer.clone() };
        assert!(new_agent_start(Some(&own_sign_in), true, false, &[], &[]).is_some());
        assert_eq!(
            new_agent_start(
                Some(&NewSetup { account: None, own_sign_in: false, ..computer.clone() }),
                true,
                false,
                &[],
                &[]
            ),
            None
        );
        // the API's model while it is usable, with its key where the person sees it
        let model = NewSetup {
            brain: "model".to_owned(),
            model: Some("gpt-5".to_owned()),
            key: Some("k1".to_owned()),
            ..NewSetup::default()
        };
        let usable = vec!["gpt-5".to_owned()];
        match new_agent_start(Some(&model), true, false, &usable, &["k1".to_owned()]).unwrap_or_default() {
            NewStart::Model { model, key, .. } => {
                assert_eq!(model, "gpt-5");
                assert_eq!(key.as_deref(), Some("k1"));
            }
            _ => panic!("expected a model setup"),
        }
        let unknown_key = new_agent_start(Some(&model), true, false, &usable, &["k2".to_owned()]).unwrap_or_default();
        match unknown_key {
            NewStart::Model { key, .. } => assert_eq!(key, None),
            _ => panic!("expected a model setup"),
        }
        assert_eq!(new_agent_start(Some(&model), true, false, &["other".to_owned()], &[]), None);
        let auto = NewSetup { model: Some("auto".to_owned()), ..model.clone() };
        assert!(new_agent_start(Some(&auto), true, false, &usable, &[]).is_some());
        assert_eq!(new_agent_start(Some(&auto), true, false, &[], &[]), None);
        // a new agent's autonomy and the facts
        assert_eq!(new_agent_start(None, true, false, &[], &[]), None);
        assert!(sees_facts_only(Some(true)));
        assert!(!sees_facts_only(None));
        let now = 1_700_000_000_000;
        let facts = agent_usage_facts("en-US", now, Some("Opus"), 12, 12_000, 45.0, Some(now - 300_000));
        assert_eq!(facts.len(), 5);
        assert_eq!(facts[0].key, "thinks");
        assert_eq!(facts[0].value, FactValue::Text("Opus".to_owned()));
        assert_eq!(facts[1].value, FactValue::Text("12".to_owned()));
        assert_eq!(facts[2].value, FactValue::Text("12K".to_owned()));
        assert_eq!(facts[3].value, FactValue::Text("45%".to_owned()));
        assert_eq!(facts[4].value, FactValue::Text("5 min ago".to_owned()));
        let quiet = agent_usage_facts("en-US", now, None, 0, 0, 0.5, None);
        assert_eq!(quiet.len(), 4);
        assert_eq!(quiet[3].value, FactValue::Key("agentPage.facts.never"));
        assert_eq!(usage_title_key(), "agentPage.facts.usage");
        let created = now - 30 * 86_400_000;
        assert_eq!(
            created_text("en-US", created, Some("Ada")),
            format!("Ada, {}", format_short_date("en-US", &ms_to_iso(created), false))
        );
        assert_eq!(created_text("en-US", created, None), format_short_date("en-US", &ms_to_iso(created), false));
        assert_eq!(locked_words(Some("Ada")).values.get("name").map(String::as_str), Some("Ada"));
        assert_eq!(locked_words(None).key, "agentPage.facts.lockedNoOwner");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["defaultAutonomy"], "low_risk_auto");
        assert_eq!(state["setup"]["computer"]["brain"], "claude_code");
        assert_eq!(state["setup"]["computer"]["speed"], "fast");
        assert_eq!(state["setup"]["noSpeed"]["speed"], null);
        assert_eq!(state["setup"]["model"], null);
        assert_eq!(state["results"]["changes"], json!([true, true, false]));
        assert_eq!(state["results"]["sorted"][0], "a1");
        assert_eq!(state["results"]["takers"], json!(["a1", "a2", "a3", "a5"]));
        assert_eq!(state["results"]["outcome"]["done"], 11);
        assert_eq!(state["results"]["outcome"]["autonomyOnly"], 1);
        assert_eq!(state["results"]["outcome"]["missed"], 0);
        assert_eq!(state["results"]["words"]["same"]["key"], "agentPage.work.brain.copy.same");
        assert_eq!(state["results"]["words"]["now"]["values"]["brain"], "Opus");
        assert_eq!(state["results"]["words"]["keeps"]["values"]["account"], "Pro");
        assert_eq!(state["results"]["words"]["keepsOwn"]["key"], "agentPage.work.brain.copy.keepsOwn");
        assert_eq!(state["results"]["words"]["notAllowed"]["values"]["name"], "Ada");
        assert_eq!(
            state["results"]["words"]["notAllowedNobody"]["key"],
            "agentPage.work.brain.copy.reasons.not_allowedNobody"
        );
        assert_eq!(state["results"]["words"]["ownerOf"]["values"]["name"], "ada@acme.com");
        assert_eq!(state["results"]["words"]["single"]["values"]["agent"], "Atlas");
        assert_eq!(state["results"]["words"]["otherComputer"]["values"]["computer"], "Mac");
        assert_eq!(state["results"]["words"]["missing"]["values"]["plan"], "Claude Pro");
        assert_eq!(state["autonomy"]["name"], "missions.commandApproval.low_risk_auto");
        assert_eq!(state["autonomy"]["words"]["key"], "missions.commandApproval.changed");
        assert_eq!(state["start"]["model"]["brain"], "model");
        assert_eq!(state["start"]["model"]["model"], "auto");
        assert_eq!(state["start"]["model"]["key"], "k1");
        assert_eq!(state["start"]["computer"]["machineId"], "m1");
        assert_eq!(state["start"]["computer"]["account"]["kind"], "claude_code");
        assert_eq!(state["start"]["computer"]["input"]["effort"], "high");
        assert_eq!(state["start"]["notOwner"], null);
        assert_eq!(state["start"]["noRoom"], null);
        assert_eq!(state["facts"]["sees"], json!([true, false]));
        assert_eq!(state["facts"]["title"], "agentPage.facts.usage");
        assert_eq!(state["facts"]["list"].as_array().unwrap().len(), 5);
        assert_eq!(state["facts"]["list"][2]["text"], "12K");
        assert_eq!(state["facts"]["quiet"][3]["keyValue"], "agentPage.facts.never");
        assert_eq!(state["facts"]["locked"]["owner"]["values"]["name"], "Ada");
        assert_eq!(state["facts"]["locked"]["nobody"]["key"], "agentPage.facts.lockedNoOwner");
        assert_eq!(state["summary"][0]["key"], "results");
    }
}
