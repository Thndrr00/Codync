#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/onboarding.ts` (Apache 2.0): a new workspace's onboarding.
//!
//! The ready-made agents a new workspace is offered, their looks and roles and the words they start with; the onboarding's
//! stored steps and the step they name; the web onboarding's steps (the work, its first agent, the plan where a server has
//! billing, the AI, the photo), the step its data reaches, and the step to show (one the person went back to while it stays
//! answered); "step N of M"; the phone's own onboarding (name, business, team, plan); what an agent does first; and where
//! the workspace opens when the onboarding ends.
//!
//! The plan a workspace waits for reuses `bdots_billing_plans`' standing and hold. Only `botInsights` uses this.

use serde_json::{Value, json};

use crate::bdots_billing_plans::{Standing, billing_hold_of};

/// The ready-made agents a new workspace is offered, in this order.
pub const PRESETS: [&str; 4] = ["theo", "ada", "lia", "atlas"];

/// The look of a preset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub color: &'static str,
    pub eyes: &'static str,
    pub accessory: &'static str,
}

/// Each preset's own look, saved on the agent it creates.
pub const PRESET_LOOK: [(&str, Look); 4] = [
    ("theo", Look { color: "indigo", eyes: "round", accessory: "cap" }),
    ("ada", Look { color: "green", eyes: "wide", accessory: "headphones" }),
    ("lia", Look { color: "rose", eyes: "dots", accessory: "flower" }),
    ("atlas", Look { color: "amber", eyes: "round", accessory: "antenna" }),
];

/// The "create agent" role whose instructions each preset starts with; Lia has her own.
const PRESET_ROLE: [(&str, Option<&str>); 4] =
    [("theo", Some("pm")), ("ada", Some("dev")), ("lia", None), ("atlas", Some("ops"))];

/// The onboarding's stored steps, in order, and whether each may be skipped.
pub const ONBOARDING_STEPS: [(&str, bool); 8] = [
    ("workspace", false),
    ("context", false),
    ("import", true),
    ("agents", false),
    ("computer", true),
    ("ai", false),
    ("team", true),
    ("done", false),
];

/// A step of the web onboarding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RailStep {
    #[default]
    Area,
    Agent,
    Plan,
    Ai,
    Celebrate,
}

impl RailStep {
    /// The word the step is drawn and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            RailStep::Area => "area",
            RailStep::Agent => "agent",
            RailStep::Plan => "plan",
            RailStep::Ai => "ai",
            RailStep::Celebrate => "celebrate",
        }
    }

    /// A step read from its word.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "area" => Some(RailStep::Area),
            "agent" => Some(RailStep::Agent),
            "plan" => Some(RailStep::Plan),
            "ai" => Some(RailStep::Ai),
            "celebrate" => Some(RailStep::Celebrate),
            _ => None,
        }
    }
}

/// What the rail reads besides the workspace's data: whether every agent thinks, and the furthest stored step.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RailFunnel {
    /// None while that isn't known, read as not yet.
    pub thinks: Option<bool>,
    pub passed: Option<String>,
}

/// What a web onboarding reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RailInput {
    pub org_id: Option<String>,
    pub standing: Option<Standing>,
    /// A billing URL: a server that will hold the workspace once it exists.
    pub billing: bool,
    /// An agent besides the right hand is there.
    pub agent: bool,
    /// Its first delivery is armed (or went): the agent step was left, whatever the stored step says.
    pub armed: bool,
    /// One the person went back to.
    pub picked: Option<RailStep>,
    pub funnel: RailFunnel,
    /// "Not now" on the plan step, in this visit.
    pub plan_later: bool,
}

/// Where a web onboarding stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RailState {
    pub steps: Vec<RailStep>,
    pub at: RailStep,
    pub reached: i64,
    pub step: RailStep,
    pub waits_for_plan: bool,
    pub has_plan_step: bool,
    /// The plan left for later: the photo with it still to do.
    pub plan_later: bool,
    /// Every agent thinks (the AI step answered by its data, not left for later).
    pub thinks: bool,
    /// The AI step was left for later.
    pub ai_later: bool,
}

