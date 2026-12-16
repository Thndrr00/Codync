#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `apps/mobile/src/features/agents/edit.ts` and `new-agent.ts` (Apache 2.0):
//! an agent's look and who may change what, what a save sends, and "Criar agente"'s phone steps — where each one is,
//! what keeps it from going on, and how deep the flow sits on the stack.
//!
//! A look always has every part ("none" when it wears nothing); a custom `#rrggbb` is a color too. A save sends only
//! the fields that changed and the viewer may change; the owner always edits its agent, and its own person also its
//! look and whether others may consult it. Only `botInsights` uses this.
//!
//! `bdots_avatar` tells a custom hex color; `bdots_me` holds the @ rule the server uses.

use std::collections::BTreeSet;

use serde_json::{Value, json};

/// The preset colors; a custom `#rrggbb` is a color too.
pub const AGENT_COLORS: &[&str] = &["sky", "indigo", "violet", "rose", "amber", "green", "teal", "graphite"];

/// The eyes an agent may wear.
pub const AGENT_EYES: &[&str] = &["round", "dots", "wide", "happy", "sleepy"];

/// What an agent may wear; "none" is wearing nothing.
pub const AGENT_ACCESSORIES: &[&str] =
    &["none", "hat", "cap", "headphones", "bow", "crown", "antenna", "headset", "beanie", "party", "flower", "scarf"];

/// "Criar agente"'s steps that fit a thumb.
pub const NEW_AGENT_STEPS: &[&str] = &["role", "identity", "instructions", "review"];

/// Each step's screen, pushed over the flow's first.
pub const PHONE_STEP_HREFS: &[(&str, &str)] = &[
    ("role", "/new-agent/role"),
    ("identity", "/new-agent/identity"),
    ("instructions", "/new-agent/instructions"),
    ("review", "/new-agent/review"),
];

/// How many source apps the import row shows.
pub const IMPORT_MARKS: usize = 3;

/// How many looks "shuffle" tries before settling for another color.
pub const SHUFFLE_TRIES: usize = 6;

/// An agent's look with every part set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FullLook {
    pub color: String,
    pub eyes: String,
    pub accessory: String,
}

/// What one may change of an agent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AgentEditField {
    Name,
    Role,
    Instructions,
    Look,
    Consultable,
}

impl AgentEditField {
    pub fn as_str(self) -> &'static str {
        match self {
            AgentEditField::Name => "name",
            AgentEditField::Role => "role",
            AgentEditField::Instructions => "instructions",
            AgentEditField::Look => "look",
            AgentEditField::Consultable => "consultable",
        }
    }
}

/// Who may talk to the agent; here only its `consultable` switch changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Audience {
    pub consultable: bool,
}

/// The agent as the form edits it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentDraft {
    pub name: String,
    /// Its @.
    pub handle: String,
    pub role: String,
    pub instructions: String,
    pub look: FullLook,
    pub audience: Audience,
}

/// What a save sends: only the fields that changed and may be changed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentChanges {
    pub name: Option<String>,
    pub handle: Option<String>,
    pub role: Option<String>,
    pub instructions: Option<String>,
    pub appearance: Option<FullLook>,
    pub audience: Option<Audience>,
}

impl AgentChanges {
    /// Whether the save has anything to send.
    pub fn any(&self) -> bool {
        self.name.is_some()
            || self.handle.is_some()
            || self.role.is_some()
            || self.instructions.is_some()
            || self.appearance.is_some()
            || self.audience.is_some()
    }
}

/// A step of "Criar agente" on the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhoneStep {
    Role,
    Identity,
    Instructions,
    Review,
}

impl PhoneStep {
    pub fn as_str(self) -> &'static str {
        match self {
            PhoneStep::Role => "role",
            PhoneStep::Identity => "identity",
            PhoneStep::Instructions => "instructions",
            PhoneStep::Review => "review",
        }
    }
}

/// The draft "Criar agente" fills.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhoneDraft {
    pub role: Option<String>,
    pub name: String,
    pub handle: String,
    /// Handles already used, by agents or people.
    pub taken: BTreeSet<String>,
}

