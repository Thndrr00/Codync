#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `packages/client/src/realtime/receipts.ts` (Apache 2.0): the agents'
//! receipt of a person's message — who saw it, who is answering, who passed and why — and the mark it shows.
//!
//! A phase only ever moves forward: a late "seen" does not undo "answered", unless a new run starts again. A
//! message routed to nobody is final; one that only mentioned an agent waits for that mention, and an agent's
//! own message waits for nobody. The clock shows while nobody picked it up, one tick once an agent is on it,
//! two once everyone it was for acted. Only `botInsights` uses this.
//!
//! `bdots_routing` decides who answers; this is what the message shows afterwards.

use serde_json::{Value, json};

/// The phases, in the order a receipt may reach them.
pub const PHASES: [&str; 16] = [
    "seen", "picked", "claimed", "waiting", "asking", "outage", "queued", "away", "plan", "budget", "line", "handled",
    "passed", "canceled", "failed", "no_ai",
];

/// How far each phase is: a phase never moves back to a lower rank.
pub const RANK: [(&str, i32); 16] = [
    ("seen", 0),
    ("picked", 1),
    ("claimed", 2),
    ("waiting", 2),
    ("asking", 2),
    ("outage", 2),
    ("queued", 2),
    ("away", 2),
    ("plan", 2),
    ("budget", 2),
    ("line", 2),
    ("handled", 3),
    ("passed", 3),
    ("canceled", 3),
    ("failed", 3),
    ("no_ai", 3),
];

/// The phases that mean the agent acted (answered, passed, was stopped, failed, or could not think).
pub const ACTED: [&str; 5] = ["handled", "passed", "canceled", "failed", "no_ai"];

/// The mark a receipt shows.
pub const TICKS: [&str; 3] = ["clock", "check", "checks"];

/// Why a step could not read the message.
pub const MENTION_NEEDED: &str = "mention_needed";

/// One agent and where its receipt is.
#[derive(Clone, Debug, PartialEq)]
pub struct AgentPhase {
    pub agent: String,
    pub phase: String,
}

/// A message's receipt.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Receipt {
    /// The router decided, so "nobody picked it" is final.
    pub routed: bool,
    pub agents: Vec<AgentPhase>,
    /// Routed to nobody: the workspace has no AI connected.
    pub no_ai: bool,
    /// Routed to nobody: the workspace used up its platform AI for the month.
    pub platform_cap: bool,
    /// No step could read it: only a mention reaches an agent.
    pub mention_needed: bool,
    /// An agent's own message: nobody answering it is no news.
    pub by_agent: bool,
    pub mentioned: Vec<String>,
    pub blocked: Vec<String>,
    /// Agents the message only references: no answer expected from them.
    pub referenced: Vec<String>,
    /// The author's own plan is picking who answers.
    pub picking: bool,
}

/// What the receipt shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    /// The agents the message was for.
    pub seen: Vec<String>,
    /// The main status, when there is one to say.
    pub status: Option<String>,
    /// The agents the status is about.
    pub agents: Vec<String>,
    /// Everyone answered: the row can shrink to faces.
    pub done: bool,
    pub referenced: Vec<String>,
    pub mention_needed: bool,
    pub picking: bool,
}

/// Whether a name is one of the phases.
pub fn is_phase(phase: &str) -> bool {
    PHASES.contains(&phase)
}

/// Whether a phase means the agent acted.
pub fn is_acted(phase: &str) -> bool {
    ACTED.contains(&phase)
}

/// How far a phase is.
pub fn rank(phase: &str) -> i32 {
    RANK.iter().find(|(known, _)| *known == phase).map_or(0, |(_, rank)| *rank)
}

/// The phase a run's status reads as.
pub fn phase_of(status: &str, outage: bool, computer: Option<&str>, passed: bool, usage: Option<&str>) -> &'static str {
    if passed {
        return "passed";
    }
    if status == "waiting_input" {
        if outage {
            return "outage";
        }
        if let Some(computer) = computer {
            return match computer {
                "queued" => "queued",
                "away" => "away",
                "line" => "line",
                _ => "asking",
            };
        }
        if let Some(usage) = usage {
            return match usage {
                "plan" => "plan",
                "budget" => "budget",
                _ => "asking",
            };
        }
    }
    match status {
        "canceled" => "canceled",
        "queued" => "picked",
        "running" => "claimed",
        "waiting_approval" => "waiting",
        "waiting_input" => "asking",
        "failed" => "failed",
        _ => "handled",
    }
}