/// A step of the phone's onboarding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PhoneStep {
    #[default]
    Name,
    Business,
    Team,
    Plan,
}

impl PhoneStep {
    /// The word the step is drawn and read by.
    pub fn as_str(self) -> &'static str {
        match self {
            PhoneStep::Name => "name",
            PhoneStep::Business => "business",
            PhoneStep::Team => "team",
            PhoneStep::Plan => "plan",
        }
    }
}

/// Where a phone onboarding stands: its steps and the one its data reaches ("open" once it is ready).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhoneRail {
    pub steps: Vec<PhoneStep>,
    pub at: String,
}

/// A preset's look.
pub fn preset_look(preset: &str) -> Option<Look> {
    PRESET_LOOK.iter().find(|(id, _)| *id == preset).map(|(_, look)| *look)
}

/// A preset's role: none for Lia, whose instructions are her own.
pub fn preset_role(preset: &str) -> Option<&'static str> {
    PRESET_ROLE.iter().find(|(id, _)| *id == preset).and_then(|(_, role)| *role)
}

/// The keys a preset starts with: its name and role, and the instructions of its role (Lia's own).
pub fn preset_words(preset: &str) -> Option<(String, String, String)> {
    if !PRESETS.contains(&preset) {
        return None;
    }
    let instructions = match preset_role(preset) {
        Some(role) => format!("newAgent.roles.{role}.instructions"),
        None => "onboarding.presets.lia.instructions".to_owned(),
    };
    Some((format!("onboarding.presets.{preset}.name"), format!("onboarding.presets.{preset}.role"), instructions))
}

/// The onboarding's stored step named `id`, and whether it may be skipped.
pub fn onboarding_step(id: &str) -> Option<bool> {
    ONBOARDING_STEPS.iter().find(|(step, _)| *step == id).map(|(_, optional)| *optional)
}

/// Where a stored step sits in the onboarding, from zero.
pub fn step_index(id: &str) -> Option<i64> {
    ONBOARDING_STEPS.iter().position(|(step, _)| *step == id).map(|index| index as i64)
}

fn index_of(id: &str) -> i64 {
    step_index(id).unwrap_or(0)
}

/// The web onboarding's steps, after what the workspace is for: the work, the agent, the plan where it has one, the AI
/// and the photo.
pub fn rail_steps(plan: bool) -> Vec<RailStep> {
    let mut steps = vec![RailStep::Area, RailStep::Agent];
    if plan {
        steps.push(RailStep::Plan);
    }
    steps.push(RailStep::Ai);
    steps.push(RailStep::Celebrate);
    steps
}

/// The step to show, read from the workspace's data, so a workspace left at any step resumes there.
pub fn rail_step_at(agent: bool, agent_seen: bool, waits_for_plan: bool, plan_later: bool, ai_seen: bool) -> RailStep {
    if !agent {
        return RailStep::Area;
    }
    if !agent_seen {
        return RailStep::Agent;
    }
    if waits_for_plan {
        return if plan_later { RailStep::Celebrate } else { RailStep::Plan };
    }
    if !ai_seen {
        return RailStep::Ai;
    }
    RailStep::Celebrate
}

fn the_plan_waits(org_id: Option<&str>, standing: Option<&Standing>, billing: bool) -> bool {
    if org_id.is_some() { billing_hold_of(standing) == Some("payment") } else { billing }
}

