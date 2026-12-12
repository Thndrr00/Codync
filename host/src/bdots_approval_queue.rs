#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/ApprovalQueue.swift`: the queue of
//! permission requests waiting for a decision — which one the card shows, where it sits, when the
//! queued requests come from different sessions, and which later hook event makes one moot.
//!
//! Matching is per request (session and agent, plus tool and input for a finished tool call), never by
//! pill alone, so a decision always reaches the session that asked. Only `botInsights` uses this.
//!
//! `bdots_approvals` paints the card's lines; this holds the queue behind them.

use serde_json::{Value, json};

/// The most requests pending at once: each holds a socket and a 115 s timer, and the card shows one.
pub const MAX_PENDING: usize = 5;

/// How long a request waits for a decision before its terminal gets it back (milliseconds).
pub const TIMEOUT_MS: u64 = 115_000;

/// The event that makes a request moot because its tool finished.
pub const TOOL_DONE_EVENTS: [&str; 2] = ["PostToolUse", "PostToolUseFailure"];

/// The events that make every request of a session moot.
pub const SESSION_DONE_EVENTS: [&str; 5] = ["Stop", "StopFailure", "UserPromptSubmit", "SessionEnd", "Interrupt"];

/// One permission request waiting for a decision.
#[derive(Clone, Debug, PartialEq)]
pub struct Pending {
    pub id: String,
    pub session_id: String,
    /// "integration_claude", "agent_cursor"…
    pub pill_id: String,
    pub project_name: String,
    pub tool: String,
    pub command: String,
    /// The tool input serialised with sorted keys; "" when there was none.
    pub input_key: String,
    /// When it arrived (ms), so a slow decision can be told apart.
    pub received: u64,
    /// The pill it showed on when its session popped out, when it did.
    pub shown_pill: Option<String>,
}

impl Pending {
    /// A request that just arrived.
    pub fn new(id: &str, session_id: &str, pill_id: &str, tool: &str, command: &str, received: u64) -> Self {
        Pending {
            id: id.to_owned(),
            session_id: session_id.to_owned(),
            pill_id: pill_id.to_owned(),
            project_name: String::new(),
            tool: tool.to_owned(),
            command: command.to_owned(),
            input_key: String::new(),
            received,
            shown_pill: None,
        }
    }

    /// Where the card, the focus and the phone find the request.
    pub fn display_pill(&self) -> &str {
        self.shown_pill.as_deref().unwrap_or(&self.pill_id)
    }
}

/// Whether an event makes a request moot.
pub fn is_resolving_event(name: &str) -> bool {
    TOOL_DONE_EVENTS.contains(&name) || SESSION_DONE_EVENTS.contains(&name)
}

/// Whether a request is made moot by an event: a finished tool call needs the same tool and input, a
/// session ending needs only the same session.
pub fn is_resolved_by(
    entry: &Pending,
    event: &str,
    session_id: &str,
    pill_id: &str,
    tool: &str,
    input_key: &str,
) -> bool {
    if entry.pill_id != pill_id || entry.session_id != session_id {
        return false;
    }
    if TOOL_DONE_EVENTS.contains(&event) {
        return entry.tool == tool && entry.input_key == input_key;
    }
    SESSION_DONE_EVENTS.contains(&event)
}

/// The queue, oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Approvals {
    pub entries: Vec<Pending>,
}

impl Approvals {
    /// An empty queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// The request the card shows.
    pub fn head(&self) -> Option<&Pending> {
        self.entries.first()
    }

    /// How many are waiting.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether nothing waits.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Whether this request is queued.
    pub fn contains(&self, id: &str) -> bool {
        self.entries.iter().any(|entry| entry.id == id)
    }

    /// The request with this id.
    pub fn entry(&self, id: &str) -> Option<&Pending> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// Where a request sits, from 1, or nothing when it is not queued.
    pub fn position(&self, id: &str) -> Option<usize> {
        self.entries.iter().position(|entry| entry.id == id).map(|index| index + 1)
    }

