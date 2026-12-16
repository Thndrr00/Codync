#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/audience.ts` (Apache 2.0): who an agent answers.
//!
//! An agent's audience (absent = everyone on older servers) and its mode; whether it lets a person talk to it (its owner,
//! or holding its owner role, everyone, one of its people or a role of theirs; a people list the directory didn't send says
//! yes, and roles picked when theirs aren't known say yes too); its audience with a person or a role let in; whether a role
//! talks to it; whether I can talk to it, and whether its plan answers only its owner; whether a button may send me to its
//! DM (it answers me or I manage it) and whether I may write there (my roles hold `dm_agents`, it is my right hand, I am an
//! owner or an administrator); where to call it instead (the first channel we share); whether a row may lead to its DM, and
//! whether my lists show it or every agent; which empty DMs the lists leave out; whether an audience lets more people in;
//! and whether "other agents may consult" applies.
//!
//! Reuses `bdots_agents_owner::owns_agent_as`, `bdots_right_hand::is_right_hand` and `bdots_roles::Role`. Only `botInsights`
//! uses this.

use serde_json::{Value, json};

use crate::bdots_agents_owner::{OwnerFacts, owns_agent_as};
use crate::bdots_right_hand::is_right_hand;
use crate::bdots_roles::Role;

/// Who an agent answers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AudienceMode {
    #[default]
    Everyone,
    People,
    Owner,
}

impl AudienceMode {
    /// The word the mode is stored and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            AudienceMode::Everyone => "everyone",
            AudienceMode::People => "people",
            AudienceMode::Owner => "owner",
        }
    }

    /// A mode read from its word.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "everyone" => Some(AudienceMode::Everyone),
            "people" => Some(AudienceMode::People),
            "owner" => Some(AudienceMode::Owner),
            _ => None,
        }
    }
}

/// An agent's audience.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Audience {
    pub mode: AudienceMode,
    pub user_ids: Vec<String>,
    pub role_ids: Vec<String>,
    /// Other agents may consult it; true unless someone turned it off.
    pub consultable: bool,
}

impl Default for Audience {
    fn default() -> Self {
        Audience { mode: AudienceMode::Everyone, user_ids: Vec::new(), role_ids: Vec::new(), consultable: true }
    }
}

/// An agent, as its audience and flags read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentView {
    pub id: String,
    pub audience: Option<Audience>,
    /// Older servers: the mode alone.
    pub audience_mode: Option<AudienceMode>,
    pub owner_user_id: Option<String>,
    pub owner_role_id: Option<String>,
    /// None: not said, read as yes.
    pub can_talk: Option<bool>,
    pub can_manage: bool,
    pub can_edit: bool,
    /// `right_hand` or another.
    pub builtin: Option<String>,
    pub sees_details: Option<bool>,
    pub former: bool,
    /// Its plan answers only its owner.
    pub plan_owner_only: Option<bool>,
    pub channel_ids: Vec<String>,
}

/// The workspace, as its permissions read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrgView {
    /// `owner`, `member` or another.
    pub role: String,
    pub permissions: Vec<String>,
}

/// One of my channels.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Channel {
    pub id: String,
    pub is_member: bool,
}

fn can(org: Option<&OrgView>, key: &str) -> bool {
    let Some(org) = org else { return false };
    org.role == "owner" || org.permissions.iter().any(|known| known == key || known == "administrator")
}

/// The agent's audience; absent = everyone (older servers).
pub fn audience_of(agent: &AgentView) -> Audience {
    match &agent.audience {
        Some(audience) => audience.clone(),
        None => Audience { mode: agent.audience_mode.unwrap_or_default(), ..Audience::default() },
    }
}

/// The agent's mode.
pub fn mode_of(agent: &AgentView) -> AudienceMode {
    agent.audience.as_ref().map_or_else(|| agent.audience_mode.unwrap_or_default(), |audience| audience.mode)
}

/// Whether its audience lets `user_id` talk to it (its owner or owner role, everyone, one of its people or a role).
pub fn audience_admits(agent: &AgentView, user_id: &str, role_ids: Option<&[String]>) -> bool {
    let facts = OwnerFacts {
        owner_user_id: agent.owner_user_id.clone(),
        owner_role_id: agent.owner_role_id.clone(),
        ..OwnerFacts::default()
    };
    if owns_agent_as(&facts, user_id, role_ids.unwrap_or(&[])) {
        return true;
    }
    let mode = mode_of(agent);
    if mode != AudienceMode::People {
        return mode == AudienceMode::Everyone;
    }
    let audience = audience_of(agent);
    if agent.audience.is_none() || audience.user_ids.iter().any(|id| id == user_id) {
        return true;
    }
    match role_ids {
        Some(role_ids) => audience.role_ids.iter().any(|id| role_ids.iter().any(|known| known == id)),
        None => !audience.role_ids.is_empty(),
    }
}

