#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/right-hand.ts` (Apache 2.0): the workspace's right hand (ADR 0137).
//!
//! Whether an agent is the right hand; its memory as its Memory tab groups it ("Only you" first, then one group per
//! channel it learned in); that a channel's member pickers never offer it, though an @mention reaches it in any channel
//! (never a DM); what the person's DM thinks with while they have no AI of their own (the workspace's key, its plan where
//! that serves them, or that it doesn't); "your AI" as one status (their own plan or one shared with them, the workspace's
//! key, the workspace's plan, or nothing); whether this is their first visit to its DM; the agents a scene shows (the right
//! hand second in the row); whether its name's story still holds; whether its first-run card leads with the plan; whether
//! its greeting offers building the team again; and the cards under its greeting (Connect AI, how agents talk to them).
//! Also whether a team answered the person, why it has no computer, what its computer row says, which computers' audiences
//! a picker names, and what only it does.
//!
//! Words reuse `bdots_routine_view::Words`. Only `botInsights` uses this.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::bdots_routine_view::Words;

/// What only the right hand does, in the order its page lists them, each with the server's grants behind it.
pub const RIGHT_HAND_POWERS: [(&str, &[&str]); 4] = [
    ("team", &["setup:write"]),
    ("routines", &["schedule:write"]),
    ("asYou", &["drive:read", "wiki:read", "issues:read"]),
    ("mentions", &[]),
];

/// Its name and look before the workspace exists.
const RIGHT_HAND_NAME: &str = "Lodi";

/// A memory the right hand keeps.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Memory {
    pub id: String,
    /// A preference of the viewer's, or what came from their DM.
    pub only_you: bool,
    pub channel_id: Option<String>,
    /// The channel it learned in, as its origin says.
    pub origin_channel: Option<String>,
}

/// One group of the right hand's memory list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryAudienceGroup {
    pub key: String,
    /// None: "Only you".
    pub channel: Option<String>,
    pub items: Vec<String>,
}

/// A workspace key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyInfo {
    pub label: String,
    pub provider: String,
}

/// Whether the workspace's AI names a key: present, explicitly none, or an older server that doesn't say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KeyState {
    Present(KeyInfo),
    Null,
    #[default]
    Absent,
}

/// What the workspace thinks with, for the right hand's "your AI".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkspaceAi {
    pub brain: String,
    pub key: KeyState,
    pub owner_id: Option<String>,
    /// The workspace's plan serves this person.
    pub serves_you: bool,
}

/// A sign-in the agent may use.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Account {
    pub id: String,
    pub label: String,
    pub owner_id: Option<String>,
}

/// An agent's saved "who thinks", for "your AI".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrainView {
    pub brain: String,
    pub account: Option<String>,
    pub accounts: Vec<Account>,
    pub workspace_ai: Option<WorkspaceAi>,
}

/// "Your AI" as one status.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MineStatus {
    Own { brain: String, label: Option<String>, owner_id: Option<String> },
    Key { label: Option<String>, provider: Option<String>, maker: Option<String> },
    Plan { brain: String },
    Nobody,
}

impl MineStatus {
    /// The status as its client reads it.
    pub fn to_json(&self) -> Value {
        match self {
            MineStatus::Own { brain, label, owner_id } => json!({
                "kind": "own", "brain": brain, "label": label, "ownerId": owner_id, "provider": null, "maker": null,
            }),
            MineStatus::Key { label, provider, maker } => json!({
                "kind": "key", "brain": null, "label": label, "ownerId": null, "provider": provider, "maker": maker,
            }),
            MineStatus::Plan { brain } => json!({
                "kind": "plan", "brain": brain, "label": null, "ownerId": null, "provider": null, "maker": null,
            }),
            MineStatus::Nobody => json!({
                "kind": "nobody", "brain": null, "label": null, "ownerId": null, "provider": null, "maker": null,
            }),
        }
    }
}

/// The first-run checklist's state for this person.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FirstRunState {
    #[default]
    None,
    Open,
    Complete,
}

impl FirstRunState {
    /// A state read from its word.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "none" => Some(FirstRunState::None),
            "open" => Some(FirstRunState::Open),
            "complete" => Some(FirstRunState::Complete),
            _ => None,
        }
    }
}

/// What its greeting's team-setup offer reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TeamSetupFacts {
    pub no_ai: bool,
    pub ai_known: bool,
    pub creates_agents: bool,
    pub has_team: bool,
    /// The cards under the greeting.
    pub cards: usize,
    pub held: bool,
    pub checklist: FirstRunState,
    pub welcomed: bool,
}

