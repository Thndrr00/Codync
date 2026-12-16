#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/PillSessionRegistry.swift`: the agent
//! sessions living behind one card. Two `claude` started in two projects land on the same card, so
//! without a session set the first one to end wipes the card and the diffs the second is still filling.
//!
//! Everything is a plain table over the clock a caller passes in; nothing here reads the time. Only
//! `botInsights` uses this.

use serde_json::{Value, json};

/// A session unheard of for this long (seconds) counts as gone: a `SessionEnd` that never arrives (a
/// killed terminal, a crash) would otherwise pin the card to a session nobody runs.
pub const MAX_SILENCE_S: u64 = 12 * 3_600;

/// A session mid-turn emits an event every few seconds, so this long (seconds) without one means its
/// `Stop` went missing. Longer than any tool call the agent will wait on.
pub const MAX_TURN_SILENCE_S: u64 = 30 * 60;

/// How far a terminal event is allowed to reach.
pub const SCOPES: [&str; 2] = ["pill", "sessionOnly"];

/// What a card shows while a session owns it.
pub const DISPLAY_FIELDS: [&str; 5] = ["session", "projectName", "cwd", "hostApp", "bundleId"];

/// The events that make a session mid-turn (a stray notification does not).
pub const WORKING_EVENTS: [&str; 3] = ["pre_tool_use", "tool_use", "user_prompt"];

/// The events that end a turn without ending the session.
pub const TURN_END_EVENTS: [&str; 1] = ["stop"];

/// A session behind a card, as the registry keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub id: String,
    pub project_name: String,
    pub cwd: String,
    pub host_app: String,
    pub bundle_id: String,
    pub working: bool,
    pub last_seen: u64,
    /// The last time it was mid-turn or ended one; a stray notification does not move it.
    pub last_worked: u64,
}

/// Every session, oldest first, per card.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Registry {
    /// Card → sessions, oldest first.
    pub order: Vec<(String, Vec<String>)>,
    pub sessions: Vec<Session>,
}

impl Registry {
    /// An empty registry.
    pub fn new() -> Self {
        Registry::default()
    }

    /// The sessions of one card, oldest first.
    fn order_of(&self, pill: &str) -> Vec<String> {
        self.order.iter().find(|(card, _)| card == pill).map(|(_, list)| list.clone()).unwrap_or_default()
    }

    /// Forgets the sessions that went silent, and stops counting a turn whose `Stop` went missing.
    pub fn sweep(&mut self, now: u64) {
        let stale: Vec<String> = self
            .sessions
            .iter()
            .filter(|session| now.saturating_sub(session.last_seen) > MAX_SILENCE_S)
            .map(|session| session.id.clone())
            .collect();
        for session in &mut self.sessions {
            if !stale.contains(&session.id)
                && session.working
                && now.saturating_sub(session.last_seen) > MAX_TURN_SILENCE_S
            {
                session.working = false;
            }
        }
        if stale.is_empty() {
            return;
        }
        self.sessions.retain(|session| !stale.contains(&session.id));
        for (_, list) in &mut self.order {
            list.retain(|id| !stale.contains(id));
        }
        self.order.retain(|(_, list)| !list.is_empty());
    }

    /// Records the session that sent an event as live behind a card.
    pub fn note(&mut self, pill: &str, session: &Session) {
        if !self.order.iter().any(|(card, _)| card == pill) {
            self.order.push((pill.to_owned(), Vec::new()));
        }
        let order = self.order.iter_mut().find(|(card, _)| card == pill).map(|(_, list)| list);
        if let Some(order) = order {
            if !order.contains(&session.id) {
                order.push(session.id.clone());
            }
        }
        match self.sessions.iter_mut().find(|seen| seen.id == session.id) {
            Some(seen) => {
                seen.project_name = session.project_name.clone();
                if !session.cwd.is_empty() {
                    seen.cwd = session.cwd.clone();
                }
                if !session.host_app.is_empty() {
                    seen.host_app = session.host_app.clone();
                }
                if !session.bundle_id.is_empty() {
                    seen.bundle_id = session.bundle_id.clone();
                }
                if session.working {
                    seen.working = true;
                    seen.last_worked = session.last_seen;
                }
                seen.last_seen = session.last_seen;
            }
            None => self.sessions.push(Session {
                working: session.working,
                last_worked: if session.working { session.last_seen } else { 0 },
                ..session.clone()
            }),
        }
    }