/// A known value, or the fallback.
fn pick<'a>(list: &'a [&str], value: Option<&str>, fallback: &'a str) -> &'a str {
    value.filter(|value| list.contains(value)).unwrap_or(fallback)
}

/// A stored color the engine can draw: a preset or a custom `#rrggbb` (lowercased), else none.
pub fn color_of(value: Option<&str>) -> Option<String> {
    let value = value?;
    if AGENT_COLORS.contains(&value) {
        Some(value.to_owned())
    } else if crate::bdots_avatar::is_hex_color(value) {
        Some(value.to_lowercase())
    } else {
        None
    }
}

/// An agent's look with every part set ("none" when it wears nothing).
pub fn full_look(color: Option<&str>, eyes: Option<&str>, accessory: Option<&str>) -> FullLook {
    FullLook {
        color: color_of(color).unwrap_or_else(|| "sky".to_owned()),
        eyes: pick(AGENT_EYES, eyes, "round").to_owned(),
        accessory: pick(AGENT_ACCESSORIES, accessory, "none").to_owned(),
    }
}

/// Whether two looks are the same.
pub fn same_look(left: &FullLook, right: &FullLook) -> bool {
    left == right
}

/// "Shuffle": a look different from `current`, from the randoms it is given.
pub fn shuffle_look(current: &FullLook, rand: &mut impl FnMut() -> f64) -> FullLook {
    let index = |list: &[&str], random: f64| ((random * list.len() as f64).floor() as usize).min(list.len() - 1);
    for _ in 0..SHUFFLE_TRIES {
        let next = FullLook {
            color: AGENT_COLORS[index(AGENT_COLORS, rand())].to_owned(),
            eyes: AGENT_EYES[index(AGENT_EYES, rand())].to_owned(),
            accessory: AGENT_ACCESSORIES[index(AGENT_ACCESSORIES, rand())].to_owned(),
        };
        if !same_look(&next, current) {
            return next;
        }
    }
    FullLook {
        color: AGENT_COLORS
            .iter()
            .find(|color| **color != current.color.as_str())
            .map_or_else(|| current.color.clone(), |color| (*color).to_owned()),
        eyes: current.eyes.clone(),
        accessory: current.accessory.clone(),
    }
}

/// Who manages the agent changes everything; who edits it its role and instructions; its own person its look too.
pub fn editable_fields(admin: bool, editor: bool, owner: bool) -> BTreeSet<AgentEditField> {
    if admin {
        return [
            AgentEditField::Name,
            AgentEditField::Role,
            AgentEditField::Instructions,
            AgentEditField::Look,
            AgentEditField::Consultable,
        ]
        .into_iter()
        .collect();
    }
    let mut out = BTreeSet::new();
    if editor || owner {
        out.insert(AgentEditField::Role);
        out.insert(AgentEditField::Instructions);
    }
    if owner {
        out.insert(AgentEditField::Look);
        out.insert(AgentEditField::Consultable);
    }
    out
}

/// What a save sends: only the fields that changed and may be changed; none when there is nothing.
pub fn agent_changes(
    saved: &AgentDraft,
    draft: &AgentDraft,
    fields: &BTreeSet<AgentEditField>,
) -> Option<AgentChanges> {
    let mut out = AgentChanges::default();
    let name = draft.name.trim();
    if fields.contains(&AgentEditField::Name) && !name.is_empty() && name != saved.name {
        out.name = Some(name.to_owned());
    }
    // Whoever may rename it moves its @ too.
    if fields.contains(&AgentEditField::Name) && draft.handle != saved.handle {
        out.handle = Some(draft.handle.clone());
    }
    if fields.contains(&AgentEditField::Role) && draft.role.trim() != saved.role.trim() {
        out.role = Some(draft.role.trim().to_owned());
    }
    if fields.contains(&AgentEditField::Instructions) && draft.instructions != saved.instructions {
        out.instructions = Some(draft.instructions.clone());
    }
    if fields.contains(&AgentEditField::Look) && !same_look(&draft.look, &saved.look) {
        out.appearance = Some(draft.look.clone());
    }
    if fields.contains(&AgentEditField::Consultable) && draft.audience.consultable != saved.audience.consultable {
        out.audience = Some(draft.audience);
    }
    out.any().then_some(out)
}