/// Its audience with `user_id` let in; none when its people list wasn't sent (saving would drop them).
pub fn audience_with(agent: &AgentView, user_id: &str) -> Option<Audience> {
    if mode_of(agent) == AudienceMode::People && agent.audience.is_none() {
        return None;
    }
    let audience = audience_of(agent);
    let people = audience.mode == AudienceMode::People;
    let mut user_ids: Vec<String> = if people { audience.user_ids } else { Vec::new() };
    if !user_ids.iter().any(|id| id == user_id) {
        user_ids.push(user_id.to_owned());
    }
    Some(Audience {
        mode: AudienceMode::People,
        user_ids,
        role_ids: if people { audience.role_ids } else { Vec::new() },
        consultable: audience.consultable,
    })
}

/// Whether people with `role` talk to the agent through it: it answers everyone, or its people list the role.
pub fn role_talks_to(role: &Role, agent: &AgentView) -> bool {
    let audience = audience_of(agent);
    audience.mode == AudienceMode::Everyone
        || (role.kind != "everyone"
            && audience.mode == AudienceMode::People
            && audience.role_ids.iter().any(|id| *id == role.id))
}

/// Its audience of some people with `role_id` among their roles (on) or out of them; the people it lists stay.
pub fn audience_with_role(agent: &AgentView, role_id: &str, on: bool) -> Audience {
    let audience = audience_of(agent);
    let people = audience.mode == AudienceMode::People;
    let mut role_ids: Vec<String> =
        if people { audience.role_ids.iter().filter(|id| *id != role_id).cloned().collect() } else { Vec::new() };
    if on {
        role_ids.push(role_id.to_owned());
    }
    Audience {
        mode: AudienceMode::People,
        user_ids: if people { audience.user_ids } else { Vec::new() },
        role_ids,
        consultable: audience.consultable,
    }
}

/// Whether I can talk to it (absent = yes).
pub fn can_talk(agent: &AgentView) -> bool {
    agent.can_talk != Some(false)
}

/// Its audience takes me, but its plan answers only its owner; none when it answers me or its audience keeps me out.
pub fn plan_keeps_out(agent: &AgentView) -> Option<bool> {
    if can_talk(agent) { agent.plan_owner_only } else { None }
}

/// Whether a button may send me to its DM: I talk to agents at all, and this one answers me.
pub fn may_ask(org: Option<&OrgView>, agent: &AgentView) -> bool {
    can(org, "talk_to_agents") && can_talk(agent)
}

/// Whether I see how it works; without it, only its public card.
pub fn sees_details(agent: &AgentView) -> bool {
    agent.sees_details != Some(false)
}

/// Whether its picture leads to its details: not an agent no longer in the team, nor for who sees only its public card.
pub fn opens_details(agent: &AgentView) -> bool {
    !agent.former && sees_details(agent)
}

/// Whether its DM opens for me: it answers me, or I manage it.
pub fn opens_dm(agent: &AgentView) -> bool {
    can_talk(agent) || agent.can_manage
}

/// Whether I may write to it in our DM: my roles hold `dm_agents`, or it is my right hand; owners and administrators always.
pub fn writes_dm(org: Option<&OrgView>, agent: &AgentView) -> bool {
    is_right_hand(agent.builtin.as_deref())
        || org.is_some_and(|org| org.role == "owner")
        || can(org, "administrator")
        || can(org, "dm_agents")
}

/// Where to call it instead of our DM: the first channel we share that I am in, else the first we share.
pub fn call_channel_of(theirs: &[String], mine: &[Channel]) -> Option<String> {
    let seen: Vec<&Channel> = theirs.iter().filter_map(|id| mine.iter().find(|channel| channel.id == *id)).collect();
    seen.iter()
        .find(|channel| channel.is_member)
        .map(|channel| channel.id.clone())
        .or_else(|| seen.first().map(|channel| channel.id.clone()))
}

/// Whether a row, item or button may lead to its DM to write there.
pub fn starts_dm(org: Option<&OrgView>, agent: &AgentView) -> bool {
    opens_dm(agent) && writes_dm(org, agent)
}

