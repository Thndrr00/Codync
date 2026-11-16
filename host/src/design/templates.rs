//! Render templates: the shapes a bot starts from when it makes something visual.
//!
//! A template names the kind of page, deck or email, the scenario it belongs to and the sections
//! it should hold, so every bot produces the same structure for the same job. Ids are the ones a
//! client sends back when someone picks a template; adding one is additive, and an id this host
//! doesn't know is simply not offered.
//!
//! Deck variants are named `deck-<theme>-<style>`, where the theme is one of [`THEMES`] and the
//! style is the deck's structure. A theme carries only a palette, so a deck's shape and its look
//! stay independent: the agent gets the outline from the template and the colors from the theme.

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
    // Deck variants: `deck-<theme>-<style>`. Each one is a complete outline; the theme only
    // supplies the palette, so the same structure can be asked for in another look.
    Template {
        id: "deck-swiss-grid",
        name: "Swiss Grid deck",
        mode: Mode::Deck,
        scenario: "design",
        description: "A strict grid where every slide holds one assertion and the evidence sits in aligned columns beside it.",
        outline: &[
            "Cover: the claim in one line, the audience and the date",
            "Index: the five slides, as a numbered grid",
            "One assertion per slide, with a rule and generous white space",
            "Evidence beside each assertion: a figure, a table or a short quote",
            "The decision slide, with the options and the recommended one",
            "Next step, owner and date",
        ],
    },
    Template {
        id: "deck-editorial-story",
        name: "Editorial Story deck",
        mode: Mode::Deck,
        scenario: "product",
        description: "A narrative deck that reads like a feature: a question, a turn and a recommendation backed by evidence.",
        outline: &[
            "Cover: a short title and one sentence of promise",
            "The question this deck answers, in the reader's words",
            "Context in three short paragraphs, not bullets",
            "Three findings, each with the evidence behind it",
            "The turn: what the evidence changes",
            "Recommendation, with what happens if nobody acts",
        ],
    },
    Template {
        id: "deck-midnight-launch",
        name: "Midnight Launch deck",
        mode: Mode::Deck,
        scenario: "marketing",
        description: "A dark-stage launch deck that builds from the problem to one demo moment and the ask.",
        outline: &[
            "Cover: product name, one-line promise and date",
            "The problem: what is broken today",
            "The demo moment: one screen or flow, shown large",
            "Three capabilities, each a benefit headline and one sentence",
            "Proof: one metric, one customer or one quote",
            "Availability, price and the action",
        ],
    },
    Template {
        id: "deck-terminal-review",
        name: "Terminal Review deck",
        mode: Mode::Deck,
        scenario: "engineering",
        description: "A dense engineering review that reports what shipped, what broke and what the next cycle holds.",
        outline: &[
            "Cover: the period, the commit range and the owner",
            "What shipped, with links to the changes",
            "Metrics: latency, errors, cost and the trend beside each",
            "Incidents and near misses, with the duration and the fix",
            "Debt and risks, each with a severity and an owner",
            "Next cycle: three goals, their checks and the review date",
        ],
    },
    Template {
        id: "deck-bold-pitch",
        name: "Bold Pitch deck",
        mode: Mode::Deck,
        scenario: "sale",
        description: "A poster-scale pitch where the ask is on the second slide and every slide can be read from across a room.",
        outline: &[
            "Cover: the company, the ask and the round",
            "The ask and what it buys, in one sentence",
            "The problem, in the customer's words",
            "The solution, shown as one strong visual",
            "Market and timing, with the number that matters",
            "Traction and team, one proof per slide",
            "The ask again, with the contact",
        ],
    },
    Template {
        id: "deck-sage-workshop",
        name: "Sage Workshop deck",
        mode: Mode::Deck,
        scenario: "hr",
        description: "A calm workshop deck that sets one goal, runs three exercises and closes with commitments.",
        outline: &[
            "Cover: the goal, the group and the time",
            "Agenda with the minutes each part takes",
            "One warm-up question everyone answers",
            "Three exercises, each with a prompt and a time box",
            "The group's output, captured on one slide",
            "Commitments: who does what by when",
        ],
    },
    Template {
        id: "deck-ocean-strategy",
        name: "Ocean Strategy deck",
        mode: Mode::Deck,
        scenario: "operation",
        description: "A strategy deck that names three bets, what the team stops doing and how progress is reviewed.",
        outline: &[
            "Cover: the planning horizon and the owner",
            "Where we are: three facts and one constraint",
            "Three bets, each with a thesis and a first move",
            "What we stop doing, and what that frees",
            "Milestones, owners and the check-in cadence",
            "What would make us change the plan",
        ],
    },
    Template {
        id: "deck-citrus-roadmap",
        name: "Citrus Roadmap deck",
        mode: Mode::Deck,
        scenario: "product",
        description: "A bright now-next-later roadmap that shows dependencies and the date each item is judged on.",
        outline: &[
            "Cover: the product, the quarter and the owner",
            "Now: what is in progress, with its launch criterion",
            "Next: what starts once now ships",
            "Later: what is worth keeping on the map",
            "Dependencies and risks, each with an owner",
            "Review dates and what changes the order",
        ],
    },
    Template {
        id: "deck-rose-portfolio",
        name: "Rose Portfolio deck",
        mode: Mode::Deck,
        scenario: "personal",
        description: "A portfolio deck where each case shows the problem, the move and the result in the same three beats.",
        outline: &[
            "Cover: name, discipline and one line of positioning",
            "Selected work: three cases and the order to read them",
            "Case one: problem, move and result",
            "Case two: problem, move and result",
            "How you work: three principles, each with a practice",
            "Contact and what you want next",
        ],
    },
    Template {
        id: "deck-mono-report",
        name: "Mono Report deck",
        mode: Mode::Deck,
        scenario: "finance",
        description: "A plain, numbered report deck: the answer first, the method, the findings and the appendix.",
        outline: &[
            "Cover: the report's title, period and author",
            "Summary: the answer in three sentences",
            "Method, data and its limits",
            "Findings, each with a figure and a source",
            "Recommendation with the cost and the owner",
            "Appendix: definitions and the raw figures",
        ],
    },
    Template {
        id: "deck-cobalt-product",
        name: "Cobalt Product deck",
        mode: Mode::Deck,
        scenario: "product",
        description: "A product review deck that follows one user's problem from the current flow to the proposed one and its metrics.",
        outline: &[
            "Cover: the feature, the team and the review date",
            "The user's problem, with one quote or observation",
            "The current flow and where it breaks",
            "The proposed flow, screen by screen",
            "Success metrics, their baseline and their target",
            "Rollout, guardrails and the decision requested",
        ],
    },
    Template {
        id: "deck-sand-onboarding",
        name: "Sand Onboarding deck",
        mode: Mode::Deck,
        scenario: "hr",
        description: "A first-week onboarding deck with access, the first task and the people to meet.",
        outline: &[
            "Cover: welcome, the role and the start date",
            "The first week, day by day",
            "Accounts and access, with who grants each",
            "The first task: what done means and who reviews it",
            "People to meet, with what each one owns",
            "Where to ask, what to read and the check-in date",
        ],
    },
    Template {
        id: "deck-swiss-data",
        name: "Swiss Data deck",
        mode: Mode::Deck,
        scenario: "finance",
        description: "A data deck with one headline number per slide, its comparison and the caveat that keeps it honest.",
        outline: &[
            "Cover: the measure, the period and the source",
            "The headline number, large, with its unit and delta",
            "Comparison against the target and the prior period",
            "Distribution, not only the average",
            "Caveat: what the data cannot say",
            "The decision the number supports",
        ],
    },
    Template {
        id: "deck-editorial-proposal",
        name: "Editorial Proposal deck",
        mode: Mode::Deck,
        scenario: "sale",
        description: "A written proposal in slides: what we understood, how we work, what it costs and when it starts.",
        outline: &[
            "Cover: the client, the project and the date",
            "What we understood, in the client's words",
            "The approach in three phases, with what each ends in",
            "Timeline, team and what we need from the client",
            "Price and what is included at each option",
            "Next step, with a date and a named person",
        ],
    },
    Template {
        id: "deck-midnight-demo",
        name: "Midnight Demo deck",
        mode: Mode::Deck,
        scenario: "engineering",
        description: "A dark demo deck that sets the scenario, walks the live steps and says plainly what is real and what is mocked.",
        outline: &[
            "Cover: what is being demoed and the environment",
            "The scenario, from the user's point of view",
            "Live steps, numbered, with what to click and what to expect",
            "What is real and what is mocked",
            "Known limits and the failure to recover from",
            "Follow-up: the build, the docs and the owner",
        ],
    },
];