    /// Ends a session's turn without ending the session: the user may send another prompt at once.
    pub fn end_turn(&mut self, pill: &str, session: &str, now: u64) -> &'static str {
        self.sweep(now);
        if let Some(seen) = self.sessions.iter_mut().find(|seen| seen.id == session) {
            seen.working = false;
            seen.last_seen = now;
            seen.last_worked = now;
        }
        if self.order_of(pill).is_empty() {
            self.order.retain(|(card, _)| card != pill);
        }
        scope(self.sessions.iter().any(|seen| seen.working && self.order_of(pill).contains(&seen.id)))
    }

    /// Drops a session for good: the card only follows when it was the last one live, so a card and
    /// its diffs survive a sibling session ending.
    pub fn end_session(&mut self, pill: &str, session: &str, now: u64) -> &'static str {
        self.sweep(now);
        for (_, list) in &mut self.order {
            list.retain(|id| id != session);
        }
        self.sessions.retain(|seen| seen.id != session);
        let left = self.order_of(pill);
        if left.is_empty() {
            self.order.retain(|(card, _)| card != pill);
            return "pill";
        }
        "sessionOnly"
    }

    /// The session whose project name and cwd the card shows: the oldest one mid-turn (it keeps the
    /// name while parallel sessions work), else the one that worked last, else the oldest live one.
    pub fn display_owner(&self, pill: &str) -> Option<Session> {
        let order = self.order_of(pill);
        let working = order.iter().find(|id| self.sessions.iter().any(|seen| seen.id == **id && seen.working));
        let last_worked = order
            .iter()
            .max_by_key(|id| self.sessions.iter().find(|seen| seen.id == **id).map_or(0, |seen| seen.last_worked));
        let id = working.or(last_worked)?;
        self.sessions.iter().find(|seen| seen.id == *id).cloned()
    }

    /// Whether this session may write the card's name and cwd (a first event is never dropped).
    pub fn owns_display(&self, pill: &str, session: &str) -> bool {
        self.display_owner(pill).is_none_or(|owner| owner.id == session)
    }

    /// What a session shows behind a card, when it is live there.
    pub fn display(&self, pill: &str, session: &str) -> Option<Session> {
        if !self.order_of(pill).contains(&session.to_owned()) {
            return None;
        }
        self.sessions.iter().find(|seen| seen.id == session).cloned()
    }

    /// How many sessions live behind a card.
    pub fn live_count(&self, pill: &str) -> usize {
        self.order_of(pill).len()
    }

    /// How many of them are mid-turn.
    pub fn working_count(&self, pill: &str) -> usize {
        let order = self.order_of(pill);
        self.sessions.iter().filter(|seen| seen.working && order.contains(&seen.id)).count()
    }
}

/// `pill` when no other session is mid-turn behind the card, `sessionOnly` when one still is.
fn scope(any_working: bool) -> &'static str {
    if any_working { "sessionOnly" } else { "pill" }
}

/// Whether an event means the session is mid-turn.
pub fn is_working_event(kind: &str) -> bool {
    WORKING_EVENTS.contains(&kind)
}

/// Whether an event ends a turn without ending the session.
pub fn is_turn_end(kind: &str) -> bool {
    TURN_END_EVENTS.contains(&kind)
}

/// The card an event belongs to: from the client that sent it (its bundle id, its `term_program`, its
/// agent), never from the session, so two `claude` in two projects share one card.
pub fn card_for(bundle_id: &str, term_program: &str, agent: &str) -> String {
    let agent = agent.trim().to_lowercase();
    if !agent.is_empty() {
        return format!("integration_{}", agent.replace(|ch: char| !ch.is_ascii_alphanumeric(), "_"));
    }
    for (value, prefix) in [(bundle_id, ""), (term_program, "")] {
        let value = value.trim().to_lowercase();
        if !value.is_empty() {
            let key = value.replace(|ch: char| !ch.is_ascii_alphanumeric(), "_");
            return format!("{prefix}integration_{key}");
        }
    }
    "integration_unknown".to_owned()
}