/// The agents at a phase.
pub fn agents_of(receipt: &Receipt, phase: &str) -> Vec<String> {
    receipt.agents.iter().filter(|entry| entry.phase == phase).map(|entry| entry.agent.clone()).collect()
}

/// How a phase reads on a card.
pub fn phase_label(phase: &str) -> &'static str {
    match phase {
        "seen" => "Seen",
        "picked" => "In line",
        "claimed" => "Working",
        "waiting" => "Waiting",
        "asking" => "Asked you",
        "outage" => "AI down",
        "queued" => "Queued",
        "away" => "Computer away",
        "plan" => "Plan limit",
        "budget" => "Budget",
        "line" => "In line of work",
        "handled" => "Answered",
        "passed" => "Passed",
        "canceled" => "Stopped",
        "failed" => "Failed",
        "no_ai" => "No AI",
        _ => "",
    }
}

/// The receipt with an agent moved to a phase, or nothing changed when it would move back.
pub fn advance(receipt: &Receipt, agent: &str, phase: &str, force: bool) -> Receipt {
    let mut out = receipt.clone();
    if !is_phase(phase) {
        return out;
    }
    match out.agents.iter_mut().find(|entry| entry.agent == agent) {
        Some(existing) => {
            if !force && rank(phase) < rank(&existing.phase) {
                return out;
            }
            existing.phase = phase.to_owned();
        }
        None => out.agents.push(AgentPhase { agent: agent.to_owned(), phase: phase.to_owned() }),
    }
    out
}

/// The agents a receipt expects an answer from: not merely seen, and not only referenced.
pub fn expected_agents(receipt: &Receipt) -> Vec<String> {
    receipt
        .agents
        .iter()
        .filter(|entry| entry.phase != "seen" && !receipt.referenced.contains(&entry.agent))
        .map(|entry| entry.agent.clone())
        .collect()
}

/// What the receipt shows.
pub fn receipt_view(receipt: Option<&Receipt>) -> View {
    let Some(receipt) = receipt else {
        return View::default();
    };
    if receipt.picking && !receipt.routed {
        return View { picking: true, ..View::default() };
    }
    if receipt.agents.is_empty() && !receipt.no_ai && !receipt.platform_cap {
        return View::default();
    }
    let seen: Vec<String> = receipt.agents.iter().map(|entry| entry.agent.clone()).collect();
    let referenced: Vec<String> = receipt.referenced.iter().filter(|id| seen.contains(id)).cloned().collect();
    let no_ai = agents_of(receipt, "no_ai");
    if (!no_ai.is_empty() || receipt.no_ai)
        && receipt.agents.iter().all(|entry| entry.phase == "seen" || entry.phase == "no_ai")
    {
        return View {
            seen,
            status: Some("no_ai".to_owned()),
            agents: no_ai,
            done: false,
            referenced,
            ..View::default()
        };
    }
    for kind in
        ["failed", "outage", "away", "queued", "plan", "budget", "line", "asking", "waiting", "claimed", "picked"]
    {
        let agents = agents_of(receipt, kind);
        if !agents.is_empty() {
            return View { seen, status: Some(kind.to_owned()), agents, done: false, referenced, ..View::default() };
        }
    }
    // One answer is an answer, whoever else passed.
    for kind in ["handled", "canceled", "passed"] {
        let agents = agents_of(receipt, kind);
        if !agents.is_empty() {
            return View { seen, status: Some(kind.to_owned()), agents, done: true, referenced, ..View::default() };
        }
    }
    if receipt.platform_cap {
        return View {
            seen,
            status: Some("platform_cap".to_owned()),
            agents: Vec::new(),
            done: false,
            referenced,
            ..View::default()
        };
    }
    let unanswered =
        receipt.mentioned.iter().any(|id| !receipt.blocked.contains(id) && !receipt.referenced.contains(id));
    let nobody = receipt.routed && !unanswered && !receipt.by_agent;
    View {
        seen,
        status: if nobody { Some("nobody".to_owned()) } else { None },
        agents: Vec::new(),
        done: false,
        referenced,
        mention_needed: receipt.mention_needed,
        picking: false,
    }
}