/// What the cards under its greeting read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IntroFacts {
    pub no_ai: bool,
    pub ai_known: bool,
    /// They never picked how agents talk to them.
    pub ask_style: bool,
    pub held: bool,
    /// A no-AI card already answered them in this conversation.
    pub no_ai_card: bool,
    pub checklist: FirstRunState,
    /// The team answered them; none, nothing to wait for.
    pub answered: Option<bool>,
    pub welcomed: bool,
}

fn words(key: &str) -> Words {
    Words { key: key.to_owned(), values: BTreeMap::new(), fallback: None }
}

fn named(key: &str, name: &str) -> Words {
    let mut values = BTreeMap::new();
    values.insert("name".to_owned(), name.to_owned());
    Words { key: key.to_owned(), values, fallback: None }
}

/// Whether an agent is the workspace's right hand.
pub fn is_right_hand(builtin: Option<&str>) -> bool {
    builtin == Some("right_hand")
}

/// The right hand's memory as its Memory tab groups it: "Only you" first, then one group per channel it learned in.
pub fn memory_audience_groups(list: &[Memory]) -> Vec<MemoryAudienceGroup> {
    let mut mine: Vec<String> = Vec::new();
    let mut groups: Vec<MemoryAudienceGroup> = Vec::new();
    for memory in list {
        if memory.only_you {
            mine.push(memory.id.clone());
            continue;
        }
        let key = memory.channel_id.clone().unwrap_or_default();
        match groups.iter_mut().find(|group| group.key == key) {
            Some(group) => group.items.push(memory.id.clone()),
            None => groups.push(MemoryAudienceGroup {
                key,
                channel: memory.origin_channel.clone(),
                items: vec![memory.id.clone()],
            }),
        }
    }
    if !mine.is_empty() {
        groups.insert(0, MemoryAudienceGroup { key: "you".to_owned(), channel: None, items: mine });
    }
    groups
}

/// Whether a channel's member pickers offer the agent: never the right hand, in no channel.
pub fn joins_channels(builtin: &str) -> bool {
    !is_right_hand(Some(builtin))
}

/// Whether an @mention in a conversation of `kind` reaches the agent though it isn't a member there: the right hand, in
/// any channel, never a DM.
pub fn mention_reaches(builtin: &str, kind: &str) -> bool {
    kind == "channel" && is_right_hand(Some(builtin))
}

/// What the person's DM thinks with while they have no AI of their own, as one line: the workspace's key, its plan where
/// that serves them, or that it doesn't.
pub fn right_hand_fallback_words(
    ai: &WorkspaceAi,
    me_id: Option<&str>,
    owner_first: Option<&str>,
    platform: bool,
) -> Words {
    if ai.brain == "model" {
        return match &ai.key {
            KeyState::Present(key) => named("rightHand.settings.fallbackKeyOf", &key.label),
            KeyState::Null if !platform => words("rightHand.settings.fallbackNoKey"),
            KeyState::Null | KeyState::Absent => words("rightHand.settings.fallbackKey"),
        };
    }
    let owner = owner_first.unwrap_or("");
    if !ai.serves_you {
        return named("rightHand.settings.fallbackNone", owner);
    }
    if me_id.is_some() && ai.owner_id.as_deref() == me_id {
        return words("rightHand.settings.fallbackYours");
    }
    named("rightHand.settings.fallbackPlan", owner)
}

/// "Your AI" as one status: their own plan or one shared with them, the workspace's key, its plan, or nothing.
pub fn mine_status(view: Option<&BrainView>, me_id: &str, platform: bool, maker: Option<&str>) -> Option<MineStatus> {
    let view = view?;
    if view.brain != "model" {
        let sign_in = view.account.as_deref().and_then(|id| view.accounts.iter().find(|account| account.id == id));
        let owner_id = sign_in.and_then(|account| account.owner_id.clone()).filter(|owner| owner != me_id);
        return Some(MineStatus::Own {
            brain: view.brain.clone(),
            label: sign_in.map(|account| account.label.clone()),
            owner_id,
        });
    }
    let Some(ai) = &view.workspace_ai else { return Some(MineStatus::Nobody) };
    if ai.brain == "model" {
        return Some(match &ai.key {
            KeyState::Present(key) => {
                MineStatus::Key { label: Some(key.label.clone()), provider: Some(key.provider.clone()), maker: None }
            }
            KeyState::Null if !platform => MineStatus::Nobody,
            KeyState::Null | KeyState::Absent => MineStatus::Key {
                label: maker.map(str::to_owned),
                provider: maker.map(str::to_owned),
                maker: maker.map(str::to_owned),
            },
        });
    }
    Some(if ai.serves_you { MineStatus::Plan { brain: ai.brain.clone() } } else { MineStatus::Nobody })
}

