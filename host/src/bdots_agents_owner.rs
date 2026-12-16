#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/agent-owner.ts` and `lib/agents-bulk.ts` (Apache 2.0): who answers for an
//! agent, and many agents changed at once.
//!
//! Who answers for an agent: a person, a role (whoever holds it at the time) or nobody (the admins), from its two ids with
//! the role first and an empty id counting as none; whether it has someone accountable; whether a person answers for it as
//! its owner or by holding its role; whether this person does (the server's word first); the picker's value (a person's id,
//! `role:<id>`, or the picker's own "nobody"); what a save sends for a picked value (a role clears the person, a person or
//! nobody the role); the role a value names; the workspace's roles an agent may answer to (custom, without
//! `administrator`, as with no owner the admins already decide); and the owner's name.
//!
//! Many agents at once: the picked agents split by who may change them; what puts each back on who answered for it, in
//! its sector at its place (lowest places first), or on its AI; agents that go back to the same setup in one call each;
//! the owner patch an agent's PATCH takes; how a Desfazer's setups went (its AI back in every part, else `partial` where
//! something else did, else `failed`); what a new owner did, its sentence's key, ids and owner; a Desfazer's toasts (all
//! back, some back, the ones that didn't and the ones back but for their AI); and a Desfazer after a new owner (each agent
//! back on its owner, then on the AI the owner change moved).
//!
//! Reuses `bdots_team_board`'s groups and `group_of`. Only `botInsights` uses this.

use serde_json::{Value, json};

use crate::bdots_team_board::{AgentGroup, group_of};

/// A picker's value for a role (a person's is their id).
pub const ROLE_OWNER_PREFIX: &str = "role:";

/// Who answers for an agent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AgentOwner {
    Person(String),
    Role(String),
    #[default]
    None,
}

impl AgentOwner {
    /// The kind the owner is drawn and read by.
    pub fn kind(&self) -> &'static str {
        match self {
            AgentOwner::Person(_) => "person",
            AgentOwner::Role(_) => "role",
            AgentOwner::None => "none",
        }
    }
}

/// What an agent says about who answers for it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnerFacts {
    /// The agent's id (for the bulk changes).
    pub id: String,
    pub owner_user_id: Option<String>,
    /// Absent from older servers.
    pub owner_role_id: Option<String>,
    /// The server says this person owns it.
    pub owns: bool,
}

/// Who answers for an agent, in a bulk change: a person, a role, or nobody (both none).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OwnerChange {
    pub agent_id: String,
    pub owner_user_id: Option<String>,
    pub owner_role_id: Option<String>,
}

/// An agent's sector (none: no group), at `index` among its agents (the end without one).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SectorChange {
    pub agent_id: String,
    pub group_id: Option<String>,
    pub index: Option<i64>,
}

/// An agent's AI, as the setup that puts it back.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetupChange {
    pub agent_id: String,
    pub setup: Value,
}

/// What a bulk action carries: a new owner (and the moves it made), a sector, or a setup.
#[derive(Clone, Debug, PartialEq)]
pub enum BulkAction {
    Owner { changes: Vec<OwnerChange>, setups: Vec<SetupChange> },
    Sector { changes: Vec<SectorChange> },
    Setups { changes: Vec<SetupChange> },
}

impl BulkAction {
    /// The action as the client sends it.
    pub fn to_json(&self) -> Value {
        match self {
            BulkAction::Owner { changes, setups } => json!({
                "type": "owner",
                "changes": changes.iter().map(owner_change_json).collect::<Vec<_>>(),
                "setups": setups.iter().map(setup_change_json).collect::<Vec<_>>(),
            }),
            BulkAction::Sector { changes } => {
                json!({ "type": "sector", "changes": changes.iter().map(sector_change_json).collect::<Vec<_>>() })
            }
            BulkAction::Setups { changes } => {
                json!({ "type": "setups", "changes": changes.iter().map(setup_change_json).collect::<Vec<_>>() })
            }
        }
    }
}

/// The agents a change reached, and the ones it didn't.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BulkResult {
    pub done: Vec<String>,
    pub failed: Vec<String>,
    /// A Desfazer: the ones back but for their AI.
    pub partial: Vec<String>,
    /// A new owner: the AI it moved, each agent's from before.
    pub ai_moved: Vec<SetupChange>,
    /// A new owner: the ones it sent to the API, their plan not the new owner's.
    pub on_api: Vec<String>,
    /// The first refusal, for its words.
    pub error: Option<String>,
}

