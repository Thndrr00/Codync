#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/agent-computer.ts` (Apache 2.0): an agent's computer as one entry and one
//! dialog.
//!
//! Its status line, first match wins: a hold; the workspace's own computer on its way (the agent has none yet); the
//! computer's own trouble (away for what we do to it, or not answering: asleep in standby is no trouble); a paused
//! computer; a browser request waiting for this person or another, or a screen this person or another drives; the agent at
//! work; and why nothing can be shown (a program too old, screens off or to install, the browser turned off, the Cloud's
//! computer joining, or nothing says why). The entry's one button (Help on a request for this person, a picker for an agent
//! with no computer); its portrait (the workspace's computer drawn as a server, a connected one by its system; dimmed while
//! prepared, dark when it doesn't answer, paused while held or paused); and the dialog's stage (the pause alone, the
//! progress, the agent's browser page, its screen, or the cover with why nothing shows).
//!
//! Times are epoch milliseconds, already read from the server's timestamps. Only `botInsights` uses this.

use serde_json::{Value, json};

/// The workspace's own computer, drawn as a server.
pub const WORKSPACE_COMPUTER_KIND: &str = "workspace";

/// The steps a workspace's computer goes through before it is ready.
pub const SETUP_PHASES: &[&str] = &["reserving", "starting", "installing", "connecting", "waiting", "problem", "ready"];

/// What the entry and the dialog read of an agent's computer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    /// `cloud` (the workspace's own computer) or `selfhost`.
    pub edition: String,
    /// The agent is held, or the workspace is on hold.
    pub held: bool,
    /// The workspace's own computer while it is prepared.
    pub setup: Option<Setup>,
    /// The computer the agent works on; none: no computer.
    pub machine: Option<Machine>,
    /// Its screen as the server says it; none while unknown.
    pub desktop: Option<Desktop>,
    /// Its browser can run on its computer now.
    pub browser: bool,
    /// Why its browser can't, when it can't.
    pub browser_reason: Option<String>,
    /// The agent may use its browser.
    pub browser_granted: bool,
    /// Its open request or take over.
    pub handoff: Option<Handoff>,
    /// Who is looking.
    pub user_id: String,
    /// A run of the agent works on its computer now.
    pub working: bool,
    pub now: i64,
}

/// The workspace's own computer being prepared.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Setup {
    pub phase: String,
    /// About how long it has left, when known.
    pub eta: Option<i64>,
}

/// The computer the agent works on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Machine {
    pub online: bool,
    /// Asleep in standby is no trouble.
    pub standby: bool,
    /// Away for what we do to it (a move, a restart): never "offline".
    pub away: bool,
    pub paused: bool,
    pub paused_until: Option<i64>,
    pub kind: Option<String>,
    pub os: Option<String>,
    /// The computer can show screens to agents.
    pub desktop_use: Option<bool>,
}

/// Its screen as the server says it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Desktop {
    pub available: bool,
    pub reason: Option<String>,
}

/// An open request or take over of its browser or screen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Handoff {
    pub status: String,
    /// Who it was asked of; none: nobody in particular.
    pub requested_for: Option<String>,
    pub controller: Option<String>,
    pub expires_at: Option<i64>,
    /// `ask` or a take over.
    pub kind: String,
}

/// The entry's status line, first match wins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryState {
    Held,
    Preparing { eta: Option<i64> },
    Waiting,
    Problem,
    Moving,
    Offline,
    Paused { until: Option<i64> },
    NeedsYou,
    NeedsOther { user_id: String },
    You,
    Other { user_id: String },
    Working,
    Unavailable { cause: &'static str },
    NoScreen,
    NoBrowser,
    NoComputer,
    Available,
}

impl EntryState {
    pub fn as_str(&self) -> &'static str {
        match self {
            EntryState::Held => "held",
            EntryState::Preparing { .. } => "preparing",
            EntryState::Waiting => "waiting",
            EntryState::Problem => "problem",
            EntryState::Moving => "moving",
            EntryState::Offline => "offline",
            EntryState::Paused { .. } => "paused",
            EntryState::NeedsYou => "needsYou",
            EntryState::NeedsOther { .. } => "needsOther",
            EntryState::You => "you",
            EntryState::Other { .. } => "other",
            EntryState::Working => "working",
            EntryState::Unavailable { .. } => "unavailable",
            EntryState::NoScreen => "noScreen",
            EntryState::NoBrowser => "noBrowser",
            EntryState::NoComputer => "noComputer",
            EntryState::Available => "available",
        }
    }
}