/// Where a web onboarding stands: its steps, the one its data reaches, and the step to show.
pub fn rail_state(input: &RailInput) -> RailState {
    let waits_for_plan = the_plan_waits(input.org_id.as_deref(), input.standing.as_ref(), input.billing);
    let passed = index_of(input.funnel.passed.as_deref().unwrap_or("workspace"));
    let computer = index_of("computer");
    // "Not now", confirmed and saved: past the plan and the AI steps while the plan waits.
    let plan_later = input.plan_later || (waits_for_plan && passed >= index_of("ai"));
    // A plan step shown once stays on the rail, answered, after paying.
    let has_plan_step = waits_for_plan || passed == computer || (passed > computer && input.billing);
    let steps = rail_steps(has_plan_step);
    let at = rail_step_at(
        input.agent,
        passed >= index_of("agents") || input.armed,
        waits_for_plan,
        plan_later,
        passed >= index_of("ai"),
    );
    let reached = steps.iter().position(|step| *step == at).unwrap_or(0) as i64;
    let back = input.picked.and_then(|picked| steps.iter().position(|step| *step == picked)).map(|index| index as i64);
    // Once armed, the work and the agent's steps are never gone back to.
    let gone = input.armed && matches!(input.picked, Some(RailStep::Area | RailStep::Agent));
    let step = match back {
        Some(back) if back >= 0 && back < reached && !gone => steps[back as usize],
        _ => at,
    };
    RailState {
        steps,
        at,
        reached,
        step,
        waits_for_plan,
        has_plan_step,
        plan_later,
        thinks: input.funnel.thinks == Some(true),
        ai_later: input.funnel.thinks != Some(true) && passed >= index_of("ai"),
    }
}

/// "Step N of M": what the workspace is for (`who`), a team's name, the work, its agent and the plan count.
pub fn step_count(steps: &[RailStep], step: &str, named: bool) -> Option<(i64, i64)> {
    let mut counted: Vec<String> = vec!["who".to_owned()];
    if named {
        counted.push("name".to_owned());
    }
    counted.extend(
        steps
            .iter()
            .filter(|step| !matches!(step, RailStep::Ai | RailStep::Celebrate))
            .map(|step| step.as_str().to_owned()),
    );
    let index = counted.iter().position(|known| known == step)?;
    Some((index as i64 + 1, counted.len() as i64))
}

/// Where a phone onboarding stands: its steps and the one its data reaches.
pub fn phone_rail(
    org_id: Option<&str>,
    standing: Option<&Standing>,
    billing: bool,
    context: &str,
    team: i64,
    personal: bool,
) -> PhoneRail {
    let waits_for_plan = the_plan_waits(org_id, standing, billing);
    let mut steps = vec![PhoneStep::Name, PhoneStep::Business, PhoneStep::Team];
    if waits_for_plan {
        steps.push(PhoneStep::Plan);
    }
    let at = if org_id.is_none() {
        PhoneStep::Name.as_str().to_owned()
    } else if personal {
        "open".to_owned()
    } else if context.trim().is_empty() {
        PhoneStep::Business.as_str().to_owned()
    } else if team == 0 {
        PhoneStep::Team.as_str().to_owned()
    } else if waits_for_plan {
        PhoneStep::Plan.as_str().to_owned()
    } else {
        "open".to_owned()
    };
    PhoneRail { steps, at }
}

/// What an agent does first, as the plan step lists it: its first routine, else its role.
pub fn first_job(agent_id: &str, role: Option<&str>, routines: &[(String, String)]) -> Option<String> {
    routines
        .iter()
        .find(|(routine_agent, _)| routine_agent == agent_id)
        .map(|(_, name)| name.clone())
        .or_else(|| role.map(str::to_owned))
}

/// Where the workspace opens when the onboarding ends: #general, or its right hand's DM when the plan was left.
pub fn landing_of(how: &str, personal: bool) -> &'static str {
    if personal || how == "skipped" { "rightHand" } else { "general" }
}

fn rail_json(state: &RailState) -> Value {
    json!({
        "steps": state.steps.iter().map(|step| step.as_str()).collect::<Vec<_>>(),
        "at": state.at.as_str(),
        "reached": state.reached,
        "step": state.step.as_str(),
        "waitsForPlan": state.waits_for_plan,
        "hasPlanStep": state.has_plan_step,
        "planLater": state.plan_later,
        "thinks": state.thinks,
        "aiLater": state.ai_later,
    })
}