/// The line a card shows: how many sessions live behind it and how many work.
pub fn sessions_line(live: usize, working: usize) -> String {
    if live == 0 {
        return "No session".to_owned();
    }
    if working == 0 {
        return format!("{live} idle");
    }
    if working == live {
        return format!("{live} working");
    }
    format!("{working} of {live} working")
}

/// The state as the card reads it.
pub fn state(registry: &Registry, pill: &str) -> Value {
    let owner = registry.display_owner(pill);
    json!({
        "live": registry.live_count(pill),
        "working": registry.working_count(pill),
        "line": sessions_line(registry.live_count(pill), registry.working_count(pill)),
        "owner": owner.as_ref().map(|session| session.project_name.clone()),
        "cwd": owner.as_ref().map(|session| session.cwd.clone()),
        "hostApp": owner.as_ref().map(|session| session.host_app.clone()),
    })
}

/// Summary rows for the card.
pub fn summary(live: usize, working: usize, pill: &str) -> Vec<(&'static str, String)> {
    vec![
        ("live", crate::bdots_desk::compact_count(live as u64)),
        ("working", crate::bdots_desk::compact_count(working as u64)),
        ("scope", scope(working > 0).to_owned()),
        ("pill", crate::bdots_agent_input::clip(pill, 60)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(id: &str, project: &str, at: u64) -> Session {
        Session {
            id: id.to_owned(),
            project_name: project.to_owned(),
            cwd: format!("/work/{project}"),
            host_app: "com.apple.Terminal".to_owned(),
            bundle_id: "com.microsoft.VSCode".to_owned(),
            working: false,
            last_seen: at,
            last_worked: 0,
        }
    }

    fn working(id: &str, project: &str, at: u64) -> Session {
        Session { working: true, ..session(id, project, at) }
    }

    #[test]
    fn constants() {
        assert_eq!(MAX_SILENCE_S, 43_200);
        assert_eq!(MAX_TURN_SILENCE_S, 1_800);
        assert_eq!(SCOPES.len(), 2);
        assert_eq!(WORKING_EVENTS.len(), 3);
        assert_eq!(TURN_END_EVENTS.len(), 1);
        assert_eq!(DISPLAY_FIELDS.len(), 5);
    }

    #[test]
    fn two_sessions_share_a_card() {
        let mut registry = Registry::new();
        registry.note("integration_claude", &working("a", "alpha", 10));
        registry.note("integration_claude", &working("b", "beta", 11));
        assert_eq!(registry.live_count("integration_claude"), 2);
        assert_eq!(registry.working_count("integration_claude"), 2);
        // the oldest working one owns the name, so it does not flip between them
        assert_eq!(registry.display_owner("integration_claude").unwrap().project_name, "alpha");
        assert!(registry.owns_display("integration_claude", "a"));
        assert!(!registry.owns_display("integration_claude", "b"));
        // a card with no session yet lets the first event through
        assert!(registry.owns_display("integration_other", "z"));
    }

    #[test]
    fn the_first_end_does_not_wipe_the_card() {
        let mut registry = Registry::new();
        registry.note("integration_claude", &working("a", "alpha", 10));
        registry.note("integration_claude", &working("b", "beta", 11));
        // one session stops: the other is still mid-turn, so the card stays as it is
        assert_eq!(registry.end_turn("integration_claude", "a", 20), "sessionOnly");
        assert_eq!(registry.live_count("integration_claude"), 2);
        assert_eq!(registry.working_count("integration_claude"), 1);
        // ending it for good still leaves the sibling
        assert_eq!(registry.end_session("integration_claude", "a", 30), "sessionOnly");
        assert_eq!(registry.live_count("integration_claude"), 1);
        // the last one ending takes the card with it
        assert_eq!(registry.end_session("integration_claude", "b", 40), "pill");
        assert_eq!(registry.live_count("integration_claude"), 0);
    }

    #[test]
    fn the_one_that_worked_last_owns_the_name() {
        let mut registry = Registry::new();
        registry.note("p", &session("a", "alpha", 10));
        registry.note("p", &session("b", "beta", 20));
        // neither is working: the one that worked last, and neither has, so the first of them
        assert_eq!(registry.display_owner("p").unwrap().project_name, "alpha");
        // b ends a turn, so it becomes the last to work
        registry.end_turn("p", "b", 30);
        assert_eq!(registry.display_owner("p").unwrap().project_name, "beta");
    }

    #[test]
    fn silence_sweeps_a_session_away() {
        let mut registry = Registry::new();
        registry.note("p", &working("a", "alpha", 0));
        registry.note("p", &working("b", "beta", MAX_SILENCE_S));
        // a was last seen long before the limit: it is gone
        registry.sweep(MAX_SILENCE_S + 1);
        assert_eq!(registry.live_count("p"), 1);
        assert!(registry.display_owner("p").is_some_and(|owner| owner.id == "b"));
        // and the card goes when the last one does
        registry.sweep(MAX_SILENCE_S * 3);
        assert_eq!(registry.live_count("p"), 0);
    }

    #[test]
    fn a_missing_stop_stops_counting_as_working() {
        let mut registry = Registry::new();
        registry.note("p", &working("a", "alpha", 0));
        // just inside both limits: still working
        registry.sweep(MAX_TURN_SILENCE_S);
        assert_eq!(registry.working_count("p"), 1);
        // past the turn limit but well inside the session limit: not working, still live
        registry.sweep(MAX_TURN_SILENCE_S + 1);
        assert_eq!(registry.working_count("p"), 0);
        assert_eq!(registry.live_count("p"), 1);
    }

    #[test]
    fn a_second_event_keeps_the_details_it_knows() {
        let mut registry = Registry::new();
        registry.note("p", &Session { host_app: "com.apple.Terminal".to_owned(), ..session("a", "alpha", 10) });
        // an event with no terminal and no bundle id doesn't erase them
        registry.note(
            "p",
            &Session {
                cwd: String::new(),
                host_app: String::new(),
                bundle_id: String::new(),
                ..session("a", "renamed", 20)
            },
        );
        let shown = registry.display("p", "a").unwrap();
        assert_eq!(shown.project_name, "renamed");
        assert_eq!(shown.cwd, "/work/alpha");
        assert_eq!(shown.host_app, "com.apple.Terminal");
        assert_eq!(shown.bundle_id, "com.microsoft.VSCode");
        // a session that isn't live behind the card shows nothing
        assert!(registry.display("p", "zz").is_none());
        assert!(registry.display("other", "a").is_none());
    }

    #[test]
    fn cards_come_from_the_client() {
        assert_eq!(card_for("", "", "claude"), "integration_claude");
        assert_eq!(card_for("", "", "Claude Code"), "integration_claude_code");
        assert_eq!(card_for("com.microsoft.VSCode", "", ""), "integration_com_microsoft_vscode");
        assert_eq!(card_for("", "Apple_Terminal", ""), "integration_apple_terminal");
        assert_eq!(card_for("", "", ""), "integration_unknown");
        // the agent wins over the client
        assert_eq!(card_for("com.microsoft.VSCode", "xterm", "codex"), "integration_codex");
    }

    #[test]
    fn events() {
        assert!(is_working_event("pre_tool_use"));
        assert!(is_working_event("user_prompt"));
        assert!(!is_working_event("notification"));
        assert!(!is_working_event("session_start"));
        assert!(is_turn_end("stop"));
        assert!(!is_turn_end("pre_tool_use"));
    }

    #[test]
    fn words_and_state() {
        assert_eq!(sessions_line(0, 0), "No session");
        assert_eq!(sessions_line(1, 0), "1 idle");
        assert_eq!(sessions_line(2, 2), "2 working");
        assert_eq!(sessions_line(3, 1), "1 of 3 working");
        let mut registry = Registry::new();
        let state = state(&registry, "p");
        assert_eq!(state["live"], 0);
        assert!(state["owner"].is_null());
        registry.note("p", &working("a", "alpha", 10));
        let state = state(&registry, "p");
        assert_eq!(state["live"], 1);
        assert_eq!(state["owner"], "alpha");
        assert_eq!(state["line"], "1 working");
        assert_eq!(summary(1, 1, "integration_claude").len(), 4);
        assert_eq!(summary(0, 0, "x")[2].1, "pill");
    }
}