/// Whether the workspace's own computer is still being prepared.
pub fn setup_pending(setup: Option<&Setup>) -> bool {
    setup.is_some_and(|setup| setup.phase != "ready")
}

/// The portrait's light while prepared: dimmed, dark on a problem, lit when ready.
pub fn setup_portrait(phase: &str) -> &'static str {
    match phase {
        "reserving" | "starting" | "installing" | "connecting" => "preparing",
        "problem" => "offline",
        "ready" => "online",
        _ => "paused",
    }
}

/// A computer drawn by its system.
pub fn computer_kind(os: Option<&str>) -> &'static str {
    match os {
        Some("darwin") | Some("macos") => "mac",
        Some("windows") => "windows",
        Some("linux") => "linux",
        _ => "other",
    }
}

/// Paused now: `until` absent or still ahead.
pub fn machine_paused(machine: &Machine, now: i64) -> bool {
    if !machine.paused {
        return false;
    }
    match machine.paused_until {
        None => true,
        Some(until) => until > now,
    }
}

/// The workspace's own computer isn't ready, and the agent has none yet: it waits for that one.
fn waits_for_workspace(facts: &Facts) -> bool {
    facts.edition == "cloud" && facts.machine.is_none() && setup_pending(facts.setup.as_ref())
}

/// Why nothing of the agent's computer can be shown: its line and its cover.
pub fn cant_show(facts: &Facts) -> &'static str {
    if facts.machine.is_none() && facts.edition == "cloud" {
        return "joining";
    }
    let reason = facts.desktop.as_ref().and_then(|desktop| desktop.reason.as_deref());
    let browser_only = matches!(reason, Some("no_desktop") | Some("browser_only"))
        || facts.machine.as_ref().and_then(|machine| machine.desktop_use) == Some(false);
    if browser_only && facts.browser_reason.as_deref() == Some("switched_off") {
        return "browserOff";
    }
    if reason == Some("runner_outdated") || (browser_only && facts.browser_reason.as_deref() == Some("outdated")) {
        return "outdated";
    }
    if browser_only {
        return "unknown";
    }
    match reason {
        Some("not_allowed") => "screensOff",
        Some("desktop_unavailable") => "screensMissing",
        _ => "unknown",
    }
}

/// A request waits for this person: it went to them, or to nobody in particular.
pub fn asks_me(handoff: &Handoff, user_id: &str) -> bool {
    handoff.requested_for.as_deref().is_none_or(|requested| requested == user_id)
}

/// A request that still waits: pending, and not past its end.
pub fn is_waiting_handoff(handoff: &Handoff, now: i64) -> bool {
    handoff.status == "pending" && handoff.expires_at.is_none_or(|expires| expires > now)
}