/// What came back from a setup change, where the call failed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetupResult {
    pub agent_id: String,
    /// `applied`, `skipped` or another status.
    pub status: String,
    /// Its Autonomia came back.
    pub autonomy: bool,
    /// Its AI still differs from the setup asked for.
    pub differs: bool,
    /// The setup that puts it back.
    pub before: Option<Value>,
}

/// A workspace role an agent may answer to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoleChoice {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub permissions: Vec<String>,
}

fn present(value: &Option<String>) -> bool {
    value.as_deref().is_some_and(|id| !id.is_empty())
}

/// Who answers for an agent: its role first, else its person, else nobody.
pub fn agent_owner_of(facts: &OwnerFacts) -> AgentOwner {
    if present(&facts.owner_role_id) {
        AgentOwner::Role(facts.owner_role_id.clone().unwrap_or_default())
    } else if present(&facts.owner_user_id) {
        AgentOwner::Person(facts.owner_user_id.clone().unwrap_or_default())
    } else {
        AgentOwner::None
    }
}

/// It has someone accountable: a person or a role.
pub fn has_agent_owner(facts: &OwnerFacts) -> bool {
    present(&facts.owner_user_id) || present(&facts.owner_role_id)
}

/// Whether this person answers for the agent: its owner, or holding its owner role.
pub fn owns_agent_as(facts: &OwnerFacts, user_id: &str, role_ids: &[String]) -> bool {
    (present(&facts.owner_user_id) && facts.owner_user_id.as_deref() == Some(user_id))
        || (present(&facts.owner_role_id) && facts.owner_role_id.as_ref().is_some_and(|role| role_ids.contains(role)))
}

/// Whether I answer for the agent, as the server says it, else as its owner by name (an older server).
pub fn owns_agent_me(facts: Option<&OwnerFacts>, me_id: Option<&str>) -> bool {
    facts.is_some_and(|facts| {
        facts.owns
            || me_id.is_some_and(|me_id| {
                !me_id.is_empty() && present(&facts.owner_user_id) && facts.owner_user_id.as_deref() == Some(me_id)
            })
    })
}

/// The picker's value for an agent's owner: a person's id, `role:<id>`, or the picker's own "nobody".
pub fn owner_value_of(facts: &OwnerFacts, none: &str) -> String {
    if present(&facts.owner_role_id) {
        format!("{ROLE_OWNER_PREFIX}{}", facts.owner_role_id.clone().unwrap_or_default())
    } else {
        facts.owner_user_id.clone().filter(|id| !id.is_empty()).unwrap_or_else(|| none.to_owned())
    }
}

/// What a save sends for a picked value: a role clears the person and a person (or nobody) the role.
pub fn owner_patch_of(value: &str, none: &str) -> (Option<String>, Option<String>) {
    if let Some(role) = value.strip_prefix(ROLE_OWNER_PREFIX) {
        return (None, Some(role.to_owned()));
    }
    (if value == none { None } else { Some(value.to_owned()) }, None)
}

/// The role a picked value names, or none for a person or nobody.
pub fn role_of_owner_value(value: &str) -> Option<String> {
    value.strip_prefix(ROLE_OWNER_PREFIX).map(str::to_owned)
}

/// The roles an agent may answer to: the workspace's own, but not one holding `administrator`.
pub fn owner_roles(roles: &[RoleChoice]) -> Vec<RoleChoice> {
    roles
        .iter()
        .filter(|role| {
            role.kind == "custom" && !role.permissions.iter().any(|permission| permission == "administrator")
        })
        .cloned()
        .collect()
}

/// The owner's name: the role's or the person's; none for nobody or one unknown here.
pub fn owner_name_of(facts: &OwnerFacts, people: &[(&str, &str)], roles: &[(&str, &str)]) -> Option<String> {
    if let Some(role) = facts.owner_role_id.as_deref().filter(|role| !role.is_empty()) {
        return roles.iter().find(|(id, _)| *id == role).map(|(_, name)| (*name).to_owned());
    }
    facts
        .owner_user_id
        .as_deref()
        .filter(|person| !person.is_empty())
        .and_then(|person| people.iter().find(|(id, _)| *id == person).map(|(_, name)| (*name).to_owned()))
}

/// Splits the picked agents into the ones the viewer may change and the others, keeping their order.
pub fn split_by_right<T: Clone, F: Fn(&T) -> bool>(agents: &[T], may: F) -> (Vec<T>, Vec<T>) {
    let mut can = Vec::new();
    let mut cannot = Vec::new();
    for agent in agents {
        if may(agent) { can.push(agent.clone()) } else { cannot.push(agent.clone()) }
    }
    (can, cannot)
}