    /// Whether the queued requests do not all come from the same session and agent.
    pub fn has_mixed_sources(&self) -> bool {
        let Some(first) = self.entries.first() else {
            return false;
        };
        self.entries.iter().any(|entry| entry.session_id != first.session_id || entry.pill_id != first.pill_id)
    }

    /// Whether any request waits behind a pill.
    pub fn has_entries_for(&self, pill_id: &str) -> bool {
        self.entries.iter().any(|entry| entry.pill_id == pill_id)
    }

    /// Queues a request behind the others, or turns it away when the queue is full.
    pub fn enqueue(&mut self, entry: Pending) -> bool {
        if self.entries.len() >= MAX_PENDING {
            return false;
        }
        self.entries.push(entry);
        true
    }

    /// Removes only the request with this id; the rest keep their order.
    pub fn remove(&mut self, id: &str) -> Option<Pending> {
        let index = self.entries.iter().position(|entry| entry.id == id)?;
        Some(self.entries.remove(index))
    }

    /// The oldest request behind a pill.
    pub fn first_for(&self, pill_id: &str) -> Option<&Pending> {
        self.entries.iter().find(|entry| entry.pill_id == pill_id)
    }

    /// The requests a later hook event made moot.
    pub fn resolved_by(
        &self,
        event: &str,
        session_id: &str,
        pill_id: &str,
        tool: &str,
        input_key: &str,
    ) -> Vec<&Pending> {
        self.entries.iter().filter(|entry| is_resolved_by(entry, event, session_id, pill_id, tool, input_key)).collect()
    }
}

/// Whether a request waited too long for its decision.
pub fn is_expired(entry: &Pending, now: u64) -> bool {
    now.saturating_sub(entry.received) >= TIMEOUT_MS
}

/// The requests whose time ran out, oldest first.
pub fn expired(queue: &Approvals, now: u64) -> Vec<&Pending> {
    queue.entries.iter().filter(|entry| is_expired(entry, now)).collect()
}

/// How long a request has left before its terminal gets it back.
pub fn time_left(entry: &Pending, now: u64) -> u64 {
    TIMEOUT_MS.saturating_sub(now.saturating_sub(entry.received))
}

/// How a request reads: "Bash · npm test".
pub fn request_line(entry: &Pending) -> String {
    if entry.command.is_empty() { entry.tool.clone() } else { format!("{} · {}", entry.tool, entry.command) }
}

/// The line the card shows for the whole queue.
pub fn queue_line(queue: &Approvals) -> String {
    let Some(head) = queue.head() else {
        return "Nothing to approve".to_owned();
    };
    let source = if queue.has_mixed_sources() { "sessions" } else { "session" };
    format!("{} waiting · {} ({source})", queue.len(), request_line(head))
}

/// Summary rows for the card.
pub fn summary(queue: &Approvals) -> Vec<(&'static str, String)> {
    let pills = queue
        .entries
        .iter()
        .map(|entry| entry.display_pill().to_owned())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    vec![
        ("waiting", crate::bdots_desk::compact_count(queue.len() as u64)),
        ("pill", crate::bdots_desk::compact_count(pills as u64)),
        ("free", MAX_PENDING.saturating_sub(queue.len()).to_string()),
        ("timeout", format!("{} s", TIMEOUT_MS / 1_000)),
    ]
}

