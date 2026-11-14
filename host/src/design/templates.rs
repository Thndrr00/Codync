//! Render templates: the shapes a bot starts from when it makes something visual.
//!
//! A template names the kind of page, deck or email, the scenario it belongs to and the sections
//! it should hold, so every bot produces the same structure for the same job. Ids are the ones a
//! client sends back when someone picks a template; adding one is additive, and an id this host
//! doesn't know is simply not offered.

use serde::Serialize;

/// How the result is rendered: a scrolling page, a slide deck or a single email.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Page,
    Deck,
    Email,
}

/// One template: what it is called, how it renders, which scenario it serves, and the sections to
/// produce.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    pub mode: Mode,
    /// The scenario a client filters by: `design`, `marketing`, `operation`, `engineering`,
    /// `product`, `finance`, `hr`, `sale` or `personal`.
    pub scenario: &'static str,
    /// What the bot makes from it, in one sentence.
    pub description: &'static str,
    /// The sections the bot should produce, in order.
    pub outline: &'static [&'static str],
}

/// The templates this host ships.
pub const TEMPLATES: &[Template] = &[
    Template {
        id: "landing",
        name: "Landing page",
        mode: Mode::Page,
        scenario: "marketing",
        description: "Launch a product, a waitlist or a campaign: a hero that says what it is, proof it works, and a single action.",
        outline: &[
            "Hero: the product in one line, a supporting sentence and the primary action",
            "Proof: a customer logo row, one metric or a short quote",
            "Problem: what is broken today, in the reader's words",
            "Three capabilities, each a benefit headline and one sentence",
            "How it works in three steps",
            "Pricing, or the waitlist offer and what a place gets",
            "FAQ: the three objections that stop the action",
            "Closing action, in the same words as the hero",
            "Footer: owner, links and legal",
        ],
    },
    Template {
        id: "dashboard",
        name: "Dashboard",
        mode: Mode::Page,
        scenario: "operation",
        description: "Show a team the few numbers that decide what they do next: key figures, a trend and a table readable without a legend.",
        outline: &[
            "Purpose line and the one time range every number uses",
            "Three to five key figures, each with a unit, a delta and its period",
            "One trend chart with labeled axes and a marked target",
            "Breakdown table sorted by what matters, with totals",
            "What changed and what to do about it",
            "Empty, loading and error states for every panel",
            "Source and freshness of the data",
        ],
    },
    Template {
        id: "deck",
        name: "Deck",
        mode: Mode::Deck,
        scenario: "sale",
        description: "Pitch, review or report in slides someone reads without you: one idea per slide and the ask on the second.",
        outline: &[
            "Title: the subject, the audience and the date",
            "The ask or the decision, in one sentence",
            "Context: where things stand",
            "The insight that changes the decision",
            "The approach in three moves",
            "Evidence: numbers, quotes or a demo",
            "Plan and timeline with owners",
            "Risks and how each is handled",
            "Next steps with dates",
        ],
    },
    Template {
        id: "email",
        name: "Email",
        mode: Mode::Email,
        scenario: "marketing",
        description: "Announce, invite or follow up in one message: one purpose and one action, in a column that survives Outlook.",
        outline: &[
            "Subject line under 50 characters and preview text under 90",
            "Opening line that says why this arrived",
            "Two or three short sections, each with one point",
            "One action, repeated once as a linked label",
            "Plain-text sign-off from a person",
            "Footer: who sent it and how to stop hearing from us",
        ],
    },
    Template {
        id: "runbook",
        name: "Runbook",
        mode: Mode::Page,
        scenario: "engineering",
        description: "Hand an on-call engineer the steps for a known failure at three in the morning: symptoms, commands, checks and a way back.",
        outline: &[
            "When to use this runbook and when not to",
            "Symptoms and the alert that sends someone here",
            "Access and prerequisites",
            "Numbered steps, each with the exact command and the expected output",
            "Verification that the system is healthy again",
            "Rollback or mitigation when a step fails",
            "Escalation: who to wake and how",
            "Follow-up: what to record afterwards",
        ],
    },
    Template {
        id: "report",
        name: "Report",
        mode: Mode::Page,
        scenario: "product",
        description: "Answer a question with evidence someone will forward: the answer first, then the evidence, then what to do.",
        outline: &[
            "Summary: the answer in three sentences",
            "Context and the question being answered",
            "Method, data and its limits",
            "Findings, each with the evidence behind it",
            "Charts or tables that carry the argument",
            "Recommendations, each with an owner and a date",
            "Appendix: sources, definitions and raw figures",
        ],
    },
    Template {
        id: "okr",
        name: "OKRs",
        mode: Mode::Page,
        scenario: "operation",
        description: "Set or review a quarter's goals so progress is measurable and owned: an objective, key results with baselines, and scoring.",
        outline: &[
            "Objective in one sentence someone outside the team understands",
            "Three or four key results, each with a baseline, a target and a unit",
            "One owner per key result",
            "Initiatives that move each key result",
            "Check-in cadence and what gets reviewed",
            "Risks and dependencies",
            "Scoring legend from 0 to 1",
        ],
    },
    Template {
        id: "social",
        name: "Social posts",
        mode: Mode::Page,
        scenario: "marketing",
        description: "Turn one idea into a short set of posts for a feed: one message, several hooks, sized for a phone.",
        outline: &[
            "The one sentence every post repeats",
            "Three to five posts, each with its own hook",
            "Copy per post, inside the platform's limit",
            "Image or type direction per post, with alt text",
            "Hashtags or mentions only where the platform needs them",
            "Publishing order and the link each post points to",
        ],
    },
];

/// The scenarios a client may filter by.
pub const SCENARIOS: &[&str] = &[
    "design",
    "marketing",
    "operation",
    "engineering",
    "product",
    "finance",
    "hr",
    "sale",
    "personal",
];