/// Whether this is the person's first visit to the right hand's DM; none while their DMs load or it isn't one of them.
pub fn first_visit_of(dms: &[(String, bool)], agent_id: &str) -> Option<bool> {
    dms.iter().find(|(with_agent, _)| with_agent == agent_id).map(|(_, ever_read)| !*ever_read)
}

/// The agents a scene of the team shows: the right hand in front (second in the row), then the others, four at most.
pub fn scene_team(ids: &[String], lead: Option<&str>) -> Vec<String> {
    let rest: Vec<String> =
        ids.iter().filter(|id| Some(id.as_str()) != lead).take(if lead.is_some() { 3 } else { 4 }).cloned().collect();
    let Some(lead) = lead else { return rest };
    let lead = lead.to_owned();
    if rest.len() > 1 {
        let mut row = vec![rest[0].clone(), lead];
        row.extend(rest[1..].iter().cloned());
        row
    } else {
        let mut row = vec![lead];
        row.extend(rest);
        row
    }
}

/// Where its name comes from is told only while it keeps that name: a renamed one has another story.
pub fn tells_name_story(builtin: Option<&str>, name: &str) -> bool {
    is_right_hand(builtin) && name == RIGHT_HAND_NAME
}

/// Whether its first-run card leads with the plan for this person.
pub fn leads_with_plan(builtin: &str, has_setup: bool, owner: bool, waits_for_plan: bool, pay: bool) -> bool {
    is_right_hand(Some(builtin)) && has_setup && owner && waits_for_plan && pay
}

/// Whether its greeting of someone who joined the workspace asks them one thing.
pub fn welcomes_member(meta: &Value) -> bool {
    meta.get("bodyCode").and_then(Value::as_str) == Some("welcome_member")
}

/// Whether its greeting ends with the way to build the team again.
pub fn offers_team_setup(facts: &TeamSetupFacts) -> bool {
    facts.ai_known
        && !facts.no_ai
        && !facts.held
        && !facts.welcomed
        && facts.creates_agents
        && facts.has_team
        && facts.cards == 0
        && facts.checklist != FirstRunState::Open
}

/// The cards under its greeting at the top of its DM, one question at a time.
pub fn intro_cards(facts: &IntroFacts) -> Vec<&'static str> {
    if facts.checklist == FirstRunState::Open {
        return Vec::new();
    }
    if facts.no_ai && !facts.held && facts.checklist != FirstRunState::Complete {
        return if facts.no_ai_card { Vec::new() } else { vec!["connect"] };
    }
    if facts.welcomed {
        return Vec::new();
    }
    if facts.ask_style && facts.ai_known && !facts.held && facts.answered != Some(false) {
        return vec!["style"];
    }
    Vec::new()
}

/// A team agent has worked: the person's first task had its answer, or a routine ran.
pub fn team_answered(team: &[String], statuses: Option<&[(String, Option<i64>)]>) -> bool {
    if team.is_empty() {
        return true;
    }
    statuses.is_some_and(|statuses| {
        statuses.iter().any(|(agent_id, active_at)| active_at.is_some() && team.contains(agent_id))
    })
}

/// Why the right hand has no computer for anyone in this workspace, by the line that tells it.
pub fn right_hand_no_computer(reason: Option<&str>, self_host: bool) -> Option<&'static str> {
    if reason != Some("no_home") {
        return None;
    }
    Some(if self_host { "rightHand.computerNoHomeServer" } else { "rightHand.computerNoHome" })
}

/// What its "Computer" row says of the viewer's own place: kept apart, or only a folder on a computer that runs them all
/// as one.
pub fn right_hand_computer_line(mode: Option<&str>) -> &'static str {
    if mode == Some("single") { "rightHand.computerOneUser" } else { "rightHand.computerYours" }
}

/// What a computer of theirs says under its name in the picker: whether it is online, and who else may use it.
pub fn place_audience_key(audience: &str) -> &'static str {
    match audience {
        "owner" => "rightHand.place.onlyYou",
        "people" => "rightHand.place.people",
        _ => "rightHand.place.everyone",
    }
}

fn words_json(words: &Words) -> Value {
    json!({ "key": words.key, "values": words.values, "fallback": words.fallback })
}