/// Whether my lists and pickers show the agent: its DM opens for me, or I edit its workings.
pub fn lists_agent(agent: &AgentView) -> bool {
    opens_dm(agent) || agent.can_edit
}

/// Whether Equipe, its sectors and the counts name every agent for me.
pub fn lists_all_agents(org: Option<&OrgView>) -> bool {
    can(org, "view_all_agents") || can(org, "manage_agents")
}

/// The agents whose empty DMs my lists leave out: the ones whose DM wouldn't open for me to write in.
pub fn hidden_agent_ids(org: Option<&OrgView>, agents: &[AgentView]) -> Vec<String> {
    agents.iter().filter(|agent| !starts_dm(org, agent)).map(|agent| agent.id.clone()).collect()
}

/// Whether `to` lets someone talk to the agent whom `from` didn't; its owner always can.
pub fn audience_widens(from: &Audience, to: &Audience, owner_user_id: Option<&str>) -> bool {
    if to.mode == AudienceMode::Owner || from.mode == AudienceMode::Everyone {
        return false;
    }
    if to.mode == AudienceMode::Everyone || (!to.consultable && from.consultable) {
        return true;
    }
    let people: Vec<&String> =
        if from.mode == AudienceMode::People { from.user_ids.iter().collect() } else { Vec::new() };
    let roles: Vec<&String> =
        if from.mode == AudienceMode::People { from.role_ids.iter().collect() } else { Vec::new() };
    to.user_ids.iter().any(|id| Some(id.as_str()) != owner_user_id && !people.iter().any(|known| *known == id))
        || to.role_ids.iter().any(|id| !roles.iter().any(|known| *known == id))
}

/// Whether "other agents may consult" applies: someone is left out, and its plan doesn't answer only its owner.
pub fn offers_consultable(audience: &Audience, on_plan: bool) -> bool {
    audience.mode != AudienceMode::Everyone && !(on_plan && audience.mode == AudienceMode::Owner)
}

fn audience_json(audience: &Audience) -> Value {
    json!({
        "mode": audience.mode.as_str(),
        "userIds": audience.user_ids,
        "roleIds": audience.role_ids,
        "consultable": audience.consultable,
    })
}