fn phone_json(rail: &PhoneRail) -> Value {
    json!({
        "steps": rail.steps.iter().map(|step| step.as_str()).collect::<Vec<_>>(),
        "at": rail.at,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let payment = Standing { state: "hold".to_owned(), reason: Some("payment".to_owned()) };
    let paid = Standing { state: "active".to_owned(), ..Standing::default() };
    let area =
        RailInput { funnel: RailFunnel { thinks: None, passed: Some("workspace".to_owned()) }, ..RailInput::default() };
    let agent = RailInput { agent: true, ..area.clone() };
    let plan = RailInput {
        org_id: Some("w1".to_owned()),
        standing: Some(payment.clone()),
        agent: true,
        funnel: RailFunnel { thinks: None, passed: Some("agents".to_owned()) },
        ..RailInput::default()
    };
    let ai = RailInput {
        standing: Some(paid.clone()),
        funnel: RailFunnel { thinks: None, passed: Some("computer".to_owned()) },
        ..plan.clone()
    };
    let celebrate =
        RailInput { funnel: RailFunnel { thinks: Some(true), passed: Some("ai".to_owned()) }, ..ai.clone() };
    let picked = RailInput { picked: Some(RailStep::Area), ..celebrate.clone() };
    let armed = RailInput { armed: true, picked: Some(RailStep::Agent), ..celebrate.clone() };
    let plan_later = RailInput { plan_later: true, ..plan.clone() };
    let custom = RailInput {
        agent: true,
        billing: true,
        funnel: RailFunnel { thinks: Some(false), passed: Some("ai".to_owned()) },
        ..RailInput::default()
    };
    let plan_steps = rail_steps(true);
    let steps = vec![
        ("presets", PRESETS.len()),
        ("stored", ONBOARDING_STEPS.len()),
        ("railPlan", plan_steps.len()),
        ("railNoPlan", rail_steps(false).len()),
    ];
    json!({
        "headline": format!("{} presets · {} steps", PRESETS.len(), ONBOARDING_STEPS.len()),
        "tone": "accent",
        "icon": "sparkles",
        "presets": PRESETS.iter().map(|preset| {
            let look = preset_look(preset).unwrap_or(Look { color: "", eyes: "", accessory: "" });
            let (name, role, instructions) = preset_words(preset).unwrap_or_default();
            json!({
                "id": preset,
                "color": look.color,
                "eyes": look.eyes,
                "accessory": look.accessory,
                "role": preset_role(preset),
                "nameKey": name,
                "roleKey": role,
                "instructionsKey": instructions,
            })
        }).collect::<Vec<_>>(),
        "steps": ONBOARDING_STEPS.iter().map(|(id, optional)| json!({ "id": id, "optional": optional })).collect::<Vec<_>>(),
        "index": {
            "workspace": step_index("workspace"),
            "agents": step_index("agents"),
            "ai": step_index("ai"),
            "unknown": step_index("nope"),
            "optional": onboarding_step("import"),
        },
        "count": {
            "who": step_count(&plan_steps, "who", false),
            "name": step_count(&plan_steps, "name", true),
            "agent": step_count(&plan_steps, "agent", false),
            "plan": step_count(&plan_steps, "plan", false),
            "ai": step_count(&plan_steps, "ai", false),
        },
        "rail": {
            "area": rail_json(&rail_state(&area)),
            "agent": rail_json(&rail_state(&agent)),
            "plan": rail_json(&rail_state(&plan)),
            "ai": rail_json(&rail_state(&ai)),
            "celebrate": rail_json(&rail_state(&celebrate)),
            "picked": rail_json(&rail_state(&picked)),
            "armed": rail_json(&rail_state(&armed)),
            "planLater": rail_json(&rail_state(&plan_later)),
            "custom": rail_json(&rail_state(&custom)),
        },
        "phone": {
            "name": phone_json(&phone_rail(None, None, false, "", 0, false)),
            "business": phone_json(&phone_rail(Some("w1"), Some(&paid), false, "", 0, false)),
            "team": phone_json(&phone_rail(Some("w1"), Some(&paid), false, "Acme", 0, false)),
            "plan": phone_json(&phone_rail(Some("w1"), Some(&payment), false, "Acme", 2, false)),
            "open": phone_json(&phone_rail(Some("w1"), Some(&paid), false, "Acme", 2, false)),
            "personal": phone_json(&phone_rail(Some("w1"), Some(&paid), false, "", 0, true)),
        },
        "first": {
            "routine": first_job("a1", Some("pm"), &[("a1".to_owned(), "Resumo".to_owned())]),
            "role": first_job("a2", Some("dev"), &[]),
            "none": first_job("a3", None, &[]),
        },
        "landing": {
            "paid": landing_of("paid", false),
            "done": landing_of("done", false),
            "skipped": landing_of("skipped", false),
            "personal": landing_of("done", true),
        },
        "line": format!("{} · {}", PRESETS.len(), plan_steps.len()),
        "summary": steps.iter().map(|(key, value)| json!({ "key": key, "value": value.to_string() })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payment() -> Standing {
        Standing { state: "hold".to_owned(), reason: Some("payment".to_owned()) }
    }

    #[test]
    fn the_presets_and_the_steps() {
        assert_eq!(PRESETS.len(), 4);
        assert_eq!(preset_look("theo").map(|look| look.color), Some("indigo"));
        assert_eq!(preset_look("nope"), None);
        assert_eq!(preset_role("ada"), Some("dev"));
        assert_eq!(preset_role("lia"), None);
        assert_eq!(preset_role("nope"), None);
        let (name, role, instructions) = preset_words("theo").unwrap_or_default();
        assert_eq!((name.as_str(), role.as_str()), ("onboarding.presets.theo.name", "onboarding.presets.theo.role"));
        assert_eq!(instructions, "newAgent.roles.pm.instructions");
        assert_eq!(
            preset_words("lia").map(|(_, _, instructions)| instructions),
            Some("onboarding.presets.lia.instructions".to_owned())
        );
        assert_eq!(preset_words("nope"), None);
        // the stored steps and their order
        assert_eq!(ONBOARDING_STEPS.len(), 8);
        assert_eq!(step_index("workspace"), Some(0));
        assert_eq!(step_index("agents"), Some(3));
        assert_eq!(step_index("ai"), Some(5));
        assert_eq!(step_index("nope"), None);
        assert_eq!(onboarding_step("import"), Some(true));
        assert_eq!(onboarding_step("agents"), Some(false));
        assert_eq!(onboarding_step("nope"), None);
        // the web onboarding's steps
        assert_eq!(
            rail_steps(true),
            [RailStep::Area, RailStep::Agent, RailStep::Plan, RailStep::Ai, RailStep::Celebrate]
        );
        assert_eq!(rail_steps(false), [RailStep::Area, RailStep::Agent, RailStep::Ai, RailStep::Celebrate]);
        assert_eq!(RailStep::parse("plan"), Some(RailStep::Plan));
        assert_eq!(RailStep::parse("nope"), None);
        // the step to show
        assert_eq!(rail_step_at(false, false, false, false, false), RailStep::Area);
        assert_eq!(rail_step_at(true, false, false, false, false), RailStep::Agent);
        assert_eq!(rail_step_at(true, true, true, false, false), RailStep::Plan);
        assert_eq!(rail_step_at(true, true, true, true, false), RailStep::Celebrate);
        assert_eq!(rail_step_at(true, true, false, false, false), RailStep::Ai);
        assert_eq!(rail_step_at(true, true, false, false, true), RailStep::Celebrate);
        // step N of M
        let steps = rail_steps(true);
        assert_eq!(step_count(&steps, "who", false), Some((1, 4)));
        assert_eq!(step_count(&steps, "name", true), Some((2, 5)));
        assert_eq!(step_count(&steps, "agent", false), Some((3, 4)));
        assert_eq!(step_count(&steps, "plan", false), Some((4, 4)));
        assert_eq!(step_count(&steps, "ai", false), None);
        assert_eq!(step_count(&steps, "celebrate", false), None);
    }

    #[test]
    fn the_rail_and_the_phone() {
        let payment = payment();
        let paid = Standing::default();
        // before the workspace exists: only the billing URL says a plan step will come
        let before = RailInput { billing: true, ..RailInput::default() };
        let state = rail_state(&before);
        assert_eq!(state.steps, [RailStep::Area, RailStep::Agent, RailStep::Plan, RailStep::Ai, RailStep::Celebrate]);
        assert!(state.waits_for_plan);
        assert_eq!(state.at, RailStep::Area);
        // an agent made; the plan waits
        let plan = RailInput {
            org_id: Some("w1".to_owned()),
            standing: Some(payment.clone()),
            agent: true,
            funnel: RailFunnel { passed: Some("agents".to_owned()), ..RailFunnel::default() },
            ..RailInput::default()
        };
        let state = rail_state(&plan);
        assert_eq!((state.at, state.step), (RailStep::Plan, RailStep::Plan));
        assert!(state.has_plan_step);
        assert_eq!(state.reached, 2);
        // "not now" goes to the photo
        let later = rail_state(&RailInput { plan_later: true, ..plan.clone() });
        assert_eq!(later.at, RailStep::Celebrate);
        assert!(later.plan_later);
        // paying keeps the plan step on the rail; the AI comes next
        let ai = rail_state(&RailInput {
            standing: Some(paid.clone()),
            funnel: RailFunnel { passed: Some("computer".to_owned()), ..RailFunnel::default() },
            ..plan.clone()
        });
        assert!(ai.has_plan_step);
        assert_eq!(ai.at, RailStep::Ai);
        // the AI step left with Continue: the photo, and the AI was left for later
        let celebrate = rail_state(&RailInput {
            standing: Some(paid.clone()),
            funnel: RailFunnel { thinks: Some(false), passed: Some("ai".to_owned()) },
            ..plan.clone()
        });
        assert_eq!(celebrate.at, RailStep::Celebrate);
        assert!(celebrate.ai_later);
        let thinks = rail_state(&RailInput {
            funnel: RailFunnel { thinks: Some(true), ..celebrate.funnel.clone() },
            ..plan.clone()
        });
        assert!(thinks.thinks);
        assert!(!thinks.ai_later);
        // a self-hosted server keeps no plan step
        let self_hosted = rail_state(&RailInput {
            org_id: Some("w1".to_owned()),
            standing: Some(paid.clone()),
            funnel: RailFunnel { passed: Some("ai".to_owned()), ..RailFunnel::default() },
            ..plan.clone()
        });
        assert!(!self_hosted.has_plan_step);
        assert_eq!(self_hosted.at, RailStep::Celebrate);
        // going back to an answered step, unless the first delivery is armed
        let back = rail_state(&RailInput {
            standing: Some(paid.clone()),
            picked: Some(RailStep::Area),
            funnel: RailFunnel { thinks: Some(true), passed: Some("ai".to_owned()) },
            ..plan.clone()
        });
        assert_eq!(back.step, RailStep::Area);
        let armed = rail_state(&RailInput {
            armed: true,
            picked: Some(RailStep::Agent),
            standing: Some(paid.clone()),
            funnel: RailFunnel { thinks: Some(true), passed: Some("ai".to_owned()) },
            ..plan.clone()
        });
        assert_eq!(armed.at, RailStep::Celebrate);
        assert_eq!(armed.step, RailStep::Celebrate);
        // the phone's own onboarding
        let phone = phone_rail(None, None, false, "", 0, false);
        assert_eq!(phone.steps, [PhoneStep::Name, PhoneStep::Business, PhoneStep::Team]);
        assert_eq!(phone.at, "name");
        assert_eq!(phone_rail(Some("w1"), Some(&paid), false, "", 0, false).at, "business");
        assert_eq!(phone_rail(Some("w1"), Some(&paid), false, "Acme", 0, false).at, "team");
        let plan_rail = phone_rail(Some("w1"), Some(&payment), false, "Acme", 2, false);
        assert_eq!(plan_rail.at, "plan");
        assert_eq!(plan_rail.steps, [PhoneStep::Name, PhoneStep::Business, PhoneStep::Team, PhoneStep::Plan]);
        assert_eq!(phone_rail(Some("w1"), Some(&paid), false, "Acme", 2, false).at, "open");
        assert_eq!(phone_rail(Some("w1"), Some(&paid), false, "", 0, true).at, "open");
        assert_eq!(PhoneStep::Plan.as_str(), "plan");
    }

    #[test]
    fn the_first_job_and_the_landing() {
        let routines = [("a1".to_owned(), "Resumo".to_owned())];
        assert_eq!(first_job("a1", Some("pm"), &routines).as_deref(), Some("Resumo"));
        assert_eq!(first_job("a2", Some("dev"), &routines).as_deref(), Some("dev"));
        assert_eq!(first_job("a3", None, &routines), None);
        assert_eq!(landing_of("paid", false), "general");
        assert_eq!(landing_of("done", false), "general");
        assert_eq!(landing_of("skipped", false), "rightHand");
        assert_eq!(landing_of("done", true), "rightHand");
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["presets"].as_array().unwrap().len(), 4);
        assert_eq!(state["presets"][0]["id"], "theo");
        assert_eq!(state["presets"][0]["color"], "indigo");
        assert_eq!(state["presets"][0]["role"], "pm");
        assert_eq!(state["presets"][2]["role"], null);
        assert_eq!(state["presets"][2]["instructionsKey"], "onboarding.presets.lia.instructions");
        assert_eq!(state["steps"].as_array().unwrap().len(), 8);
        assert_eq!(state["steps"][2]["optional"], true);
        assert_eq!(state["index"]["agents"], 3);
        assert_eq!(state["index"]["unknown"], null);
        assert_eq!(state["index"]["optional"], true);
        assert_eq!(state["count"]["who"], json!([1, 4]));
        assert_eq!(state["count"]["name"], json!([2, 5]));
        assert_eq!(state["count"]["ai"], null);
        assert_eq!(state["rail"]["area"]["at"], "area");
        assert_eq!(state["rail"]["agent"]["at"], "agent");
        assert_eq!(state["rail"]["plan"]["at"], "plan");
        assert_eq!(state["rail"]["plan"]["steps"], json!(["area", "agent", "plan", "ai", "celebrate"]));
        assert_eq!(state["rail"]["ai"]["at"], "ai");
        assert_eq!(state["rail"]["celebrate"]["at"], "celebrate");
        assert_eq!(state["rail"]["picked"]["step"], "area");
        assert_eq!(state["rail"]["armed"]["step"], "celebrate");
        assert_eq!(state["rail"]["planLater"]["at"], "celebrate");
        assert_eq!(state["rail"]["custom"]["aiLater"], true);
        assert_eq!(state["rail"]["custom"]["steps"], json!(["area", "agent", "plan", "ai", "celebrate"]));
        assert_eq!(state["phone"]["name"]["at"], "name");
        assert_eq!(state["phone"]["plan"]["at"], "plan");
        assert_eq!(state["phone"]["open"]["at"], "open");
        assert_eq!(state["phone"]["personal"]["at"], "open");
        assert_eq!(state["first"]["routine"], "Resumo");
        assert_eq!(state["first"]["none"], null);
        assert_eq!(state["landing"]["skipped"], "rightHand");
        assert_eq!(state["landing"]["paid"], "general");
        assert_eq!(state["line"], "4 · 5");
        assert_eq!(state["summary"][0]["key"], "presets");
    }
}