/// The entry's state. A hold wins over everything.
pub fn entry_state(facts: &Facts) -> EntryState {
    if facts.held {
        return EntryState::Held;
    }
    if waits_for_workspace(facts) {
        if let Some(setup) = &facts.setup {
            return match setup.phase.as_str() {
                "waiting" => EntryState::Waiting,
                "problem" => EntryState::Problem,
                _ => EntryState::Preparing { eta: setup.eta },
            };
        }
    }
    let asleep = facts.machine.as_ref().is_some_and(|machine| machine.standby);
    if let Some(machine) = &facts.machine {
        if !machine.online && machine.away {
            return EntryState::Moving;
        }
        if !machine.online && !asleep {
            return EntryState::Offline;
        }
    }
    if facts.edition == "selfhost" && facts.machine.as_ref().is_some_and(|machine| machine_paused(machine, facts.now)) {
        return EntryState::Paused { until: facts.machine.as_ref().and_then(|machine| machine.paused_until) };
    }
    if let Some(handoff) = facts.handoff.as_ref().filter(|handoff| is_waiting_handoff(handoff, facts.now)) {
        return if asks_me(handoff, &facts.user_id) {
            EntryState::NeedsYou
        } else {
            EntryState::NeedsOther { user_id: handoff.requested_for.clone().unwrap_or_default() }
        };
    }
    if let Some(handoff) = &facts.handoff {
        if handoff.status == "active" {
            if let Some(controller) = &handoff.controller {
                return if *controller == facts.user_id {
                    EntryState::You
                } else {
                    EntryState::Other { user_id: controller.clone() }
                };
            }
        }
    }
    if facts.working {
        return EntryState::Working;
    }
    let neither = facts.desktop.as_ref().and_then(|desktop| desktop.reason.as_deref()) == Some("no_desktop")
        && !facts.browser_granted;
    let shown = facts.desktop.as_ref().is_some_and(|desktop| desktop.available) || facts.browser;
    if !shown && !neither && !asleep && (facts.machine.is_some() || facts.edition == "cloud") {
        return EntryState::Unavailable { cause: cant_show(facts) };
    }
    if neither {
        let screens =
            facts.edition == "cloud" || facts.machine.as_ref().and_then(|machine| machine.desktop_use) != Some(false);
        return if screens { EntryState::NoScreen } else { EntryState::NoBrowser };
    }
    if facts.machine.is_none() && facts.edition == "selfhost" {
        return EntryState::NoComputer;
    }
    EntryState::Available
}

/// The entry's one button: Help on a request for this person, a picker for an agent with no computer.
pub fn entry_button(state: &EntryState) -> &'static str {
    match state {
        EntryState::NeedsYou => "help",
        EntryState::NoComputer => "choose",
        _ => "open",
    }
}

/// The entry's portrait: the workspace's computer drawn as a server, a connected one by its system.
pub fn entry_kind(edition: &str, machine: Option<&Machine>) -> &'static str {
    if edition == "cloud" || machine.and_then(|machine| machine.kind.as_deref()) == Some("managed") {
        WORKSPACE_COMPUTER_KIND
    } else {
        computer_kind(machine.and_then(|machine| machine.os.as_deref()))
    }
}

/// The portrait's light: dimmed while it is prepared, dark when it doesn't answer, paused while held or paused.
pub fn entry_portrait(state: &EntryState, setup: Option<&Setup>) -> &'static str {
    match state {
        EntryState::Preparing { .. } | EntryState::Waiting | EntryState::Problem => match setup {
            Some(setup) => setup_portrait(&setup.phase),
            None => "paused",
        },
        EntryState::Offline => "offline",
        EntryState::Paused { .. } | EntryState::Held | EntryState::Moving => "paused",
        _ => "online",
    }
}

/// What the dialog's stage shows.
pub fn surface_of(facts: &Facts) -> &'static str {
    if waits_for_workspace(facts) {
        return if facts.held { "held" } else { "preparing" };
    }
    if let Some(handoff) = &facts.handoff {
        if handoff.status == "active" && handoff.controller.as_deref() == Some(facts.user_id.as_str()) {
            let drives = facts.desktop.as_ref().is_some_and(|desktop| desktop.available) && handoff.kind != "ask";
            if !drives {
                return "page";
            }
        }
    }
    if facts.machine.as_ref().is_some_and(|machine| !machine.online || machine.standby) {
        return "cover";
    }
    if facts.desktop.as_ref().is_some_and(|desktop| desktop.available) {
        return "screen";
    }
    if facts.browser {
        return "page";
    }
    "cover"
}