/// What puts each agent back on who answered for it.
pub fn owners_before(agents: &[OwnerFacts]) -> Vec<OwnerChange> {
    agents
        .iter()
        .map(|facts| OwnerChange {
            agent_id: facts.id.clone(),
            owner_user_id: facts.owner_user_id.clone(),
            owner_role_id: facts.owner_role_id.clone(),
        })
        .collect()
}

/// What puts each agent back in its sector, at its place there: lowest places first.
pub fn sectors_before(groups: &[AgentGroup], agent_ids: &[String]) -> Vec<SectorChange> {
    let mut changes: Vec<SectorChange> = agent_ids
        .iter()
        .map(|agent_id| match group_of(groups, agent_id) {
            Some(group) => SectorChange {
                agent_id: agent_id.clone(),
                group_id: Some(group.id.clone()),
                index: group.agent_ids.iter().position(|id| id == agent_id).map(|index| index as i64),
            },
            None => SectorChange { agent_id: agent_id.clone(), group_id: None, index: None },
        })
        .collect();
    changes.sort_by_key(|change| change.index.unwrap_or(-1));
    changes
}

/// The agents a "change AI" changed, each with the setup that puts it back.
pub fn setups_before(results: &[SetupResult]) -> Vec<SetupChange> {
    results
        .iter()
        .filter_map(|result| {
            result.before.clone().map(|setup| SetupChange { agent_id: result.agent_id.clone(), setup })
        })
        .collect()
}

/// Agents that go back to the same setup, in one call each: the setup and its agent ids, first seen first.
pub fn same_setups(changes: &[SetupChange]) -> Vec<(Value, Vec<String>)> {
    let mut groups: Vec<(String, Value, Vec<String>)> = Vec::new();
    for change in changes {
        let key = serde_json::to_string(&change.setup).unwrap_or_default();
        match groups.iter_mut().find(|(known, _, _)| *known == key) {
            Some((_, _, ids)) => ids.push(change.agent_id.clone()),
            None => groups.push((key, change.setup.clone(), vec![change.agent_id.clone()])),
        }
    }
    groups.into_iter().map(|(_, setup, ids)| (setup, ids)).collect()
}

/// The owner patch an agent's PATCH takes: a role alone, or a person (or none) alone.
pub fn owner_input(change: &OwnerChange) -> Value {
    if present(&change.owner_role_id) {
        json!({ "ownerRoleId": change.owner_role_id })
    } else {
        json!({ "ownerUserId": change.owner_user_id })
    }
}

/// How the setups of a Desfazer went: its AI back in every part, else `partial` where something else did, else `failed`.
pub fn setups_outcome(
    ids: &[String],
    results: &[SetupResult],
    rest_back: bool,
) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut done = Vec::new();
    let mut partial = Vec::new();
    let mut failed = Vec::new();
    for id in ids {
        match results.iter().find(|result| result.agent_id == *id) {
            Some(result) if result.status != "skipped" && !result.differs => done.push(id.clone()),
            Some(result) if rest_back || result.autonomy || result.status == "applied" => partial.push(id.clone()),
            Some(_) => failed.push(id.clone()),
            None if rest_back => partial.push(id.clone()),
            None => failed.push(id.clone()),
        }
    }
    (done, partial, failed)
}

/// What a new owner did: its sentence's key, how many and which agents, the owner, and the ones sent to the API.
pub fn owner_said(result: &BulkResult, who: Option<&str>) -> Value {
    let owner = who.filter(|name| !name.is_empty());
    let on_api = &result.on_api;
    json!({
        "key": if owner.is_some() { "team.list.bulk.ownerSet" } else { "team.list.bulk.ownerNone" },
        "count": result.done.len(),
        "ids": result.done,
        "owner": owner,
        "onApi": (!on_api.is_empty()).then(|| json!({ "count": on_api.len(), "ids": on_api })),
    })
}

/// What a Desfazer says, toast by toast: everyone back, else the ones back, then the failures and the partial ones.
pub fn undo_toasts(result: &BulkResult) -> Value {
    if result.failed.is_empty() && result.partial.is_empty() {
        return json!([{ "key": "undone", "ids": result.done }]);
    }
    let mut toasts = Vec::new();
    if !result.done.is_empty() {
        toasts.push(json!({ "key": "undoneSome", "ids": result.done }));
    }
    if !result.failed.is_empty() {
        toasts.push(json!({ "key": "undoFailed", "ids": result.failed, "error": result.error }));
    }
    if !result.partial.is_empty() {
        toasts.push(json!({ "key": "undoPartial", "ids": result.partial }));
    }
    Value::Array(toasts)
}