/// The state the card reads.
pub fn view() -> Value {
    let memories = vec![
        Memory { id: "m1".to_owned(), only_you: true, channel_id: Some("c1".to_owned()), origin_channel: None },
        Memory {
            id: "m2".to_owned(),
            only_you: false,
            channel_id: Some("c1".to_owned()),
            origin_channel: Some("dev".to_owned()),
        },
        Memory {
            id: "m3".to_owned(),
            only_you: false,
            channel_id: Some("c2".to_owned()),
            origin_channel: Some("ops".to_owned()),
        },
        Memory {
            id: "m4".to_owned(),
            only_you: false,
            channel_id: Some("c1".to_owned()),
            origin_channel: Some("dev".to_owned()),
        },
        Memory { id: "m5".to_owned(), only_you: false, channel_id: None, origin_channel: None },
    ];
    let groups = memory_audience_groups(&memories);
    let key = KeyState::Present(KeyInfo { label: "Acme key".to_owned(), provider: "anthropic".to_owned() });
    let ai_key = WorkspaceAi { brain: "model".to_owned(), key: key.clone(), owner_id: None, serves_you: false };
    let ai_none = WorkspaceAi { key: KeyState::Null, ..ai_key.clone() };
    let ai_plan = WorkspaceAi {
        brain: "claude_code".to_owned(),
        key: KeyState::Absent,
        owner_id: Some("u2".to_owned()),
        serves_you: true,
    };
    let view_own = BrainView {
        brain: "claude_code".to_owned(),
        account: Some("a1".to_owned()),
        accounts: vec![Account { id: "a1".to_owned(), label: "Work".to_owned(), owner_id: Some("u2".to_owned()) }],
        workspace_ai: None,
    };
    let view_key = BrainView {
        brain: "model".to_owned(),
        account: None,
        accounts: Vec::new(),
        workspace_ai: Some(ai_key.clone()),
    };
    let view_plan = BrainView {
        brain: "model".to_owned(),
        account: None,
        accounts: Vec::new(),
        workspace_ai: Some(ai_plan.clone()),
    };
    let ids = vec!["a1".to_owned(), "a2".to_owned(), "a3".to_owned(), "a4".to_owned(), "a5".to_owned()];
    let statuses = Some(vec![("a2".to_owned(), Some(1_000)), ("a3".to_owned(), None)]);
    let fallback_key = right_hand_fallback_words(&ai_key, Some("u1"), None, false);
    let fallback_platform = right_hand_fallback_words(&ai_none, Some("u1"), None, true);
    let fallback_plan = right_hand_fallback_words(&ai_plan, Some("u1"), Some("Theo"), false);
    json!({
        "headline": format!("{} powers · {} groups", RIGHT_HAND_POWERS.len(), groups.len()),
        "tone": "accent",
        "icon": "hand.raised",
        "defaultName": RIGHT_HAND_NAME,
        "powers": RIGHT_HAND_POWERS.iter().map(|(id, grants)| json!({ "id": id, "grants": grants })).collect::<Vec<_>>(),
        "flags": {
            "rightHand": is_right_hand(Some("right_hand")),
            "other": is_right_hand(Some("agent")),
            "joins": [joins_channels("right_hand"), joins_channels("agent")],
            "reaches": [mention_reaches("right_hand", "channel"), mention_reaches("right_hand", "dm")],
            "nameStory": [tells_name_story(Some("right_hand"), RIGHT_HAND_NAME), tells_name_story(Some("right_hand"), "Ada")],
        },
        "memory": groups.iter().map(|group| json!({
            "key": group.key,
            "channel": group.channel,
            "items": group.items,
        })).collect::<Vec<_>>(),
        "fallback": {
            "key": words_json(&fallback_key),
            "platform": words_json(&fallback_platform),
            "plan": words_json(&fallback_plan),
            "none": words_json(&right_hand_fallback_words(&WorkspaceAi { serves_you: false, ..ai_plan.clone() }, Some("u1"), Some("Theo"), false)),
            "yours": words_json(&right_hand_fallback_words(&WorkspaceAi { owner_id: Some("u1".to_owned()), ..ai_plan.clone() }, Some("u1"), None, false)),
            "noKey": words_json(&right_hand_fallback_words(&ai_none, Some("u1"), None, false)),
        },
        "mine": {
            "own": mine_status(Some(&view_own), "u1", false, None).map(|status| status.to_json()),
            "key": mine_status(Some(&view_key), "u1", false, None).map(|status| status.to_json()),
            "platform": mine_status(Some(&BrainView { workspace_ai: Some(ai_none.clone()), ..view_key.clone() }), "u1", true, Some("anthropic")).map(|status| status.to_json()),
            "plan": mine_status(Some(&view_plan), "u1", false, None).map(|status| status.to_json()),
            "nobody": mine_status(Some(&BrainView { workspace_ai: Some(WorkspaceAi { serves_you: false, ..ai_plan.clone() }), ..view_plan.clone() }), "u1", false, None).map(|status| status.to_json()),
            "none": mine_status(None, "u1", false, None),
        },
        "firstVisit": {
            "never": first_visit_of(&[("a1".to_owned(), false)], "a1"),
            "read": first_visit_of(&[("a1".to_owned(), true)], "a1"),
            "unknown": first_visit_of(&[], "a1"),
        },
        "scene": scene_team(&ids, Some("a3")),
        "sceneNone": scene_team(&ids, None),
        "plan": {
            "leads": leads_with_plan("right_hand", true, true, true, true),
            "noPay": leads_with_plan("right_hand", true, true, true, false),
            "notRightHand": leads_with_plan("agent", true, true, true, true),
        },
        "welcomes": { "greeting": welcomes_member(&json!({ "bodyCode": "welcome_member" })), "other": welcomes_member(&json!({})) },
        "teamSetup": {
            "offers": offers_team_setup(&TeamSetupFacts { ai_known: true, creates_agents: true, has_team: true, ..TeamSetupFacts::default() }),
            "open": offers_team_setup(&TeamSetupFacts { ai_known: true, creates_agents: true, has_team: true, checklist: FirstRunState::Open, ..TeamSetupFacts::default() }),
            "held": offers_team_setup(&TeamSetupFacts { ai_known: true, creates_agents: true, has_team: true, held: true, ..TeamSetupFacts::default() }),
        },
        "cards": {
            "connect": intro_cards(&IntroFacts { no_ai: true, ai_known: true, ..IntroFacts::default() }),
            "connectAfterCard": intro_cards(&IntroFacts { no_ai: true, ai_known: true, no_ai_card: true, ..IntroFacts::default() }),
            "style": intro_cards(&IntroFacts { ask_style: true, ai_known: true, ..IntroFacts::default() }),
            "styleWaiting": intro_cards(&IntroFacts { ask_style: true, ai_known: true, answered: Some(false), ..IntroFacts::default() }),
            "open": intro_cards(&IntroFacts { no_ai: true, ai_known: true, checklist: FirstRunState::Open, ..IntroFacts::default() }),
        },
        "answered": [team_answered(&["a1".to_owned()], statuses.as_deref()), team_answered(&["a1".to_owned()], None), team_answered(&[], None)],
        "computer": {
            "noHome": right_hand_no_computer(Some("no_home"), false),
            "server": right_hand_no_computer(Some("no_home"), true),
            "other": right_hand_no_computer(Some("offline"), false),
            "single": right_hand_computer_line(Some("single")),
            "yours": right_hand_computer_line(Some("system")),
        },
        "audiences": { "owner": place_audience_key("owner"), "people": place_audience_key("people"), "everyone": place_audience_key("team") },
        "line": format!("{} · {}", RIGHT_HAND_POWERS.len(), groups.len()),
        "summary": [
            { "key": "powers", "value": RIGHT_HAND_POWERS.len().to_string() },
            { "key": "groups", "value": groups.len().to_string() },
            { "key": "name", "value": RIGHT_HAND_NAME.to_owned() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory(id: &str, only_you: bool, channel: Option<&str>, origin: Option<&str>) -> Memory {
        Memory {
            id: id.to_owned(),
            only_you,
            channel_id: channel.map(str::to_owned),
            origin_channel: origin.map(str::to_owned),
        }
    }

    #[test]
    fn the_memory_and_the_flags() {
        // the right hand itself
        assert!(is_right_hand(Some("right_hand")));
        assert!(!is_right_hand(Some("agent")));
        assert!(!is_right_hand(None));
        assert!(!joins_channels("right_hand"));
        assert!(joins_channels("agent"));
        assert!(mention_reaches("right_hand", "channel"));
        assert!(!mention_reaches("right_hand", "dm"));
        assert!(!mention_reaches("agent", "channel"));
        // its memory as its Memory tab groups it
        let list = [
            memory("m1", true, Some("c1"), Some("dev")),
            memory("m2", false, Some("c1"), Some("dev")),
            memory("m3", false, Some("c2"), Some("ops")),
            memory("m4", false, Some("c1"), Some("dev")),
            memory("m5", false, None, None),
        ];
        let groups = memory_audience_groups(&list);
        assert_eq!(groups.len(), 4);
        assert_eq!(groups[0].key, "you");
        assert_eq!(groups[0].channel, None);
        assert_eq!(groups[0].items, ["m1"]);
        assert_eq!((groups[1].key.as_str(), groups[1].channel.as_deref()), ("c1", Some("dev")));
        assert_eq!(groups[1].items, ["m2", "m4"]);
        assert_eq!(groups[2].channel.as_deref(), Some("ops"));
        assert_eq!((groups[3].key.as_str(), groups[3].channel.as_deref()), ("", None));
        assert_eq!(memory_audience_groups(&[]), Vec::<MemoryAudienceGroup>::new());
        // the name's story, the plan's lead, a greeting
        assert!(tells_name_story(Some("right_hand"), "Lodi"));
        assert!(!tells_name_story(Some("right_hand"), "Ada"));
        assert!(!tells_name_story(Some("agent"), "Lodi"));
        assert!(leads_with_plan("right_hand", true, true, true, true));
        assert!(!leads_with_plan("right_hand", true, true, true, false));
        assert!(!leads_with_plan("agent", true, true, true, true));
        assert!(welcomes_member(&json!({ "bodyCode": "welcome_member" })));
        assert!(!welcomes_member(&json!({})));
    }

    #[test]
    fn the_fallback_and_the_status() {
        let key = KeyState::Present(KeyInfo { label: "Key".to_owned(), provider: "anthropic".to_owned() });
        let ai_key = WorkspaceAi { brain: "model".to_owned(), key: key.clone(), ..WorkspaceAi::default() };
        let words = right_hand_fallback_words(&ai_key, Some("u1"), None, false);
        assert_eq!(words.key, "rightHand.settings.fallbackKeyOf");
        assert_eq!(words.values.get("name").map(String::as_str), Some("Key"));
        let none = WorkspaceAi { key: KeyState::Null, ..ai_key.clone() };
        assert_eq!(right_hand_fallback_words(&none, Some("u1"), None, false).key, "rightHand.settings.fallbackNoKey");
        assert_eq!(right_hand_fallback_words(&none, Some("u1"), None, true).key, "rightHand.settings.fallbackKey");
        let plan = WorkspaceAi {
            brain: "claude_code".to_owned(),
            owner_id: Some("u2".to_owned()),
            serves_you: true,
            ..WorkspaceAi::default()
        };
        let theirs = right_hand_fallback_words(&plan, Some("u1"), Some("Theo"), false);
        assert_eq!(theirs.key, "rightHand.settings.fallbackPlan");
        assert_eq!(theirs.values.get("name").map(String::as_str), Some("Theo"));
        assert_eq!(right_hand_fallback_words(&plan, Some("u2"), None, false).key, "rightHand.settings.fallbackYours");
        let not_served = WorkspaceAi { serves_you: false, ..plan.clone() };
        assert_eq!(
            right_hand_fallback_words(&not_served, Some("u1"), Some("Theo"), false).key,
            "rightHand.settings.fallbackNone"
        );
        // your AI as one status
        let own = BrainView {
            brain: "claude_code".to_owned(),
            account: Some("a1".to_owned()),
            accounts: vec![Account { id: "a1".to_owned(), label: "Work".to_owned(), owner_id: Some("u2".to_owned()) }],
            workspace_ai: None,
        };
        match mine_status(Some(&own), "u1", false, None).unwrap_or(MineStatus::Nobody) {
            MineStatus::Own { brain, label, owner_id } => {
                assert_eq!(brain, "claude_code");
                assert_eq!(label.as_deref(), Some("Work"));
                assert_eq!(owner_id.as_deref(), Some("u2"));
            }
            _ => panic!("expected their own"),
        }
        let mine = mine_status(Some(&own), "u2", false, None).unwrap_or(MineStatus::Nobody);
        match mine {
            MineStatus::Own { owner_id, .. } => assert_eq!(owner_id, None),
            _ => panic!("expected their own"),
        }
        let key_view =
            BrainView { brain: "model".to_owned(), workspace_ai: Some(ai_key.clone()), ..BrainView::default() };
        match mine_status(Some(&key_view), "u1", false, None).unwrap_or(MineStatus::Nobody) {
            MineStatus::Key { label, provider, .. } => {
                assert_eq!(label.as_deref(), Some("Key"));
                assert_eq!(provider.as_deref(), Some("anthropic"));
            }
            _ => panic!("expected the key"),
        }
        assert_eq!(
            mine_status(Some(&key_view), "u1", false, None),
            Some(MineStatus::Key {
                label: Some("Key".to_owned()),
                provider: Some("anthropic".to_owned()),
                maker: None
            })
        );
        let platform_view = BrainView { workspace_ai: Some(none.clone()), ..key_view.clone() };
        assert_eq!(mine_status(Some(&platform_view), "u1", false, None), Some(MineStatus::Nobody));
        match mine_status(Some(&platform_view), "u1", true, Some("anthropic")).unwrap_or(MineStatus::Nobody) {
            MineStatus::Key { maker, .. } => assert_eq!(maker.as_deref(), Some("anthropic")),
            _ => panic!("expected the server's key"),
        }
        let plan_view =
            BrainView { brain: "model".to_owned(), workspace_ai: Some(plan.clone()), ..BrainView::default() };
        assert_eq!(
            mine_status(Some(&plan_view), "u1", false, None),
            Some(MineStatus::Plan { brain: "claude_code".to_owned() })
        );
        let not_served_view = BrainView { workspace_ai: Some(not_served), ..plan_view.clone() };
        assert_eq!(mine_status(Some(&not_served_view), "u1", false, None), Some(MineStatus::Nobody));
        assert_eq!(mine_status(None, "u1", false, None), None);
        // a first visit
        assert_eq!(first_visit_of(&[("a1".to_owned(), false)], "a1"), Some(true));
        assert_eq!(first_visit_of(&[("a1".to_owned(), true)], "a1"), Some(false));
        assert_eq!(first_visit_of(&[], "a1"), None);
    }

    #[test]
    fn the_scene_and_the_cards() {
        // the right hand second in the row, four at most
        let ids = ["a1".to_owned(), "a2".to_owned(), "a3".to_owned(), "a4".to_owned(), "a5".to_owned()];
        assert_eq!(scene_team(&ids, Some("a3")), ["a1", "a3", "a2", "a4"]);
        assert_eq!(scene_team(&ids, None), ["a1", "a2", "a3", "a4"]);
        assert_eq!(scene_team(&["a1".to_owned(), "a2".to_owned()], Some("a1")), ["a1", "a2"]);
        assert_eq!(scene_team(&[], Some("a1")), ["a1"]);
        // its greeting offers building the team again
        let facts =
            TeamSetupFacts { ai_known: true, creates_agents: true, has_team: true, ..TeamSetupFacts::default() };
        assert!(offers_team_setup(&facts));
        assert!(!offers_team_setup(&TeamSetupFacts { checklist: FirstRunState::Open, ..facts.clone() }));
        assert!(!offers_team_setup(&TeamSetupFacts { held: true, ..facts.clone() }));
        assert!(!offers_team_setup(&TeamSetupFacts { welcomed: true, ..facts.clone() }));
        assert!(!offers_team_setup(&TeamSetupFacts { cards: 1, ..facts.clone() }));
        assert!(!offers_team_setup(&TeamSetupFacts { no_ai: true, ..facts.clone() }));
        assert!(!offers_team_setup(&TeamSetupFacts { has_team: false, ..facts.clone() }));
        assert!(!offers_team_setup(&TeamSetupFacts { ai_known: false, ..facts.clone() }));
        // one question at a time
        assert_eq!(intro_cards(&IntroFacts { no_ai: true, ai_known: true, ..IntroFacts::default() }), ["connect"]);
        assert_eq!(
            intro_cards(&IntroFacts { no_ai: true, ai_known: true, no_ai_card: true, ..IntroFacts::default() }),
            Vec::<&str>::new()
        );
        assert_eq!(
            intro_cards(&IntroFacts {
                no_ai: true,
                ai_known: true,
                checklist: FirstRunState::Complete,
                ask_style: true,
                ..IntroFacts::default()
            }),
            ["style"]
        );
        assert!(
            intro_cards(&IntroFacts {
                ask_style: true,
                ai_known: true,
                answered: Some(false),
                ..IntroFacts::default()
            })
            .is_empty()
        );
        assert!(
            intro_cards(&IntroFacts {
                no_ai: true,
                ai_known: true,
                checklist: FirstRunState::Open,
                ..IntroFacts::default()
            })
            .is_empty()
        );
        assert!(
            intro_cards(&IntroFacts { ask_style: true, ai_known: true, welcomed: true, ..IntroFacts::default() })
                .is_empty()
        );
        // a team answered, and why there is no computer
        let team = ["a1".to_owned()];
        let statuses = [("a1".to_owned(), Some(1)), ("a2".to_owned(), None)];
        assert!(team_answered(&team, Some(&statuses)));
        assert!(!team_answered(&team, Some(&[("a2".to_owned(), Some(1))])));
        assert!(team_answered(&[], None));
        assert!(!team_answered(&team, None));
        assert_eq!(right_hand_no_computer(Some("no_home"), false), Some("rightHand.computerNoHome"));
        assert_eq!(right_hand_no_computer(Some("no_home"), true), Some("rightHand.computerNoHomeServer"));
        assert_eq!(right_hand_no_computer(Some("offline"), false), None);
        assert_eq!(right_hand_computer_line(Some("single")), "rightHand.computerOneUser");
        assert_eq!(right_hand_computer_line(Some("system")), "rightHand.computerYours");
        assert_eq!(place_audience_key("owner"), "rightHand.place.onlyYou");
        assert_eq!(place_audience_key("people"), "rightHand.place.people");
        assert_eq!(place_audience_key("team"), "rightHand.place.everyone");
        assert_eq!(RIGHT_HAND_POWERS.len(), 4);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["defaultName"], "Lodi");
        assert_eq!(state["powers"].as_array().unwrap().len(), 4);
        assert_eq!(state["powers"][2]["id"], "asYou");
        assert_eq!(state["powers"][2]["grants"][0], "drive:read");
        assert_eq!(state["flags"]["rightHand"], true);
        assert_eq!(state["flags"]["joins"], json!([false, true]));
        assert_eq!(state["flags"]["reaches"], json!([true, false]));
        assert_eq!(state["flags"]["nameStory"], json!([true, false]));
        assert_eq!(state["memory"].as_array().unwrap().len(), 4);
        assert_eq!(state["memory"][0]["key"], "you");
        assert_eq!(state["memory"][1]["items"], json!(["m2", "m4"]));
        assert_eq!(state["fallback"]["key"]["key"], "rightHand.settings.fallbackKeyOf");
        assert_eq!(state["fallback"]["noKey"]["key"], "rightHand.settings.fallbackNoKey");
        assert_eq!(state["fallback"]["platform"]["key"], "rightHand.settings.fallbackKey");
        assert_eq!(state["fallback"]["plan"]["key"], "rightHand.settings.fallbackPlan");
        assert_eq!(state["fallback"]["yours"]["key"], "rightHand.settings.fallbackYours");
        assert_eq!(state["fallback"]["none"]["key"], "rightHand.settings.fallbackNone");
        assert_eq!(state["mine"]["own"]["kind"], "own");
        assert_eq!(state["mine"]["own"]["ownerId"], "u2");
        assert_eq!(state["mine"]["key"]["kind"], "key");
        assert_eq!(state["mine"]["platform"]["maker"], "anthropic");
        assert_eq!(state["mine"]["plan"]["brain"], "claude_code");
        assert_eq!(state["mine"]["nobody"]["kind"], "nobody");
        assert_eq!(state["mine"]["none"], null);
        assert_eq!(state["firstVisit"]["never"], true);
        assert_eq!(state["firstVisit"]["read"], false);
        assert_eq!(state["firstVisit"]["unknown"], null);
        assert_eq!(state["scene"], json!(["a1", "a3", "a2", "a4"]));
        assert_eq!(state["sceneNone"], json!(["a1", "a2", "a3", "a4"]));
        assert_eq!(state["plan"]["leads"], true);
        assert_eq!(state["plan"]["noPay"], false);
        assert_eq!(state["welcomes"]["greeting"], true);
        assert_eq!(state["teamSetup"]["offers"], true);
        assert_eq!(state["teamSetup"]["open"], false);
        assert_eq!(state["cards"]["connect"], json!(["connect"]));
        assert_eq!(state["cards"]["style"], json!(["style"]));
        assert_eq!(state["cards"]["styleWaiting"], json!([]));
        assert_eq!(state["answered"], json!([true, false, true]));
        assert_eq!(state["computer"]["noHome"], "rightHand.computerNoHome");
        assert_eq!(state["computer"]["server"], "rightHand.computerNoHomeServer");
        assert_eq!(state["computer"]["other"], null);
        assert_eq!(state["computer"]["single"], "rightHand.computerOneUser");
        assert_eq!(state["audiences"]["owner"], "rightHand.place.onlyYou");
        assert_eq!(state["line"], "4 · 4");
        assert_eq!(state["summary"][2]["value"], "Lodi");
    }
}