/// The state the card reads.
pub fn view() -> Value {
    let ready = Machine { online: true, os: Some("darwin".to_owned()), desktop_use: Some(true), ..Machine::default() };
    let base = Facts {
        edition: "selfhost".to_owned(),
        machine: Some(ready.clone()),
        desktop: Some(Desktop { available: true, reason: None }),
        user_id: "u1".to_owned(),
        now: 1_000_000,
        ..Facts::default()
    };
    let held = Facts { held: true, ..base.clone() };
    let preparing = Facts {
        edition: "cloud".to_owned(),
        machine: None,
        setup: Some(Setup { phase: "installing".to_owned(), eta: Some(120_000) }),
        ..Facts::default()
    };
    let waiting = Facts { setup: Some(Setup { phase: "waiting".to_owned(), ..Setup::default() }), ..preparing.clone() };
    let problem = Facts { setup: Some(Setup { phase: "problem".to_owned(), ..Setup::default() }), ..preparing.clone() };
    let offline = Facts { machine: Some(Machine { online: false, ..ready.clone() }), ..base.clone() };
    let moving = Facts { machine: Some(Machine { online: false, away: true, ..ready.clone() }), ..base.clone() };
    let asleep = Facts { machine: Some(Machine { online: false, standby: true, ..ready.clone() }), ..base.clone() };
    let paused = Facts {
        machine: Some(Machine { paused: true, paused_until: Some(2_000_000), ..ready.clone() }),
        ..base.clone()
    };
    let handoff = Handoff {
        status: "pending".to_owned(),
        requested_for: None,
        controller: None,
        expires_at: None,
        kind: "ask".to_owned(),
    };
    let asks = Facts { handoff: Some(handoff.clone()), ..base.clone() };
    let other =
        Facts { handoff: Some(Handoff { requested_for: Some("u2".to_owned()), ..handoff.clone() }), ..base.clone() };
    let driving = Facts {
        handoff: Some(Handoff { status: "active".to_owned(), controller: Some("u1".to_owned()), ..handoff.clone() }),
        ..base.clone()
    };
    let working = Facts { working: true, ..base.clone() };
    let hidden = Facts {
        desktop: Some(Desktop { available: false, reason: Some("runner_outdated".to_owned()) }),
        browser: false,
        ..base.clone()
    };
    let no_screen = Facts {
        desktop: Some(Desktop { available: false, reason: Some("no_desktop".to_owned()) }),
        browser: false,
        ..base.clone()
    };
    let no_computer = Facts { machine: None, ..base.clone() };
    let state = entry_state(&base);
    let preparing_eta = match entry_state(&preparing) {
        EntryState::Preparing { eta } => eta,
        _ => None,
    };
    json!({
        "headline": format!("{} phases · {} states", SETUP_PHASES.len(), 17),
        "tone": "accent",
        "icon": "desktopcomputer.and.macbook",
        "workspaceKind": WORKSPACE_COMPUTER_KIND,
        "phases": SETUP_PHASES,
        "entry": {
            "held": entry_state(&held).as_str(),
            "preparing": entry_state(&preparing).as_str(),
            "waiting": entry_state(&waiting).as_str(),
            "problem": entry_state(&problem).as_str(),
            "offline": entry_state(&offline).as_str(),
            "moving": entry_state(&moving).as_str(),
            "asleep": entry_state(&asleep).as_str(),
            "paused": entry_state(&paused).as_str(),
            "asks": entry_state(&asks).as_str(),
            "other": entry_state(&other).as_str(),
            "driving": entry_state(&driving).as_str(),
            "working": entry_state(&working).as_str(),
            "hidden": entry_state(&hidden).as_str(),
            "noScreen": entry_state(&no_screen).as_str(),
            "noComputer": entry_state(&no_computer).as_str(),
            "available": state.as_str(),
        },
        "eta": preparing_eta,
        "cause": cant_show(&hidden),
        "browserOff": cant_show(&Facts { browser_reason: Some("switched_off".to_owned()), ..no_screen.clone() }),
        "asksMe": asks_me(&handoff, "u1"),
        "asksOther": asks_me(&Handoff { requested_for: Some("u2".to_owned()), ..handoff.clone() }, "u1"),
        "buttons": { "help": entry_button(&entry_state(&asks)), "choose": entry_button(&entry_state(&no_computer)), "open": entry_button(&state) },
        "kinds": {
            "cloud": entry_kind("cloud", None),
            "managed": entry_kind("selfhost", Some(&Machine { kind: Some("managed".to_owned()), ..Machine::default() })),
            "mac": entry_kind("selfhost", Some(&ready)),
            "windows": computer_kind(Some("windows")),
            "linux": computer_kind(Some("linux")),
        },
        "portraits": {
            "held": entry_portrait(&entry_state(&held), None),
            "preparing": entry_portrait(&entry_state(&preparing), preparing.setup.as_ref()),
            "offline": entry_portrait(&entry_state(&offline), None),
            "online": entry_portrait(&state, None),
        },
        "setup": { "pending": setup_pending(preparing.setup.as_ref()), "ready": setup_pending(Some(&Setup { phase: "ready".to_owned(), ..Setup::default() })) },
        "surface": {
            "held": surface_of(&held),
            "preparing": surface_of(&preparing),
            "driving": surface_of(&driving),
            "offline": surface_of(&offline),
            "available": surface_of(&base),
            "page": surface_of(&Facts { desktop: Some(Desktop { available: false, reason: None }), ..base.clone() }),
        },
        "line": format!("{} · {}", entry_state(&base).as_str(), entry_kind("cloud", None)),
        "summary": [
            { "key": "states", "value": "17" },
            { "key": "phases", "value": SETUP_PHASES.len().to_string() },
            { "key": "cause", "value": cant_show(&hidden) },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready() -> Machine {
        Machine { online: true, os: Some("darwin".to_owned()), desktop_use: Some(true), ..Machine::default() }
    }

    fn base() -> Facts {
        Facts {
            edition: "selfhost".to_owned(),
            machine: Some(ready()),
            desktop: Some(Desktop { available: true, reason: None }),
            user_id: "u1".to_owned(),
            now: 1_000_000,
            ..Facts::default()
        }
    }

    #[test]
    fn the_state() {
        // a hold wins over everything
        assert_eq!(entry_state(&Facts { held: true, ..base() }), EntryState::Held);
        // the workspace's own computer on its way
        let preparing = Facts {
            edition: "cloud".to_owned(),
            machine: None,
            setup: Some(Setup { phase: "installing".to_owned(), eta: Some(120_000) }),
            ..Facts::default()
        };
        assert_eq!(entry_state(&preparing), EntryState::Preparing { eta: Some(120_000) });
        let waiting =
            Facts { setup: Some(Setup { phase: "waiting".to_owned(), ..Setup::default() }), ..preparing.clone() };
        assert_eq!(entry_state(&waiting), EntryState::Waiting);
        let problem =
            Facts { setup: Some(Setup { phase: "problem".to_owned(), ..Setup::default() }), ..preparing.clone() };
        assert_eq!(entry_state(&problem), EntryState::Problem);
        // the computer's own trouble; asleep is no trouble
        assert_eq!(
            entry_state(&Facts { machine: Some(Machine { online: false, ..ready() }), ..base() }),
            EntryState::Offline
        );
        assert_eq!(
            entry_state(&Facts { machine: Some(Machine { online: false, away: true, ..ready() }), ..base() }),
            EntryState::Moving
        );
        assert_eq!(
            entry_state(&Facts { machine: Some(Machine { online: false, standby: true, ..ready() }), ..base() }),
            EntryState::Available
        );
        // a paused computer, only on a self-hosted one
        let paused =
            Facts { machine: Some(Machine { paused: true, paused_until: Some(2_000_000), ..ready() }), ..base() };
        assert_eq!(entry_state(&paused), EntryState::Paused { until: Some(2_000_000) });
        assert_eq!(entry_state(&Facts { edition: "cloud".to_owned(), ..paused.clone() }), EntryState::Available);
        // a request waiting for this person or another
        let handoff = Handoff { status: "pending".to_owned(), ..Handoff::default() };
        assert_eq!(entry_state(&Facts { handoff: Some(handoff.clone()), ..base() }), EntryState::NeedsYou);
        let theirs = Handoff { requested_for: Some("u2".to_owned()), ..handoff.clone() };
        assert_eq!(
            entry_state(&Facts { handoff: Some(theirs), ..base() }),
            EntryState::NeedsOther { user_id: "u2".to_owned() }
        );
        // a screen this person or another drives
        let mine = Handoff { status: "active".to_owned(), controller: Some("u1".to_owned()), ..handoff.clone() };
        assert_eq!(entry_state(&Facts { handoff: Some(mine), ..base() }), EntryState::You);
        let theirs = Handoff { status: "active".to_owned(), controller: Some("u2".to_owned()), ..handoff.clone() };
        assert_eq!(
            entry_state(&Facts { handoff: Some(theirs), ..base() }),
            EntryState::Other { user_id: "u2".to_owned() }
        );
        // the agent at work, and why nothing can be shown
        assert_eq!(entry_state(&Facts { working: true, ..base() }), EntryState::Working);
        let hidden = Facts {
            desktop: Some(Desktop { available: false, reason: Some("runner_outdated".to_owned()) }),
            browser: false,
            ..base()
        };
        assert_eq!(entry_state(&hidden), EntryState::Unavailable { cause: "outdated" });
        // a computer without screens, or with the browser off
        let no_screen = Facts {
            desktop: Some(Desktop { available: false, reason: Some("no_desktop".to_owned()) }),
            browser: false,
            ..base()
        };
        assert_eq!(entry_state(&no_screen), EntryState::NoScreen);
        let no_browser = Facts { machine: Some(Machine { desktop_use: Some(false), ..ready() }), ..no_screen.clone() };
        assert_eq!(entry_state(&no_browser), EntryState::NoBrowser);
        // an agent with no computer
        assert_eq!(entry_state(&Facts { machine: None, ..base() }), EntryState::NoComputer);
        assert_eq!(entry_state(&base()), EntryState::Available);
        assert_eq!(EntryState::NeedsOther { user_id: "u2".to_owned() }.as_str(), "needsOther");
    }

    #[test]
    fn the_causes_and_the_handoffs() {
        let base = base();
        // the cause, from the screen's reason and the browser's
        assert_eq!(cant_show(&Facts { machine: None, edition: "cloud".to_owned(), ..base.clone() }), "joining");
        let outdated = Facts {
            desktop: Some(Desktop { available: false, reason: Some("runner_outdated".to_owned()) }),
            ..base.clone()
        };
        assert_eq!(cant_show(&outdated), "outdated");
        let off = Facts {
            desktop: Some(Desktop { available: false, reason: Some("no_desktop".to_owned()) }),
            browser_reason: Some("switched_off".to_owned()),
            ..base.clone()
        };
        assert_eq!(cant_show(&off), "browserOff");
        let not_allowed = Facts {
            desktop: Some(Desktop { available: false, reason: Some("not_allowed".to_owned()) }),
            ..base.clone()
        };
        assert_eq!(cant_show(&not_allowed), "screensOff");
        let missing = Facts {
            desktop: Some(Desktop { available: false, reason: Some("desktop_unavailable".to_owned()) }),
            ..base.clone()
        };
        assert_eq!(cant_show(&missing), "screensMissing");
        let unknown =
            Facts { desktop: Some(Desktop { available: false, reason: Some("nope".to_owned()) }), ..base.clone() };
        assert_eq!(cant_show(&unknown), "unknown");
        // a request waits for this person, or nobody in particular; past its end, no
        let handoff = Handoff { status: "pending".to_owned(), ..Handoff::default() };
        assert!(asks_me(&handoff, "u1"));
        assert!(!asks_me(&Handoff { requested_for: Some("u2".to_owned()), ..handoff.clone() }, "u1"));
        assert!(is_waiting_handoff(&handoff, 1_000_000));
        assert!(!is_waiting_handoff(&Handoff { status: "active".to_owned(), ..handoff.clone() }, 1_000_000));
        assert!(!is_waiting_handoff(&Handoff { expires_at: Some(500_000), ..handoff.clone() }, 1_000_000));
        assert!(is_waiting_handoff(&Handoff { expires_at: Some(2_000_000), ..handoff.clone() }, 1_000_000));
    }

    #[test]
    fn the_look() {
        // the button
        let handoff = Handoff { status: "pending".to_owned(), ..Handoff::default() };
        let base = base();
        assert_eq!(entry_button(&entry_state(&Facts { handoff: Some(handoff), ..base.clone() })), "help");
        assert_eq!(entry_button(&entry_state(&Facts { machine: None, ..base.clone() })), "choose");
        assert_eq!(entry_button(&entry_state(&base)), "open");
        // the portrait: the workspace's computer as a server, a connected one by its system
        assert_eq!(entry_kind("cloud", None), "workspace");
        assert_eq!(
            entry_kind("selfhost", Some(&Machine { kind: Some("managed".to_owned()), ..Machine::default() })),
            "workspace"
        );
        assert_eq!(entry_kind("selfhost", Some(&ready())), "mac");
        assert_eq!(computer_kind(Some("windows")), "windows");
        assert_eq!(computer_kind(None), "other");
        // its light
        assert_eq!(entry_portrait(&EntryState::Held, None), "paused");
        assert_eq!(entry_portrait(&EntryState::Offline, None), "offline");
        assert_eq!(entry_portrait(&EntryState::Available, None), "online");
        assert_eq!(
            entry_portrait(
                &EntryState::Preparing { eta: None },
                Some(&Setup { phase: "installing".to_owned(), ..Setup::default() })
            ),
            "preparing"
        );
        assert_eq!(
            entry_portrait(&EntryState::Problem, Some(&Setup { phase: "problem".to_owned(), ..Setup::default() })),
            "offline"
        );
        assert_eq!(setup_portrait("ready"), "online");
        // setup pending until ready
        assert!(setup_pending(Some(&Setup { phase: "waiting".to_owned(), ..Setup::default() })));
        assert!(!setup_pending(Some(&Setup { phase: "ready".to_owned(), ..Setup::default() })));
        assert!(!setup_pending(None));
        // the dialog's stage
        let preparing = Facts {
            edition: "cloud".to_owned(),
            machine: None,
            setup: Some(Setup { phase: "installing".to_owned(), ..Setup::default() }),
            ..Facts::default()
        };
        assert_eq!(surface_of(&preparing), "preparing");
        assert_eq!(surface_of(&Facts { held: true, ..preparing.clone() }), "held");
        assert_eq!(surface_of(&base), "screen");
        assert_eq!(surface_of(&Facts { machine: Some(Machine { online: false, ..ready() }), ..base.clone() }), "cover");
        let page = Facts { desktop: Some(Desktop { available: false, reason: None }), browser: true, ..base.clone() };
        assert_eq!(surface_of(&page), "page");
        let driving = Facts {
            handoff: Some(Handoff {
                status: "active".to_owned(),
                controller: Some("u1".to_owned()),
                ..Handoff::default()
            }),
            ..page.clone()
        };
        assert_eq!(surface_of(&driving), "screen");
        let asking = Facts {
            handoff: Some(Handoff {
                status: "active".to_owned(),
                controller: Some("u1".to_owned()),
                kind: "ask".to_owned(),
                ..Handoff::default()
            }),
            ..Facts { desktop: Some(Desktop { available: true, reason: None }), ..base.clone() }
        };
        assert_eq!(surface_of(&asking), "page");
    }

    #[test]
    fn the_state_card() {
        let state = view();
        assert_eq!(state["entry"]["held"], "held");
        assert_eq!(state["entry"]["preparing"], "preparing");
        assert_eq!(state["eta"], 120_000);
        assert_eq!(state["entry"]["asleep"], "available");
        assert_eq!(state["entry"]["asks"], "needsYou");
        assert_eq!(state["entry"]["other"], "needsOther");
        assert_eq!(state["entry"]["driving"], "you");
        assert_eq!(state["entry"]["noScreen"], "noScreen");
        assert_eq!(state["entry"]["noComputer"], "noComputer");
        assert_eq!(state["cause"], "outdated");
        assert_eq!(state["browserOff"], "browserOff");
        assert_eq!(state["asksMe"], true);
        assert_eq!(state["asksOther"], false);
        assert_eq!(state["buttons"]["help"], "help");
        assert_eq!(state["kinds"]["managed"], "workspace");
        assert_eq!(state["kinds"]["windows"], "windows");
        assert_eq!(state["portraits"]["offline"], "offline");
        assert_eq!(state["setup"]["pending"], true);
        assert_eq!(state["setup"]["ready"], false);
        assert_eq!(state["surface"]["held"], "held");
        assert_eq!(state["surface"]["available"], "screen");
        assert_eq!(state["summary"][2]["key"], "cause");
    }
}