/// The mark the receipt shows: the clock, one tick or two.
pub fn receipt_ticks(receipt: Option<&Receipt>) -> &'static str {
    let Some(receipt) = receipt else {
        return "clock";
    };
    if receipt.picking && !receipt.routed {
        return "clock";
    }
    let expected = expected_agents(receipt);
    if expected.is_empty() {
        return if receipt.routed { "checks" } else { "clock" };
    }
    let phases: Vec<&str> = receipt
        .agents
        .iter()
        .filter(|entry| expected.contains(&entry.agent))
        .map(|entry| entry.phase.as_str())
        .collect();
    if phases.iter().all(|phase| is_acted(phase)) {
        return "checks";
    }
    if phases.iter().any(|phase| *phase != "picked") { "check" } else { "clock" }
}

/// The phase a steer reads in: an agent waiting for its computer has no next pause.
pub fn steer_words<'a>(state: &'a str, receipt: Option<&Receipt>, agent: &str) -> &'a str {
    let waiting_for_computer = receipt.is_some_and(|receipt| {
        receipt.agents.iter().any(|entry| entry.agent == agent && (entry.phase == "queued" || entry.phase == "away"))
    });
    if state == "waiting" && waiting_for_computer { "computer" } else { state }
}

/// How a status reads.
pub fn status_line(view: &View) -> String {
    if view.picking {
        return "Picking who answers".to_owned();
    }
    let Some(status) = &view.status else {
        return String::new();
    };
    match status.as_str() {
        "nobody" => {
            if view.mention_needed {
                "Nobody: mention an agent".to_owned()
            } else {
                "Nobody will answer".to_owned()
            }
        }
        "no_ai" => "No AI connected".to_owned(),
        "platform_cap" => "Platform AI used up".to_owned(),
        "passed" => "No one replied".to_owned(),
        other => {
            if view.agents.is_empty() {
                other.to_owned()
            } else {
                format!("{other} · {}", view.agents.join(", "))
            }
        }
    }
}

/// Summary rows for the card.
pub fn summary(view: &View, ticks: &str) -> Vec<(&'static str, String)> {
    vec![
        ("seen", view.seen.len().to_string()),
        ("status", view.status.clone().unwrap_or_default()),
        ("done", view.done.to_string()),
        ("ticks", ticks.to_owned()),
    ]
}