/// What is wrong with a new agent's @: empty, not one, or taken.
pub fn handle_problem(handle: &str, taken: &BTreeSet<String>) -> Option<&'static str> {
    if handle.is_empty() {
        Some("empty")
    } else if !crate::bdots_me::valid_handle(handle) {
        Some("format")
    } else if taken.contains(handle) {
        Some("taken")
    } else {
        None
    }
}

/// Whether a step can't go on yet.
pub fn step_blocked(step: PhoneStep, draft: &PhoneDraft) -> bool {
    match step {
        PhoneStep::Role => draft.role.is_none(),
        PhoneStep::Identity => draft.name.trim().is_empty() || handle_problem(&draft.handle, &draft.taken).is_some(),
        PhoneStep::Instructions | PhoneStep::Review => false,
    }
}

/// The first step that can't go on; none when the agent can be created.
pub fn first_blocked_step(draft: &PhoneDraft) -> Option<PhoneStep> {
    [PhoneStep::Role, PhoneStep::Identity, PhoneStep::Instructions, PhoneStep::Review]
        .into_iter()
        .find(|step| step_blocked(*step, draft))
}

/// The step that comes after `step`; none after Review.
pub fn next_step(step: PhoneStep) -> Option<PhoneStep> {
    match step {
        PhoneStep::Role => Some(PhoneStep::Identity),
        PhoneStep::Identity => Some(PhoneStep::Instructions),
        PhoneStep::Instructions => Some(PhoneStep::Review),
        PhoneStep::Review => None,
    }
}

/// A step opened from Review to change it, pushed over Review; `tried` says Criar found it can't go on.
pub fn change_href(step: PhoneStep, tried: bool) -> String {
    let href = PHONE_STEP_HREFS.iter().find(|(name, _)| *name == step.as_str()).map_or("", |(_, href)| *href);
    format!("{href}?change=1{}", if tried { "&tried=1" } else { "" })
}

/// Where a step stands in its flow, counted from the step the flow started on; none on a proposal's review.
pub fn step_of(entry: PhoneStep, step: PhoneStep) -> Option<(usize, usize)> {
    let start = NEW_AGENT_STEPS.iter().position(|name| *name == entry.as_str())?;
    let steps = &NEW_AGENT_STEPS[start..];
    let at = steps.iter().position(|name| *name == step.as_str())?;
    (steps.len() >= 2).then_some((at + 1, steps.len()))
}

/// How many of the flow's screens are on top of the stack, so finishing leaves all of them at once.
pub fn flow_depth(routes: &[String]) -> usize {
    let mut depth = 0;
    for name in routes.iter().rev() {
        if !name.starts_with("new-agent/") {
            break;
        }
        depth += 1;
        if name == "new-agent/index" {
            break;
        }
    }
    depth
}

/// A look for the card.
fn look_json(look: &FullLook) -> Value {
    json!({ "color": look.color, "eyes": look.eyes, "accessory": look.accessory })
}