/// Desfazer after a new owner: each agent it reached back on its owner, then on the AI the owner change moved.
pub fn owners_back(before: &[OwnerChange], result: &BulkResult) -> BulkAction {
    BulkAction::Owner {
        changes: before.iter().filter(|change| result.done.contains(&change.agent_id)).cloned().collect(),
        setups: result.ai_moved.clone(),
    }
}

fn owner_change_json(change: &OwnerChange) -> Value {
    json!({
        "agentId": change.agent_id,
        "ownerUserId": change.owner_user_id,
        "ownerRoleId": change.owner_role_id,
    })
}

fn sector_change_json(change: &SectorChange) -> Value {
    json!({ "agentId": change.agent_id, "groupId": change.group_id, "index": change.index })
}

fn setup_change_json(change: &SetupChange) -> Value {
    json!({ "agentId": change.agent_id, "setup": change.setup })
}

fn owner_json(owner: &AgentOwner) -> Value {
    match owner {
        AgentOwner::Person(id) => json!({ "kind": "person", "id": id }),
        AgentOwner::Role(id) => json!({ "kind": "role", "id": id }),
        AgentOwner::None => json!({ "kind": "none" }),
    }
}

/// The state the card reads.
pub fn view() -> Value {
    let role_owner = OwnerFacts { id: "a1".to_owned(), owner_role_id: Some("r1".to_owned()), ..OwnerFacts::default() };
    let person_owner =
        OwnerFacts { id: "a2".to_owned(), owner_user_id: Some("u1".to_owned()), ..OwnerFacts::default() };
    let none_owner = OwnerFacts { id: "a3".to_owned(), ..OwnerFacts::default() };
    let empty_owner =
        OwnerFacts { owner_user_id: Some(String::new()), owner_role_id: Some(String::new()), ..OwnerFacts::default() };
    let mine = OwnerFacts { owns: true, ..person_owner.clone() };
    let groups = vec![
        AgentGroup {
            id: "g1".to_owned(),
            name: "Ventas".to_owned(),
            agent_ids: vec!["a".to_owned(), "b".to_owned()],
            ..AgentGroup::default()
        },
        AgentGroup {
            id: "g2".to_owned(),
            name: "Ops".to_owned(),
            agent_ids: vec!["c".to_owned()],
            ..AgentGroup::default()
        },
    ];
    let ids = vec!["d".to_owned(), "c".to_owned(), "a".to_owned(), "b".to_owned()];
    let sectors = sectors_before(&groups, &ids);
    let before = owners_before(&[role_owner.clone(), person_owner.clone()]);
    let setup = json!({ "model": "x", "autonomy": "low" });
    let changes = vec![
        SetupChange { agent_id: "a".to_owned(), setup: setup.clone() },
        SetupChange { agent_id: "b".to_owned(), setup: setup.clone() },
        SetupChange { agent_id: "c".to_owned(), setup: json!({ "model": "y" }) },
    ];
    let grouped = same_setups(&changes);
    let results = vec![
        SetupResult {
            agent_id: "a".to_owned(),
            status: "applied".to_owned(),
            before: Some(setup.clone()),
            ..SetupResult::default()
        },
        SetupResult { agent_id: "b".to_owned(), status: "skipped".to_owned(), ..SetupResult::default() },
        SetupResult { agent_id: "c".to_owned(), status: "applied".to_owned(), differs: true, ..SetupResult::default() },
    ];
    let lenient = setups_outcome(&ids, &results, true);
    let strict = setups_outcome(&ids, &results, false);
    let mixed = BulkResult {
        done: vec!["a".to_owned()],
        failed: vec!["c".to_owned()],
        partial: vec!["b".to_owned()],
        ai_moved: vec![SetupChange { agent_id: "b".to_owned(), setup: setup.clone() }],
        on_api: vec!["a".to_owned()],
        error: Some("boom".to_owned()),
    };
    let clean = BulkResult { done: vec!["a".to_owned()], ..BulkResult::default() };
    let mixed_toasts = undo_toasts(&mixed);
    let clean_toasts = undo_toasts(&clean);
    let back = owners_back(
        &before,
        &BulkResult { done: vec!["a1".to_owned()], ai_moved: mixed.ai_moved.clone(), ..BulkResult::default() },
    );
    let role_choice = RoleChoice {
        id: "r1".to_owned(),
        name: "Tecnologia".to_owned(),
        kind: "custom".to_owned(),
        permissions: vec!["view".to_owned()],
    };
    let admin =
        RoleChoice { id: "r0".to_owned(), permissions: vec!["administrator".to_owned()], ..role_choice.clone() };
    let system = RoleChoice { id: "r2".to_owned(), kind: "system".to_owned(), ..role_choice.clone() };
    let choices = owner_roles(&[role_choice, admin, system]);
    let picks = ["a", "b", "c"];
    let (can, cannot) = split_by_right(&picks, |agent: &&str| *agent != "b");
    let patch_role = owner_patch_of("role:r1", "none");
    let patch_person = owner_patch_of("u1", "none");
    let patch_none = owner_patch_of("none", "none");
    json!({
        "headline": "3 owners · 3 actions",
        "tone": "accent",
        "icon": "person.badge.key",
        "prefix": ROLE_OWNER_PREFIX,
        "owner": {
            "role": owner_json(&agent_owner_of(&role_owner)),
            "person": owner_json(&agent_owner_of(&person_owner)),
            "none": owner_json(&agent_owner_of(&none_owner)),
            "empty": owner_json(&agent_owner_of(&empty_owner)),
        },
        "flags": {
            "hasRole": has_agent_owner(&role_owner),
            "hasEmpty": has_agent_owner(&empty_owner),
            "ownsAs": owns_agent_as(&role_owner, "u2", &["r1".to_owned()]),
            "ownsOther": owns_agent_as(&role_owner, "u2", &[]),
            "ownsMe": owns_agent_me(Some(&mine), Some("u9")),
            "ownsName": owns_agent_me(Some(&person_owner), Some("u1")),
            "ownsNoMe": owns_agent_me(Some(&person_owner), Some("u9")),
        },
        "values": {
            "role": owner_value_of(&role_owner, "none"),
            "person": owner_value_of(&person_owner, "none"),
            "none": owner_value_of(&none_owner, "none"),
        },
        "patch": {
            "role": { "userId": patch_role.0, "roleId": patch_role.1 },
            "person": { "userId": patch_person.0, "roleId": patch_person.1 },
            "none": { "userId": patch_none.0, "roleId": patch_none.1 },
        },
        "roleOf": {
            "role": role_of_owner_value("role:r1"),
            "person": role_of_owner_value("u1"),
        },
        "roles": {
            "kept": choices.len(),
            "ids": choices.iter().map(|role| role.id.clone()).collect::<Vec<_>>(),
        },
        "names": {
            "role": owner_name_of(&role_owner, &[("u1", "Ada")], &[("r1", "Tecnologia")]),
            "person": owner_name_of(&person_owner, &[("u1", "Ada")], &[("r1", "Tecnologia")]),
            "none": owner_name_of(&none_owner, &[("u1", "Ada")], &[("r1", "Tecnologia")]),
        },
        "split": { "can": can.len(), "cannot": cannot.len() },
        "sectors": {
            "count": sectors.len(),
            "order": sectors.iter().map(|change| change.agent_id.clone()).collect::<Vec<_>>(),
            "firstGroup": sectors.first().and_then(|change| change.group_id.clone()),
            "firstIndex": sectors.first().and_then(|change| change.index),
            "ungrouped": sectors.iter().filter(|change| change.group_id.is_none()).count(),
        },
        "setups": {
            "before": setups_before(&results).len(),
            "groups": grouped.len(),
            "firstCount": grouped.first().map(|(_, ids)| ids.len()).unwrap_or_default(),
        },
        "inputs": {
            "role": owner_input(&OwnerChange { agent_id: "a1".to_owned(), owner_role_id: Some("r1".to_owned()), ..OwnerChange::default() }),
            "person": owner_input(&OwnerChange { agent_id: "a2".to_owned(), owner_user_id: Some("u1".to_owned()), ..OwnerChange::default() }),
            "none": owner_input(&OwnerChange { agent_id: "a3".to_owned(), ..OwnerChange::default() }),
        },
        "outcome": {
            "done": lenient.0.len(),
            "partial": lenient.1.len(),
            "failed": lenient.2.len(),
            "strictFailed": strict.2.len(),
        },
        "said": {
            "setKey": owner_said(&mixed, Some("Ada"))["key"],
            "noneKey": owner_said(&mixed, None)["key"],
            "count": owner_said(&mixed, Some("Ada"))["count"],
            "owner": owner_said(&mixed, Some("Ada"))["owner"],
            "onApi": owner_said(&mixed, Some("Ada"))["onApi"]["count"],
        },
        "toasts": {
            "clean": clean_toasts.as_array().map_or(0, Vec::len),
            "split": mixed_toasts.as_array().map_or(0, Vec::len),
            "first": mixed_toasts[0]["key"],
            "hasError": mixed_toasts[1]["error"].is_string(),
        },
        "back": {
            "type": back.to_json()["type"],
            "changes": back.to_json()["changes"].as_array().map_or(0, Vec::len),
            "setups": back.to_json()["setups"].as_array().map_or(0, Vec::len),
        },
        "line": format!("{} can · {} cannot", can.len(), cannot.len()),
        "summary": [
            { "key": "owners", "value": "3" },
            { "key": "roles", "value": choices.len().to_string() },
            { "key": "sectors", "value": sectors.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(role: Option<&str>, person: Option<&str>) -> OwnerFacts {
        OwnerFacts {
            id: "a1".to_owned(),
            owner_role_id: role.map(str::to_owned),
            owner_user_id: person.map(str::to_owned),
            ..OwnerFacts::default()
        }
    }

    #[test]
    fn who_answers() {
        // the role first, a person next, nobody else; an empty id counts as none
        assert_eq!(agent_owner_of(&facts(Some("r1"), Some("u1"))), AgentOwner::Role("r1".to_owned()));
        assert_eq!(agent_owner_of(&facts(None, Some("u1"))), AgentOwner::Person("u1".to_owned()));
        assert_eq!(agent_owner_of(&facts(None, None)), AgentOwner::None);
        assert_eq!(agent_owner_of(&facts(Some(""), Some(""))), AgentOwner::None);
        assert_eq!(AgentOwner::Role("r1".to_owned()).kind(), "role");
        assert!(has_agent_owner(&facts(None, Some("u1"))));
        assert!(!has_agent_owner(&facts(Some(""), None)));
        // who answers for it
        assert!(owns_agent_as(&facts(Some("r1"), None), "u2", &["r1".to_owned()]));
        assert!(owns_agent_as(&facts(None, Some("u1")), "u1", &[]));
        assert!(!owns_agent_as(&facts(None, Some("u1")), "u2", &[]));
        assert!(!owns_agent_as(&facts(Some(""), Some("")), "u2", &[]));
        let mine = OwnerFacts { owns: true, ..facts(None, Some("u1")) };
        assert!(owns_agent_me(Some(&mine), None));
        assert!(owns_agent_me(Some(&facts(None, Some("u1"))), Some("u1")));
        assert!(!owns_agent_me(Some(&facts(None, Some("u1"))), Some("u2")));
        assert!(!owns_agent_me(None, Some("u1")));
        // the picker's value, and what a save sends back
        assert_eq!(owner_value_of(&facts(Some("r1"), None), "none"), "role:r1");
        assert_eq!(owner_value_of(&facts(None, Some("u1")), "none"), "u1");
        assert_eq!(owner_value_of(&facts(Some(""), None), "none"), "none");
        assert_eq!(owner_patch_of("role:r1", "none"), (None, Some("r1".to_owned())));
        assert_eq!(owner_patch_of("u1", "none"), (Some("u1".to_owned()), None));
        assert_eq!(owner_patch_of("none", "none"), (None, None));
        assert_eq!(role_of_owner_value("role:r1"), Some("r1".to_owned()));
        assert_eq!(role_of_owner_value("u1"), None);
        // the roles an agent may answer to, and the owner's name
        let kept =
            RoleChoice { id: "r1".to_owned(), kind: "custom".to_owned(), permissions: vec![], ..RoleChoice::default() };
        let admin = RoleChoice { permissions: vec!["administrator".to_owned()], ..kept.clone() };
        let system = RoleChoice { kind: "system".to_owned(), ..kept.clone() };
        let roles = owner_roles(&[kept.clone(), admin, system]);
        assert_eq!(roles, [kept]);
        assert_eq!(
            owner_name_of(&facts(Some("r1"), None), &[("u1", "Ada")], &[("r1", "Tecnologia")]).as_deref(),
            Some("Tecnologia")
        );
        assert_eq!(
            owner_name_of(&facts(None, Some("u1")), &[("u1", "Ada")], &[("r1", "Tecnologia")]).as_deref(),
            Some("Ada")
        );
        assert_eq!(owner_name_of(&facts(None, None), &[], &[]), None);
    }

    #[test]
    fn the_bulk_changes() {
        // the picked agents split by who may change them, keeping their order
        let picks = ["a", "b", "c"];
        let (can, cannot) = split_by_right(&picks, |agent: &&str| *agent != "b");
        assert_eq!(can, ["a", "c"]);
        assert_eq!(cannot, ["b"]);
        // what puts each back on who answered for it
        let before = owners_before(&[facts(Some("r1"), None), facts(None, Some("u1"))]);
        assert_eq!(
            before[0],
            OwnerChange { agent_id: "a1".to_owned(), owner_user_id: None, owner_role_id: Some("r1".to_owned()) }
        );
        assert_eq!(before[1].owner_user_id.as_deref(), Some("u1"));
        // what puts each back in its sector, lowest places first (an agent in no group first)
        let groups = vec![
            AgentGroup {
                id: "g1".to_owned(),
                agent_ids: vec!["a".to_owned(), "b".to_owned()],
                ..AgentGroup::default()
            },
            AgentGroup { id: "g2".to_owned(), agent_ids: vec!["c".to_owned()], ..AgentGroup::default() },
        ];
        let ids = vec!["c".to_owned(), "a".to_owned(), "b".to_owned(), "d".to_owned()];
        let sectors = sectors_before(&groups, &ids);
        let order: Vec<&str> = sectors.iter().map(|change| change.agent_id.as_str()).collect();
        assert_eq!(order, ["d", "c", "a", "b"]);
        assert_eq!(sectors[0].group_id, None);
        assert_eq!(sectors[1].group_id.as_deref(), Some("g2"));
        assert_eq!(sectors[3].index, Some(1));
        // the agents a "change AI" changed, and those that go back to the same setup together
        let results = vec![
            SetupResult { agent_id: "a".to_owned(), before: Some(json!({ "model": "x" })), ..SetupResult::default() },
            SetupResult { agent_id: "b".to_owned(), ..SetupResult::default() },
        ];
        assert_eq!(setups_before(&results).len(), 1);
        let changes = vec![
            SetupChange { agent_id: "a".to_owned(), setup: json!({ "model": "x" }) },
            SetupChange { agent_id: "b".to_owned(), setup: json!({ "model": "x" }) },
            SetupChange { agent_id: "c".to_owned(), setup: json!({ "model": "y" }) },
        ];
        let grouped = same_setups(&changes);
        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[0].1, ["a", "b"]);
        assert_eq!(grouped[1].1, ["c"]);
        // the owner patch an agent's PATCH takes
        assert_eq!(
            owner_input(&OwnerChange {
                agent_id: "a".to_owned(),
                owner_role_id: Some("r1".to_owned()),
                ..OwnerChange::default()
            }),
            json!({ "ownerRoleId": "r1" })
        );
        assert_eq!(
            owner_input(&OwnerChange {
                agent_id: "a".to_owned(),
                owner_user_id: Some("u1".to_owned()),
                ..OwnerChange::default()
            }),
            json!({ "ownerUserId": "u1" })
        );
        assert_eq!(owner_input(&OwnerChange::default()), json!({ "ownerUserId": null }));
        // how a Desfazer's setups went
        let ids = ["a".to_owned(), "b".to_owned(), "c".to_owned(), "d".to_owned()];
        let results = vec![
            SetupResult { agent_id: "a".to_owned(), status: "applied".to_owned(), ..SetupResult::default() },
            SetupResult { agent_id: "b".to_owned(), status: "skipped".to_owned(), ..SetupResult::default() },
            SetupResult {
                agent_id: "c".to_owned(),
                status: "applied".to_owned(),
                differs: true,
                ..SetupResult::default()
            },
        ];
        let (done, partial, failed) = setups_outcome(&ids, &results, true);
        assert_eq!(done, ["a"]);
        assert_eq!(partial, ["b", "c", "d"]);
        assert!(failed.is_empty());
        let (done, partial, failed) = setups_outcome(&ids, &results, false);
        assert_eq!(done, ["a"]);
        assert_eq!(partial, ["c"]);
        assert_eq!(failed, ["b", "d"]);
    }

    #[test]
    fn what_it_says_and_the_undo() {
        let result = BulkResult {
            done: vec!["a".to_owned()],
            failed: vec!["c".to_owned()],
            partial: vec!["b".to_owned()],
            ai_moved: vec![SetupChange { agent_id: "b".to_owned(), setup: json!({ "model": "x" }) }],
            on_api: vec!["a".to_owned()],
            error: Some("boom".to_owned()),
        };
        // what a new owner did
        let said = owner_said(&result, Some("Ada"));
        assert_eq!(said["key"], "team.list.bulk.ownerSet");
        assert_eq!(said["count"], 1);
        assert_eq!(said["owner"], "Ada");
        assert_eq!(said["onApi"]["count"], 1);
        assert_eq!(owner_said(&result, None)["key"], "team.list.bulk.ownerNone");
        assert_eq!(owner_said(&result, Some(""))["key"], "team.list.bulk.ownerNone");
        let quiet = BulkResult { done: vec!["a".to_owned()], ..BulkResult::default() };
        assert_eq!(owner_said(&quiet, Some("Ada"))["onApi"], Value::Null);
        // a Desfazer's toasts
        let toasts = undo_toasts(&result);
        assert_eq!(toasts.as_array().map_or(0, Vec::len), 3);
        assert_eq!(toasts[0]["key"], "undoneSome");
        assert_eq!(toasts[1]["key"], "undoFailed");
        assert_eq!(toasts[1]["error"], "boom");
        assert_eq!(toasts[2]["key"], "undoPartial");
        assert_eq!(undo_toasts(&quiet), json!([{ "key": "undone", "ids": ["a"] }]));
        // Desfazer after a new owner: only the ones it reached, then the AI it moved
        let before = owners_before(&[facts(None, Some("u1")), facts(Some("r1"), None)]);
        let back = owners_back(
            &before,
            &BulkResult { done: vec!["a1".to_owned()], ai_moved: result.ai_moved.clone(), ..BulkResult::default() },
        );
        let action = back.to_json();
        assert_eq!(action["type"], "owner");
        assert_eq!(action["changes"].as_array().map_or(0, Vec::len), 1);
        assert_eq!(action["setups"].as_array().map_or(0, Vec::len), 1);
        assert_eq!(back, BulkAction::Owner { changes: vec![before[0].clone()], setups: result.ai_moved.clone() });
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["prefix"], "role:");
        assert_eq!(state["owner"]["role"], json!({ "kind": "role", "id": "r1" }));
        assert_eq!(state["owner"]["person"], json!({ "kind": "person", "id": "u1" }));
        assert_eq!(state["owner"]["none"], json!({ "kind": "none" }));
        assert_eq!(state["owner"]["empty"], json!({ "kind": "none" }));
        assert_eq!(state["flags"]["hasRole"], true);
        assert_eq!(state["flags"]["hasEmpty"], false);
        assert_eq!(state["flags"]["ownsAs"], true);
        assert_eq!(state["flags"]["ownsOther"], false);
        assert_eq!(state["flags"]["ownsMe"], true);
        assert_eq!(state["flags"]["ownsName"], true);
        assert_eq!(state["flags"]["ownsNoMe"], false);
        assert_eq!(state["values"]["role"], "role:r1");
        assert_eq!(state["values"]["none"], "none");
        assert_eq!(state["patch"]["role"]["roleId"], "r1");
        assert_eq!(state["patch"]["role"]["userId"], null);
        assert_eq!(state["patch"]["none"]["userId"], null);
        assert_eq!(state["roleOf"]["role"], "r1");
        assert_eq!(state["roleOf"]["person"], null);
        assert_eq!(state["roles"]["kept"], 1);
        assert_eq!(state["roles"]["ids"], json!(["r1"]));
        assert_eq!(state["names"]["role"], "Tecnologia");
        assert_eq!(state["names"]["person"], "Ada");
        assert_eq!(state["names"]["none"], null);
        assert_eq!(state["split"]["can"], 2);
        assert_eq!(state["split"]["cannot"], 1);
        assert_eq!(state["sectors"]["count"], 4);
        assert_eq!(state["sectors"]["order"], json!(["d", "c", "a", "b"]));
        assert_eq!(state["sectors"]["firstGroup"], null);
        assert_eq!(state["sectors"]["firstIndex"], null);
        assert_eq!(state["sectors"]["ungrouped"], 1);
        assert_eq!(state["setups"]["before"], 1);
        assert_eq!(state["setups"]["groups"], 2);
        assert_eq!(state["setups"]["firstCount"], 2);
        assert_eq!(state["inputs"]["role"], json!({ "ownerRoleId": "r1" }));
        assert_eq!(state["inputs"]["none"], json!({ "ownerUserId": null }));
        assert_eq!(state["outcome"]["done"], 1);
        assert_eq!(state["outcome"]["partial"], 3);
        assert_eq!(state["outcome"]["failed"], 0);
        assert_eq!(state["outcome"]["strictFailed"], 2);
        assert_eq!(state["said"]["setKey"], "team.list.bulk.ownerSet");
        assert_eq!(state["said"]["noneKey"], "team.list.bulk.ownerNone");
        assert_eq!(state["said"]["owner"], "Ada");
        assert_eq!(state["said"]["onApi"], 1);
        assert_eq!(state["toasts"]["clean"], 1);
        assert_eq!(state["toasts"]["split"], 3);
        assert_eq!(state["toasts"]["first"], "undoneSome");
        assert_eq!(state["toasts"]["hasError"], true);
        assert_eq!(state["back"]["type"], "owner");
        assert_eq!(state["back"]["changes"], 1);
        assert_eq!(state["back"]["setups"], 1);
        assert_eq!(state["line"], "2 can · 1 cannot");
        assert_eq!(state["summary"][0]["key"], "owners");
    }
}