/// One deck theme: a name and the four colors a deck uses. It carries no layout, so any style can
/// be asked for in any theme (`deck-<theme>-<style>`).
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub background: &'static str,
    pub text: &'static str,
    pub accent: &'static str,
    /// Secondary text, rules and quiet surfaces.
    pub muted: &'static str,
}

/// The themes a deck template can name.
pub const THEMES: &[Theme] = &[
    Theme { id: "swiss", name: "Swiss", background: "#ffffff", text: "#0a0a0a", accent: "#e11d2e", muted: "#6b7280" },
    Theme {
        id: "editorial",
        name: "Editorial",
        background: "#faf7f2",
        text: "#1d1a16",
        accent: "#8a3b2a",
        muted: "#6b6257",
    },
    Theme {
        id: "midnight",
        name: "Midnight",
        background: "#0b1020",
        text: "#e8ecff",
        accent: "#7c9aff",
        muted: "#8a93ab",
    },
    Theme {
        id: "terminal",
        name: "Terminal",
        background: "#0b0b0b",
        text: "#e8e8e8",
        accent: "#7ee787",
        muted: "#9a9a9a",
    },
    Theme { id: "bold", name: "Bold", background: "#fff8e7", text: "#0a0a0a", accent: "#ff4d00", muted: "#6b6558" },
    Theme { id: "sage", name: "Sage", background: "#f2f5ef", text: "#1b241d", accent: "#3f6b4a", muted: "#66756a" },
    Theme { id: "ocean", name: "Ocean", background: "#f4f9fb", text: "#0b2733", accent: "#0e7490", muted: "#587887" },
    Theme { id: "citrus", name: "Citrus", background: "#fffdf2", text: "#1a1a0f", accent: "#d97706", muted: "#6f6a4d" },
    Theme { id: "rose", name: "Rose", background: "#fdf6f7", text: "#2a1519", accent: "#be123c", muted: "#7c6068" },
    Theme { id: "mono", name: "Mono", background: "#f5f6f7", text: "#16181d", accent: "#111827", muted: "#6b7280" },
    Theme { id: "cobalt", name: "Cobalt", background: "#ffffff", text: "#0b1b3a", accent: "#1d4ed8", muted: "#5b6b8c" },
    Theme { id: "sand", name: "Sand", background: "#f7f1e6", text: "#2a2218", accent: "#b45309", muted: "#756a58" },
];

/// The scenarios a client may filter by.
pub const SCENARIOS: &[&str] =
    &["design", "marketing", "operation", "engineering", "product", "finance", "hr", "sale", "personal"];