/// The state the card reads.
pub fn view() -> Value {
    let saved = AgentDraft {
        name: "Ada".to_owned(),
        handle: "ada".to_owned(),
        role: "Lead".to_owned(),
        instructions: "Sé breve.".to_owned(),
        look: full_look(Some("sky"), Some("round"), Some("none")),
        audience: Audience { consultable: true },
    };
    let draft = AgentDraft {
        name: " Ada Lovelace ".to_owned(),
        handle: "ada-l".to_owned(),
        role: " Líder ".to_owned(),
        instructions: "Sé muy breve.".to_owned(),
        look: full_look(Some("rose"), Some("happy"), Some("crown")),
        audience: Audience { consultable: false },
    };
    let admin = editable_fields(true, false, false);
    let owner = editable_fields(false, false, true);
    let viewer = editable_fields(false, false, false);
    let changes = agent_changes(&saved, &draft, &admin);
    let mut sequence = [0.9, 0.1, 0.2, 0.3, 0.4].into_iter().cycle();
    let shuffled = shuffle_look(&saved.look, &mut || sequence.next().unwrap_or(0.0));
    let blocked = PhoneDraft {
        role: None,
        name: String::new(),
        handle: String::new(),
        taken: BTreeSet::from(["ada".to_owned()]),
    };
    let ready = PhoneDraft {
        role: Some("engineer".to_owned()),
        name: "Ada".to_owned(),
        handle: "ada".to_owned(),
        taken: BTreeSet::from(["ada".to_owned()]),
    };
    let taken = BTreeSet::from(["ada".to_owned()]);
    json!({
        "headline": format!("{} colors · {} eyes · {} accessories", AGENT_COLORS.len(), AGENT_EYES.len(), AGENT_ACCESSORIES.len()),
        "tone": "accent",
        "icon": "paintbrush",
        "colors": AGENT_COLORS,
        "eyes": AGENT_EYES,
        "accessories": AGENT_ACCESSORIES,
        "looks": {
            "fallback": look_json(&full_look(None, None, None)),
            "preset": look_json(&full_look(Some("rose"), Some("happy"), Some("crown")),
            ),
            "custom": color_of(Some("#AABBCC")),
            "bad": color_of(Some("nope")),
            "same": same_look(&saved.look, &full_look(Some("sky"), Some("round"), Some("none"))),
            "shuffled": look_json(&shuffled),
        },
        "fields": {
            "admin": admin.iter().map(|field| field.as_str()).collect::<Vec<_>>(),
            "owner": owner.iter().map(|field| field.as_str()).collect::<Vec<_>>(),
            "viewer": viewer.iter().map(|field| field.as_str()).collect::<Vec<_>>(),
        },
        "changes": changes.as_ref().map(|changes| json!({
            "name": changes.name,
            "handle": changes.handle,
            "role": changes.role,
            "instructions": changes.instructions,
            "look": changes.appearance.as_ref().map(look_json),
            "consultable": changes.audience.map(|audience| audience.consultable),
        })),
        "handles": {
            "ok": handle_problem("ada-l", &taken),
            "empty": handle_problem("", &taken),
            "format": handle_problem("A D", &taken),
            "taken": handle_problem("ada", &taken),
        },
        "steps": {
            "blocked": [
                step_blocked(PhoneStep::Role, &blocked),
                step_blocked(PhoneStep::Identity, &blocked),
                step_blocked(PhoneStep::Instructions, &blocked),
                step_blocked(PhoneStep::Review, &blocked),
            ],
            "first": first_blocked_step(&blocked).map(PhoneStep::as_str),
            "ready": first_blocked_step(&ready).map(PhoneStep::as_str),
            "next": next_step(PhoneStep::Identity).map(PhoneStep::as_str),
            "reviewNext": next_step(PhoneStep::Review).map(PhoneStep::as_str),
            "position": step_of(PhoneStep::Role, PhoneStep::Review).map(|(step, total)| json!({ "step": step, "total": total })),
            "backwards": step_of(PhoneStep::Identity, PhoneStep::Role).map(|(step, total)| json!({ "step": step, "total": total })),
            "href": change_href(PhoneStep::Review, true),
        },
        "depth": flow_depth(&[
            "(tabs)".to_owned(),
            "new-agent/index".to_owned(),
            "new-agent/identity".to_owned(),
        ]),
        "importMarks": IMPORT_MARKS,
        "line": format!("{} steps · {} import marks", NEW_AGENT_STEPS.len(), IMPORT_MARKS),
        "summary": [
            { "key": "colors", "value": AGENT_COLORS.len().to_string() },
            { "key": "accessories", "value": AGENT_ACCESSORIES.len().to_string() },
            { "key": "steps", "value": NEW_AGENT_STEPS.len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(name: &str, handle: &str) -> AgentDraft {
        AgentDraft {
            name: name.to_owned(),
            handle: handle.to_owned(),
            role: "Lead".to_owned(),
            instructions: "Sé breve.".to_owned(),
            look: full_look(Some("sky"), Some("round"), Some("none")),
            audience: Audience { consultable: true },
        }
    }

    #[test]
    fn the_looks() {
        assert_eq!(AGENT_COLORS.len(), 8);
        assert_eq!(AGENT_EYES.len(), 5);
        assert_eq!(AGENT_ACCESSORIES.len(), 12);
        // every part set, known values only
        assert_eq!(
            full_look(None, None, None),
            FullLook { color: "sky".to_owned(), eyes: "round".to_owned(), accessory: "none".to_owned() }
        );
        assert_eq!(full_look(Some("rose"), Some("happy"), Some("crown")).color, "rose");
        assert_eq!(full_look(Some("nope"), Some("nope"), Some("nope")).eyes, "round");
        // a custom hex color, lowercased
        assert_eq!(color_of(Some("#AABBCC")).as_deref(), Some("#aabbcc"));
        assert_eq!(color_of(Some("sky")).as_deref(), Some("sky"));
        assert_eq!(color_of(Some("nope")), None);
        assert_eq!(color_of(None), None);
        assert!(same_look(&full_look(Some("sky"), Some("round"), Some("none")), &full_look(None, None, None)));
        assert!(!same_look(&full_look(Some("rose"), None, None), &full_look(None, None, None)));
        // shuffle: the first look different from the current
        let mut sequence = [0.9, 0.1, 0.2].into_iter().cycle();
        let shuffled = shuffle_look(&full_look(None, None, None), &mut || sequence.next().unwrap_or(0.0));
        assert_eq!(shuffled.color, "graphite");
        assert_eq!(shuffled.eyes, "round");
        assert_eq!(shuffled.accessory, "cap");
        // always the same look: another color in the end, the rest kept
        let mut same = || 0.0;
        let fell_back = shuffle_look(
            &FullLook { color: "sky".to_owned(), eyes: "round".to_owned(), accessory: "none".to_owned() },
            &mut same,
        );
        assert_ne!(fell_back.color, "sky");
        assert_eq!((fell_back.eyes.as_str(), fell_back.accessory.as_str()), ("round", "none"));
    }

    #[test]
    fn who_may_change_what() {
        assert_eq!(editable_fields(true, false, false).len(), 5);
        assert_eq!(
            editable_fields(false, true, false).iter().map(|field| field.as_str()).collect::<Vec<_>>(),
            ["role", "instructions"]
        );
        assert_eq!(
            editable_fields(false, false, true).iter().map(|field| field.as_str()).collect::<Vec<_>>(),
            ["role", "instructions", "look", "consultable"]
        );
        assert!(editable_fields(false, false, false).is_empty());
    }

    #[test]
    fn what_a_save_sends() {
        let saved = draft("Ada", "ada");
        let mut next = saved.clone();
        next.name = " Ada Lovelace ".to_owned();
        next.handle = "ada-l".to_owned();
        next.role = " Líder ".to_owned();
        next.instructions = "Sé muy breve.".to_owned();
        next.look = full_look(Some("rose"), Some("happy"), Some("crown"));
        next.audience = Audience { consultable: false };
        let all = editable_fields(true, false, false);
        let changes = agent_changes(&saved, &next, &all).expect("a save");
        assert_eq!(changes.name.as_deref(), Some("Ada Lovelace"));
        assert_eq!(changes.handle.as_deref(), Some("ada-l"));
        assert_eq!(changes.role.as_deref(), Some("Líder"));
        assert_eq!(changes.instructions.as_deref(), Some("Sé muy breve."));
        assert_eq!(changes.appearance.unwrap().color, "rose");
        assert_eq!(changes.audience, Some(Audience { consultable: false }));
        // nothing changed, or nothing it may change
        assert!(agent_changes(&saved, &saved, &all).is_none());
        assert!(agent_changes(&saved, &next, &editable_fields(false, false, false)).is_none());
        // the role alone, trimmed; an empty name never goes
        let mut role = saved.clone();
        role.role = " Líder ".to_owned();
        let only = agent_changes(&saved, &role, &editable_fields(false, true, false)).expect("a role");
        assert_eq!(only.role.as_deref(), Some("Líder"));
        assert!(only.name.is_none());
        let mut blank = saved.clone();
        blank.name = "  ".to_owned();
        assert!(agent_changes(&saved, &blank, &all).is_none());
    }

    #[test]
    fn the_new_agent_steps() {
        // the @'s problems
        let taken = BTreeSet::from(["ada".to_owned()]);
        assert_eq!(handle_problem("ada-l", &taken), None);
        assert_eq!(handle_problem("", &taken), Some("empty"));
        assert_eq!(handle_problem("A D", &taken), Some("format"));
        assert_eq!(handle_problem("ada", &taken), Some("taken"));
        // what keeps each step from going on
        let empty = PhoneDraft::default();
        assert!(step_blocked(PhoneStep::Role, &empty));
        assert!(step_blocked(PhoneStep::Identity, &empty));
        assert!(!step_blocked(PhoneStep::Instructions, &empty));
        assert!(!step_blocked(PhoneStep::Review, &empty));
        let ready = PhoneDraft {
            role: Some("engineer".to_owned()),
            name: "Ada".to_owned(),
            handle: "ada".to_owned(),
            taken: BTreeSet::from(["ada".to_owned()]),
        };
        // the turn is free, but the @ is taken
        assert_eq!(first_blocked_step(&ready), Some(PhoneStep::Identity));
        let free = PhoneDraft { handle: "ada-l".to_owned(), ..ready };
        assert_eq!(first_blocked_step(&free), None);
        // the order and where each screen is
        assert_eq!(next_step(PhoneStep::Role), Some(PhoneStep::Identity));
        assert_eq!(next_step(PhoneStep::Identity), Some(PhoneStep::Instructions));
        assert_eq!(next_step(PhoneStep::Instructions), Some(PhoneStep::Review));
        assert_eq!(next_step(PhoneStep::Review), None);
        assert_eq!(change_href(PhoneStep::Review, false), "/new-agent/review?change=1");
        assert_eq!(change_href(PhoneStep::Role, true), "/new-agent/role?change=1&tried=1");
        assert_eq!(step_of(PhoneStep::Role, PhoneStep::Review), Some((4, 4)));
        assert_eq!(step_of(PhoneStep::Identity, PhoneStep::Review), Some((3, 3)));
        assert_eq!(step_of(PhoneStep::Review, PhoneStep::Review), None);
        assert_eq!(step_of(PhoneStep::Identity, PhoneStep::Role), None);
        // how many of the flow's screens are on top
        assert_eq!(
            flow_depth(&["(tabs)".to_owned(), "new-agent/index".to_owned(), "new-agent/identity".to_owned()]),
            2
        );
        assert_eq!(flow_depth(&["(tabs)".to_owned(), "new-agent/identity".to_owned()]), 1);
        assert_eq!(flow_depth(&["(tabs)".to_owned()]), 0);
        assert_eq!(flow_depth(&["a".to_owned(), "new-agent/role".to_owned(), "chat".to_owned()]), 0);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["looks"]["fallback"]["color"], "sky");
        assert_eq!(state["looks"]["preset"]["accessory"], "crown");
        assert_eq!(state["looks"]["custom"], "#aabbcc");
        assert_eq!(state["looks"]["bad"], null);
        assert_eq!(state["looks"]["same"], true);
        assert_eq!(state["looks"]["shuffled"]["color"], "graphite");
        assert_eq!(state["fields"]["admin"].as_array().unwrap().len(), 5);
        assert_eq!(state["fields"]["viewer"].as_array().unwrap().len(), 0);
        assert_eq!(state["changes"]["name"], "Ada Lovelace");
        assert_eq!(state["changes"]["role"], "Líder");
        assert_eq!(state["changes"]["look"]["color"], "rose");
        assert_eq!(state["changes"]["consultable"], false);
        assert_eq!(state["handles"]["ok"], null);
        assert_eq!(state["handles"]["taken"], "taken");
        assert_eq!(state["steps"]["first"], "role");
        assert_eq!(state["steps"]["ready"], "identity");
        assert_eq!(state["steps"]["reviewNext"], null);
        assert_eq!(state["steps"]["position"]["total"], 4);
        assert_eq!(state["steps"]["backwards"], null);
        assert_eq!(state["depth"], 2);
        assert_eq!(state["summary"][0]["key"], "colors");
    }
}