/// The state the card reads.
pub fn state(queue: &Approvals) -> Value {
    let head = queue.head();
    json!({
        "count": queue.len(),
        "head": head.map(request_line),
        "pill": head.map(|entry| entry.display_pill().to_owned()),
        "tool": head.map(|entry| entry.tool.clone()),
        "position": head.and_then(|entry| queue.position(&entry.id)),
        "mixed": queue.has_mixed_sources(),
        "full": queue.len() >= MAX_PENDING,
        "line": queue_line(queue),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(id: &str, session: &str, pill: &str, tool: &str) -> Pending {
        Pending::new(id, session, pill, tool, "npm test", 1_000)
    }

    #[test]
    fn constants() {
        assert_eq!(MAX_PENDING, 5);
        assert_eq!(TIMEOUT_MS, 115_000);
        assert_eq!(TOOL_DONE_EVENTS, ["PostToolUse", "PostToolUseFailure"]);
        assert_eq!(SESSION_DONE_EVENTS.len(), 5);
        assert_eq!(Approvals::default(), Approvals::new());
    }

    #[test]
    fn which_events_resolve() {
        assert!(is_resolving_event("PostToolUse"));
        assert!(is_resolving_event("Stop"));
        assert!(is_resolving_event("Interrupt"));
        assert!(!is_resolving_event("PreToolUse"));
        assert!(!is_resolving_event(""));
    }

    #[test]
    fn a_finished_tool_resolves_only_its_own_request() {
        let mut entry = request("a1", "s1", "cli", "Bash");
        entry.input_key = r#"{"command":"npm test"}"#.to_owned();
        // same session, same tool, same input: moot
        assert!(is_resolved_by(&entry, "PostToolUse", "s1", "cli", "Bash", r#"{"command":"npm test"}"#));
        // a different input is another call, so the request still stands
        assert!(!is_resolved_by(&entry, "PostToolUse", "s1", "cli", "Bash", r#"{"command":"ls"}"#));
        // a different tool is another call too
        assert!(!is_resolved_by(&entry, "PostToolUse", "s1", "cli", "Read", r#"{"command":"npm test"}"#));
        // another session is never affected
        assert!(!is_resolved_by(&entry, "PostToolUse", "s2", "cli", "Bash", r#"{"command":"npm test"}"#));
    }

    #[test]
    fn a_session_ending_resolves_all_its_requests() {
        let entry = request("a1", "s1", "cli", "Bash");
        assert!(is_resolved_by(&entry, "Stop", "s1", "cli", "anything", "anything"));
        assert!(is_resolved_by(&entry, "SessionEnd", "s1", "cli", "", ""));
        assert!(is_resolved_by(&entry, "Interrupt", "s1", "cli", "", ""));
        // but not another session's
        assert!(!is_resolved_by(&entry, "Stop", "s2", "cli", "", ""));
        // and not the event that starts one
        assert!(!is_resolved_by(&entry, "PreToolUse", "s1", "cli", "Bash", ""));
    }

    #[test]
    fn the_queue_is_a_line() {
        let mut queue = Approvals::new();
        assert!(queue.is_empty());
        assert_eq!(queue_line(&queue), "Nothing to approve");
        assert!(queue.enqueue(request("a1", "s1", "cli", "Bash")));
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.head().unwrap().id, "a1");
        assert_eq!(queue_line(&queue), "1 waiting · Bash · npm test (session)");
    }

    #[test]
    fn positions_and_reading() {
        let mut queue = Approvals::new();
        queue.enqueue(request("a1", "s1", "cli", "Bash"));
        queue.enqueue(request("a2", "s1", "cli", "Read"));
        queue.enqueue(request("b1", "s2", "cursor", "Write"));
        assert_eq!(queue.position("a1"), Some(1));
        assert_eq!(queue.position("a2"), Some(2));
        assert_eq!(queue.position("b1"), Some(3));
        assert_eq!(queue.position("nope"), None);
        assert!(queue.contains("a2"));
        assert!(queue.entry("b1").is_some());
        assert!(queue.has_entries_for("cursor"));
        assert!(!queue.has_entries_for("codex"));
        assert_eq!(queue.first_for("cli").unwrap().id, "a1");
        // removing what is not there changes nothing
        assert!(queue.remove("nope").is_none());
        let taken = queue.remove("a2").unwrap();
        assert_eq!(taken.id, "a2");
        assert_eq!(queue.len(), 2);
        // the rest keep their order
        assert_eq!(queue.entries[0].id, "a1");
        assert_eq!(queue.entries[1].id, "b1");
    }

    #[test]
    fn mixed_sources() {
        let mut queue = Approvals::new();
        assert!(!queue.has_mixed_sources());
        queue.enqueue(request("a1", "s1", "cli", "Bash"));
        // one request is never mixed
        assert!(!queue.has_mixed_sources());
        // the same session on the same pill stays one source
        queue.enqueue(request("a2", "s1", "cli", "Read"));
        assert!(!queue.has_mixed_sources());
        // another session makes it mixed
        queue.enqueue(request("b1", "s2", "cli", "Write"));
        assert!(queue.has_mixed_sources());
        assert!(queue_line(&queue).contains("(sessions)"));
    }

    #[test]
    fn the_queue_has_a_ceiling() {
        let mut queue = Approvals::new();
        for index in 0..MAX_PENDING {
            assert!(queue.enqueue(request(&format!("a{index}"), &format!("s{index}"), "cli", "Bash")));
        }
        assert_eq!(queue.len(), MAX_PENDING);
        // one more is turned away
        assert!(!queue.enqueue(request("extra", "sx", "cli", "Bash")));
        assert_eq!(queue.len(), MAX_PENDING);
        assert!(!queue.contains("extra"));
        // a freed place takes one again
        queue.remove("a0");
        assert!(queue.enqueue(request("again", "sx", "cli", "Bash")));
        assert_eq!(queue.len(), MAX_PENDING);
    }

    #[test]
    fn a_later_event_empties_the_right_requests() {
        let mut bash = request("a1", "s1", "cli", "Bash");
        bash.input_key = "in1".to_owned();
        let mut read = request("a2", "s1", "cli", "Read");
        read.input_key = "in2".to_owned();
        let mut other = request("b1", "s2", "cli", "Bash");
        other.input_key = "in1".to_owned();
        let mut queue = Approvals::new();
        for entry in [bash, read, other] {
            queue.enqueue(entry);
        }
        // the finished Bash call clears only the matching request
        let done = queue.resolved_by("PostToolUse", "s1", "cli", "Bash", "in1");
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].id, "a1");
        // the session ending clears both of its requests, not the other session's
        let stop = queue.resolved_by("Stop", "s1", "cli", "", "");
        assert_eq!(stop.len(), 2);
        assert!(stop.iter().all(|entry| entry.session_id == "s1"));
        // an event that resolves nothing
        assert!(queue.resolved_by("PreToolUse", "s1", "cli", "Bash", "in1").is_empty());
    }

    #[test]
    fn a_request_that_waited_too_long() {
        let entry = request("a1", "s1", "cli", "Bash");
        assert!(!is_expired(&entry, 1_000));
        assert!(!is_expired(&entry, 115_999));
        assert!(is_expired(&entry, 116_000));
        let mut queue = Approvals::new();
        queue.enqueue(entry);
        queue.enqueue(Pending { received: 200_000, ..request("a2", "s2", "cli", "Read") });
        let gone = expired(&queue, 130_000);
        assert_eq!(gone.len(), 1);
        assert_eq!(gone[0].id, "a1");
        assert!(expired(&queue, 0).is_empty());
        assert_eq!(time_left(&queue.entries[0], 1_000), TIMEOUT_MS);
        assert_eq!(time_left(&queue.entries[0], 40_000), 76_000);
        assert_eq!(time_left(&queue.entries[0], 999_999), 0);
    }

    #[test]
    fn words_and_state() {
        let entry = request("a1", "s1", "cli", "Bash");
        assert_eq!(request_line(&entry), "Bash · npm test");
        let bare = Pending::new("a2", "s1", "cli", "Read", "", 1_000);
        assert_eq!(request_line(&bare), "Read");
        // a popped-out session shows on its own pill
        let popped = Pending { shown_pill: Some("agent_cursor#2".to_owned()), ..entry.clone() };
        assert_eq!(popped.display_pill(), "agent_cursor#2");
        let mut queue = Approvals::new();
        queue.enqueue(entry);
        let state = state(&queue);
        assert_eq!(state["count"], 1);
        assert_eq!(state["pill"], "cli");
        assert_eq!(state["tool"], "Bash");
        assert_eq!(state["position"], 1);
        assert_eq!(state["mixed"], false);
        assert_eq!(state["full"], false);
        assert_eq!(summary(&queue).len(), 4);
        assert_eq!(summary(&queue)[2].1, "4");
        assert_eq!(state(&Approvals::new())["head"], Value::Null);
    }
}