/// The state the card reads.
pub fn view(receipt: Option<&Receipt>) -> Value {
    let view = receipt_view(receipt);
    let ticks = receipt_ticks(receipt);
    json!({
        "seen": view.seen,
        "status": view.status,
        "agents": view.agents,
        "done": view.done,
        "referenced": view.referenced,
        "mentionNeeded": view.mention_needed,
        "picking": view.picking,
        "ticks": ticks,
        "line": status_line(&view),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agent(agent: &str, phase: &str) -> AgentPhase {
        AgentPhase { agent: agent.to_owned(), phase: phase.to_owned() }
    }

    fn receipt(agents: Vec<AgentPhase>) -> Receipt {
        Receipt { routed: true, agents, ..Receipt::default() }
    }

    #[test]
    fn constants() {
        assert_eq!(PHASES.len(), 16);
        assert_eq!(RANK.len(), 16);
        assert_eq!(ACTED.len(), 5);
        assert_eq!(TICKS, ["clock", "check", "checks"]);
        assert_eq!(MENTION_NEEDED, "mention_needed");
        assert!(is_phase("no_ai"));
        assert!(!is_phase("unknown"));
        assert!(is_acted("handled"));
        assert!(!is_acted("claimed"));
        assert_eq!(rank("seen"), 0);
        assert_eq!(rank("picked"), 1);
        assert_eq!(rank("line"), 2);
        assert_eq!(rank("failed"), 3);
        assert_eq!(rank("unknown"), 0);
        assert_eq!(phase_label("handled"), "Answered");
        assert_eq!(phase_label("queued"), "Queued");
        assert_eq!(phase_label("unknown"), "");
    }

    #[test]
    fn the_phase_of_a_run() {
        assert_eq!(phase_of("done", false, None, false, None), "handled");
        assert_eq!(phase_of("running", false, None, false, None), "claimed");
        assert_eq!(phase_of("queued", false, None, false, None), "picked");
        assert_eq!(phase_of("waiting_approval", false, None, false, None), "waiting");
        assert_eq!(phase_of("waiting_input", false, None, false, None), "asking");
        assert_eq!(phase_of("failed", false, None, false, None), "failed");
        assert_eq!(phase_of("canceled", false, None, false, None), "canceled");
        // a wait with a reason reads as that reason
        assert_eq!(phase_of("waiting_input", true, None, false, None), "outage");
        assert_eq!(phase_of("waiting_input", false, Some("queued"), false, None), "queued");
        assert_eq!(phase_of("waiting_input", false, Some("away"), false, None), "away");
        assert_eq!(phase_of("waiting_input", false, None, false, Some("plan")), "plan");
        assert_eq!(phase_of("waiting_input", false, None, false, Some("budget")), "budget");
        // a pass wins over everything, and an unknown wait is asking
        assert_eq!(phase_of("running", true, None, true, None), "passed");
        assert_eq!(phase_of("waiting_input", false, Some("other"), false, None), "asking");
    }

    #[test]
    fn a_phase_never_moves_back() {
        let start = receipt(vec![agent("a", "claimed")]);
        // a late "seen" is ignored
        let late = advance(&start, "a", "seen", false);
        assert_eq!(late.agents[0].phase, "claimed");
        // forward it goes
        let handled = advance(&start, "a", "handled", false);
        assert_eq!(handled.agents[0].phase, "handled");
        // a new run may force it back
        let forced = advance(&handled, "a", "picked", true);
        assert_eq!(forced.agents[0].phase, "picked");
        // a new agent is appended
        let two = advance(&start, "b", "seen", false);
        assert_eq!(two.agents.len(), 2);
        // a phase we do not know changes nothing
        let same = advance(&start, "a", "dancing", false);
        assert_eq!(same, start);
    }

    #[test]
    fn the_view_of_a_waiting_message() {
        let view = receipt_view(Some(&receipt(vec![agent("a", "seen"), agent("b", "claimed")])));
        assert_eq!(view.seen, ["a", "b"]);
        assert_eq!(view.status.as_deref(), Some("claimed"));
        assert_eq!(view.agents, ["b"]);
        assert!(!view.done);
    }

    #[test]
    fn one_answer_is_an_answer() {
        let view = receipt_view(Some(&receipt(vec![agent("a", "passed"), agent("b", "handled")])));
        assert_eq!(view.status.as_deref(), Some("handled"));
        assert!(view.done);
        // a failure is said before an answer
        let failing = receipt_view(Some(&receipt(vec![agent("a", "failed"), agent("b", "handled")])));
        assert_eq!(failing.status.as_deref(), Some("failed"));
        assert!(!failing.done);
    }

    #[test]
    fn nobody_and_no_ai() {
        // routed to nobody, with no mention: final
        let nobody = receipt_view(Some(&receipt(vec![])));
        assert_eq!(nobody.status.as_deref(), Some("nobody"));
        // with a mention that may answer: nothing to say yet
        let mut mentioned = receipt(vec![]);
        mentioned.mentioned = vec!["a".to_owned()];
        assert!(receipt_view(Some(&mentioned)).status.is_none());
        // an agent's own message waits for nobody
        let mut by_agent = receipt(vec![]);
        by_agent.by_agent = true;
        assert!(receipt_view(Some(&by_agent)).status.is_none());
        // an @mention that the server blocked does not count
        let mut blocked = receipt(vec![]);
        blocked.mentioned = vec!["a".to_owned()];
        blocked.blocked = vec!["a".to_owned()];
        assert_eq!(receipt_view(Some(&blocked)).status.as_deref(), Some("nobody"));
        // no AI at all
        let mut no_ai = receipt(vec![agent("a", "seen"), agent("b", "no_ai")]);
        no_ai.no_ai = true;
        let view = receipt_view(Some(&no_ai));
        assert_eq!(view.status.as_deref(), Some("no_ai"));
        assert_eq!(view.agents, ["b"]);
        // the platform's AI used up
        let mut capped = receipt(vec![]);
        capped.platform_cap = true;
        assert_eq!(receipt_view(Some(&capped)).status.as_deref(), Some("platform_cap"));
        // a mention needed is said with nobody
        let mut needed = receipt(vec![]);
        needed.mention_needed = true;
        let view = receipt_view(Some(&needed));
        assert_eq!(view.status.as_deref(), Some("nobody"));
        assert!(view.mention_needed);
    }

    #[test]
    fn picking_and_empty() {
        let mut picking = receipt(vec![]);
        picking.picking = true;
        picking.routed = false;
        let view = receipt_view(Some(&picking));
        assert!(view.picking);
        assert!(view.status.is_none());
        // once routed, the picking flag no longer hides it
        picking.routed = true;
        assert!(!receipt_view(Some(&picking)).picking);
        // nothing at all: a message routed to nobody with no agent has nothing to say
        assert_eq!(receipt_view(None), View::default());
        assert!(receipt_view(Some(&receipt(vec![]))).status.is_none());
        assert!(receipt_view(Some(&receipt(vec![agent("a", "seen")]))).status.is_none());
    }

    #[test]
    fn the_ticks() {
        assert_eq!(receipt_ticks(None), "clock");
        // only seen: nobody picked it up
        assert_eq!(receipt_ticks(Some(&receipt(vec![agent("a", "seen")]))), "clock");
        // picked and waiting in line: still the clock
        assert_eq!(receipt_ticks(Some(&receipt(vec![agent("a", "picked")]))), "clock");
        // claimed: one tick
        assert_eq!(receipt_ticks(Some(&receipt(vec![agent("a", "claimed")]))), "check");
        // everyone acted: two
        assert_eq!(receipt_ticks(Some(&receipt(vec![agent("a", "handled"), agent("b", "passed")]))), "checks");
        // routed to nobody: two, since it is settled
        assert_eq!(receipt_ticks(Some(&receipt(vec![]))), "checks");
        // not routed and nobody seen: the clock
        let mut idle = receipt(vec![]);
        idle.routed = false;
        assert_eq!(receipt_ticks(Some(&idle)), "clock");
        // a referenced agent is not expected to act
        let mut referenced = receipt(vec![agent("a", "handled")]);
        referenced.referenced = vec!["a".to_owned()];
        assert_eq!(receipt_ticks(Some(&referenced)), "checks");
    }

    #[test]
    fn the_steer_words() {
        let waiting = receipt(vec![agent("a", "queued"), agent("b", "claimed")]);
        assert_eq!(steer_words("waiting", Some(&waiting), "a"), "computer");
        assert_eq!(steer_words("waiting", Some(&waiting), "b"), "waiting");
        assert_eq!(steer_words("steered", Some(&waiting), "a"), "steered");
        assert_eq!(steer_words("waiting", None, "a"), "waiting");
    }

    #[test]
    fn the_lines_and_the_state() {
        let view = receipt_view(Some(&receipt(vec![agent("a", "claimed")])));
        assert_eq!(status_line(&view), "claimed · a");
        assert_eq!(status_line(&View { status: Some("nobody".to_owned()), ..View::default() }), "Nobody will answer");
        assert!(
            status_line(&View { status: Some("nobody".to_owned()), mention_needed: true, ..View::default() })
                .contains("mention")
        );
        assert_eq!(status_line(&View { status: Some("passed".to_owned()), ..View::default() }), "No one replied");
        assert_eq!(status_line(&View { picking: true, ..View::default() }), "Picking who answers");
        assert_eq!(status_line(&View::default()), "");

        let state = view_json();
        assert_eq!(state["status"], "claimed");
        assert_eq!(state["ticks"], "check");
        assert_eq!(state["seen"].as_array().map(Vec::len), Some(1));
        assert_eq!(state["line"], "claimed · a");
        assert_eq!(summary(&view, "check").len(), 4);
    }

    fn view_json() -> Value {
        view(Some(&receipt(vec![agent("a", "claimed")])))
    }
}