fn flags_json(agent: &AgentView) -> Value {
    json!({
        "canTalk": can_talk(agent),
        "plan": plan_keeps_out(agent),
        "sees": sees_details(agent),
        "opens": opens_details(agent),
        "dm": opens_dm(agent),
        "write": writes_dm(None, agent),
        "starts": starts_dm(None, agent),
        "lists": lists_agent(agent),
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let people = Audience {
        mode: AudienceMode::People,
        user_ids: vec!["u1".to_owned()],
        role_ids: vec!["r1".to_owned()],
        consultable: true,
    };
    let owner_only = Audience { mode: AudienceMode::Owner, ..Audience::default() };
    let agent = AgentView {
        id: "a1".to_owned(),
        audience: Some(people.clone()),
        owner_user_id: Some("u0".to_owned()),
        owner_role_id: Some("r0".to_owned()),
        can_talk: Some(true),
        can_manage: true,
        can_edit: true,
        builtin: Some("agent".to_owned()),
        sees_details: Some(true),
        plan_owner_only: Some(true),
        ..AgentView::default()
    };
    let closed = AgentView { can_talk: Some(false), ..agent.clone() };
    let private = AgentView { audience: Some(owner_only.clone()), can_talk: Some(false), ..agent.clone() };
    let org =
        OrgView { role: "member".to_owned(), permissions: vec!["talk_to_agents".to_owned(), "dm_agents".to_owned()] };
    let owner = OrgView { role: "owner".to_owned(), permissions: Vec::new() };
    let channels =
        vec![Channel { id: "c1".to_owned(), is_member: false }, Channel { id: "c2".to_owned(), is_member: true }];
    let role = Role { id: "r1".to_owned(), kind: "custom".to_owned(), ..Role::default() };
    let everyone_role = Role { id: "everyone".to_owned(), kind: "everyone".to_owned(), ..Role::default() };
    let without_consult = Audience { consultable: false, ..people.clone() };
    json!({
        "headline": format!("{} modes · {} people", 3, people.user_ids.len()),
        "tone": "accent",
        "icon": "person.bubble",
        "modes": [AudienceMode::Everyone.as_str(), AudienceMode::People.as_str(), AudienceMode::Owner.as_str()],
        "audience": {
            "everyone": audience_json(&Audience::default()),
            "people": audience_json(&people),
            "owner": audience_json(&owner_only),
            "legacy": audience_json(&audience_of(&AgentView { audience_mode: Some(AudienceMode::People), ..AgentView::default() })),
        },
        "flags": {
            "agent": flags_json(&agent),
            "closed": flags_json(&closed),
        },
        "admits": {
            "owner": audience_admits(&agent, "u0", None),
            "role": audience_admits(&agent, "u9", Some(&["r0".to_owned()])),
            "listed": audience_admits(&agent, "u1", None),
            "roleListed": audience_admits(&agent, "u9", Some(&["r1".to_owned()])),
            "stranger": audience_admits(&agent, "u9", Some(&["r9".to_owned()])),
            "unknownRoles": audience_admits(&agent, "u9", None),
            "everyone": audience_admits(&AgentView::default(), "u9", None),
        },
        "with": {
            "person": audience_with(&agent, "u2").map(|audience| audience_json(&audience)),
            "fromEveryone": audience_with(&AgentView::default(), "u2").map(|audience| audience_json(&audience)),
            "unknown": audience_with(&AgentView { audience_mode: Some(AudienceMode::People), ..AgentView::default() }, "u2"),
        },
        "roles": {
            "talks": [role_talks_to(&role, &agent), role_talks_to(&everyone_role, &agent), role_talks_to(&role, &AgentView::default())],
            "on": audience_json(&audience_with_role(&agent, "r2", true)),
            "off": audience_json(&audience_with_role(&agent, "r1", false)),
        },
        "org": {
            "mayAsk": may_ask(Some(&org), &agent),
            "mayAskClosed": may_ask(Some(&org), &closed),
            "mayAskNo": may_ask(None, &agent),
            "writes": [writes_dm(Some(&org), &agent), writes_dm(None, &AgentView { builtin: Some("right_hand".to_owned()), ..agent.clone() }), writes_dm(None, &agent)],
            "ownerWrites": writes_dm(Some(&owner), &closed),
            "all": lists_all_agents(Some(&owner)),
            "notAll": lists_all_agents(Some(&org)),
        },
        "call": {
            "member": call_channel_of(&["c1".to_owned(), "c2".to_owned()], &channels),
            "first": call_channel_of(&["c1".to_owned()], &channels),
            "none": call_channel_of(&["c9".to_owned()], &channels),
        },
        "hidden": hidden_agent_ids(Some(&org), &[agent.clone(), closed.clone(), AgentView { id: "a2".to_owned(), can_talk: Some(false), builtin: Some("agent".to_owned()), ..AgentView::default() }]),
        "widens": {
            "more": audience_widens(&people, &Audience { user_ids: vec!["u1".to_owned(), "u2".to_owned()], ..people.clone() }, Some("u0")),
            "same": audience_widens(&people, &people, Some("u0")),
            "ownerOnly": audience_widens(&Audience::default(), &owner_only, Some("u0")),
            "consult": audience_widens(&without_consult, &Audience::default(), Some("u0")),
        },
        "consultable": {
            "people": offers_consultable(&people, false),
            "everyone": offers_consultable(&Audience::default(), false),
            "ownerPlan": offers_consultable(&owner_only, true),
            "ownerNoPlan": offers_consultable(&owner_only, false),
        },
        "private": {
            "mode": private.audience.as_ref().map(|audience| audience.mode.as_str()),
            "canTalk": closed.can_talk,
        },
        "line": format!("{} · {}", people.mode.as_str(), people.role_ids.len()),
        "summary": [
            { "key": "modes", "value": "3" },
            { "key": "people", "value": people.user_ids.len().to_string() },
            { "key": "roles", "value": people.role_ids.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn people() -> Audience {
        Audience {
            mode: AudienceMode::People,
            user_ids: vec!["u1".to_owned()],
            role_ids: vec!["r1".to_owned()],
            consultable: true,
        }
    }

    fn agent() -> AgentView {
        AgentView {
            id: "a1".to_owned(),
            audience: Some(people()),
            owner_user_id: Some("u0".to_owned()),
            owner_role_id: Some("r0".to_owned()),
            can_talk: Some(true),
            can_manage: true,
            can_edit: true,
            builtin: Some("agent".to_owned()),
            sees_details: Some(true),
            plan_owner_only: Some(true),
            ..AgentView::default()
        }
    }

    #[test]
    fn the_audience_and_who_it_admits() {
        // absent = everyone; the mode and the legacy field
        assert_eq!(audience_of(&AgentView::default()), Audience::default());
        assert_eq!(mode_of(&AgentView::default()), AudienceMode::Everyone);
        let legacy = AgentView { audience_mode: Some(AudienceMode::People), ..AgentView::default() };
        assert_eq!(mode_of(&legacy), AudienceMode::People);
        assert_eq!(AudienceMode::parse("owner"), Some(AudienceMode::Owner));
        assert_eq!(AudienceMode::parse("nope"), None);
        assert_eq!(AudienceMode::People.as_str(), "people");
        // who it admits: its owner or owner role, everyone, its people or their roles
        let agent = agent();
        assert!(audience_admits(&agent, "u0", None));
        assert!(audience_admits(&agent, "u9", Some(&["r0".to_owned()])));
        assert!(audience_admits(&agent, "u1", None));
        assert!(audience_admits(&agent, "u9", Some(&["r1".to_owned()])));
        assert!(!audience_admits(&agent, "u9", Some(&["r9".to_owned()])));
        assert!(audience_admits(&agent, "u9", None));
        assert!(audience_admits(&AgentView::default(), "u9", None));
        let closed = AgentView { can_talk: Some(false), ..agent.clone() };
        assert!(audience_admits(&closed, "u9", None));
        assert!(!audience_admits(&closed, "u9", Some(&["r9".to_owned()])));
        // its audience with someone or a role let in
        let with = audience_with(&agent, "u2").unwrap_or_default();
        assert_eq!(with.mode, AudienceMode::People);
        assert_eq!(with.user_ids, ["u1", "u2"]);
        assert_eq!(with.role_ids, ["r1"]);
        let from_everyone = audience_with(&AgentView::default(), "u2").unwrap_or_default();
        assert_eq!(from_everyone.user_ids, ["u2"]);
        assert!(from_everyone.role_ids.is_empty());
        assert_eq!(audience_with(&legacy, "u2"), None);
        let role = Role { id: "r1".to_owned(), kind: "custom".to_owned(), ..Role::default() };
        let everyone = Role { id: "everyone".to_owned(), kind: "everyone".to_owned(), ..Role::default() };
        assert!(role_talks_to(&role, &agent));
        assert!(!role_talks_to(&everyone, &agent));
        assert!(role_talks_to(&role, &AgentView::default()));
        let role_off = audience_with_role(&agent, "r1", false);
        assert!(role_off.role_ids.is_empty());
        let role_on = audience_with_role(&agent, "r2", true);
        assert_eq!(role_on.role_ids, ["r1", "r2"]);
    }

    #[test]
    fn the_flags_and_the_lists() {
        let agent = agent();
        let closed = AgentView { can_talk: Some(false), ..agent.clone() };
        let org = OrgView {
            role: "member".to_owned(),
            permissions: vec!["talk_to_agents".to_owned(), "dm_agents".to_owned()],
        };
        let owner = OrgView { role: "owner".to_owned(), ..OrgView::default() };
        // whose plan answers only its owner
        assert_eq!(plan_keeps_out(&agent), Some(true));
        assert_eq!(plan_keeps_out(&closed), None);
        assert_eq!(plan_keeps_out(&AgentView::default()), None);
        // may I send me to its DM, and do I see how it works
        assert!(may_ask(Some(&org), &agent));
        assert!(!may_ask(Some(&org), &closed));
        assert!(!may_ask(None, &agent));
        assert!(sees_details(&AgentView::default()));
        assert!(!sees_details(&AgentView { sees_details: Some(false), ..AgentView::default() }));
        assert!(opens_details(&agent));
        assert!(!opens_details(&AgentView { former: true, ..agent.clone() }));
        // its DM opens for whom it answers or manages; I write where my roles allow, or in my right hand's
        assert!(opens_dm(&agent));
        assert!(opens_dm(&closed));
        assert!(opens_dm(&AgentView::default()));
        assert!(!opens_dm(&AgentView { can_talk: Some(false), can_manage: false, ..AgentView::default() }));
        assert!(writes_dm(Some(&org), &agent));
        assert!(!writes_dm(None, &agent));
        assert!(writes_dm(None, &AgentView { builtin: Some("right_hand".to_owned()), ..agent.clone() }));
        assert!(writes_dm(Some(&owner), &closed));
        assert!(starts_dm(Some(&org), &closed));
        assert!(!starts_dm(None, &closed));
        assert!(lists_agent(&agent));
        let edit_only = AgentView { can_talk: Some(false), can_manage: false, can_edit: true, ..agent.clone() };
        assert!(lists_agent(&edit_only));
        let neither = AgentView { can_edit: false, ..edit_only.clone() };
        assert!(!lists_agent(&neither));
        assert!(lists_all_agents(Some(&owner)));
        assert!(!lists_all_agents(Some(&org)));
        // where to call it instead, and which empty DMs the lists leave out
        let mine =
            vec![Channel { id: "c1".to_owned(), is_member: false }, Channel { id: "c2".to_owned(), is_member: true }];
        assert_eq!(call_channel_of(&["c1".to_owned(), "c2".to_owned()], &mine).as_deref(), Some("c2"));
        assert_eq!(call_channel_of(&["c1".to_owned()], &mine).as_deref(), Some("c1"));
        assert_eq!(call_channel_of(&["c9".to_owned()], &mine), None);
        let hidden = hidden_agent_ids(
            Some(&org),
            &[
                agent.clone(),
                closed.clone(),
                AgentView {
                    id: "a2".to_owned(),
                    can_talk: Some(false),
                    builtin: Some("agent".to_owned()),
                    ..AgentView::default()
                },
            ],
        );
        assert_eq!(hidden, ["a2"]);
    }

    #[test]
    fn the_widening_and_the_consulting() {
        let people = people();
        let owner = Audience { mode: AudienceMode::Owner, ..Audience::default() };
        let without = Audience { consultable: false, ..people.clone() };
        // more people or roles let in, or consulting turned back on
        assert!(!audience_widens(&Audience::default(), &people, Some("u0")));
        assert!(audience_widens(
            &people,
            &Audience { user_ids: vec!["u1".to_owned(), "u2".to_owned()], ..people.clone() },
            Some("u0")
        ));
        assert!(!audience_widens(&people, &people, Some("u0")));
        assert!(!audience_widens(&Audience::default(), &owner, Some("u0")));
        assert!(!audience_widens(&Audience::default(), &Audience::default(), Some("u0")));
        assert!(audience_widens(&without, &Audience::default(), Some("u0")));
        assert!(!audience_widens(&people, &Audience { user_ids: vec!["u0".to_owned()], ..people.clone() }, Some("u0")));
        assert!(audience_widens(
            &Audience { user_ids: vec![], role_ids: vec![], ..people.clone() },
            &Audience { user_ids: vec![], role_ids: vec!["r2".to_owned()], ..people.clone() },
            Some("u0")
        ));
        // "other agents may consult"
        assert!(offers_consultable(&people, false));
        assert!(!offers_consultable(&Audience::default(), false));
        assert!(!offers_consultable(&owner, true));
        assert!(offers_consultable(&owner, false));
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["modes"], json!(["everyone", "people", "owner"]));
        assert_eq!(state["audience"]["people"]["mode"], "people");
        assert_eq!(state["audience"]["legacy"]["mode"], "people");
        assert_eq!(state["flags"]["agent"]["canTalk"], true);
        assert_eq!(state["flags"]["agent"]["plan"], true);
        assert_eq!(state["flags"]["closed"]["dm"], true);
        assert_eq!(state["admits"]["owner"], true);
        assert_eq!(state["admits"]["stranger"], false);
        assert_eq!(state["admits"]["unknownRoles"], true);
        assert_eq!(state["with"]["person"]["userIds"], json!(["u1", "u2"]));
        assert_eq!(state["with"]["unknown"], null);
        assert_eq!(state["roles"]["talks"], json!([true, false, true]));
        assert_eq!(state["roles"]["off"]["roleIds"], json!([]));
        assert_eq!(state["org"]["mayAsk"], true);
        assert_eq!(state["org"]["mayAskNo"], false);
        assert_eq!(state["org"]["writes"], json!([true, true, false]));
        assert_eq!(state["org"]["all"], true);
        assert_eq!(state["call"]["member"], "c2");
        assert_eq!(state["call"]["none"], null);
        assert_eq!(state["hidden"], json!(["a2"]));
        assert_eq!(state["widens"]["more"], true);
        assert_eq!(state["widens"]["same"], false);
        assert_eq!(state["widens"]["ownerOnly"], false);
        assert_eq!(state["consultable"]["ownerPlan"], false);
        assert_eq!(state["consultable"]["ownerNoPlan"], true);
        assert_eq!(state["private"]["mode"], "owner");
        assert_eq!(state["private"]["canTalk"], false);
        assert_eq!(state["line"], "people · 1");
    }
}
