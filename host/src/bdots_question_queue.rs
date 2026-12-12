#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/QuestionQueue.swift`: the queue of
//! questions waiting for an answer, one per session behind a pill. The head is what the card shows;
//! every question keeps its own connection, so an answer always goes back to the session that asked.
//!
//! A session waits on one question at a time: a newer one from the same session takes the older one's
//! place and slot, and the older comes back so its connection can be answered. Only `botInsights` uses
//! this.

use serde_json::{Value, json};

/// The most questions pending at once; each holds a socket and a 120 s timer.
pub const MAX_PENDING: usize = 5;

/// The pill a question shows on when its session did not pop out.
pub const FIRST_SLOT: usize = 1;

/// One waiting question.
#[derive(Clone, Debug, PartialEq)]
pub struct Queued {
    /// The question's own id.
    pub id: String,
    /// The session's id, or "<pill>+<cwd>" for a session that sends none.
    pub session_id: String,
    /// "integration_claude", "agent_cursor"…
    pub pill_id: String,
    pub project_name: String,
    /// The question, as the card reads it.
    pub question: String,
    /// Which record carries the question on the phone: 1 is the pill's own, 2, 3… its own.
    pub slot: usize,
    /// When it arrived (ms); an answer sent before it is not for it.
    pub received: u64,
    /// The pill it showed on when its session popped out, when it did.
    pub shown_pill: Option<String>,
}

impl Queued {
    /// A question that just arrived on the first slot.
    pub fn new(id: &str, session_id: &str, pill_id: &str, project_name: &str, question: &str, received: u64) -> Self {
        Queued {
            id: id.to_owned(),
            session_id: session_id.to_owned(),
            pill_id: pill_id.to_owned(),
            project_name: project_name.to_owned(),
            question: question.to_owned(),
            slot: FIRST_SLOT,
            received,
            shown_pill: None,
        }
    }

    /// Where the card and the focus find the question.
    pub fn display_pill(&self) -> &str {
        self.shown_pill.as_deref().unwrap_or(&self.pill_id)
    }

    /// The record that shows this question on the phone: the popped-out pill's own, else the pill's own
    /// for the first question behind it, "<pill>#q<slot>" for the others.
    pub fn phone_record_id(&self) -> String {
        if let Some(shown) = &self.shown_pill {
            return shown.clone();
        }
        if self.slot == FIRST_SLOT { self.pill_id.clone() } else { format!("{}#q{}", self.pill_id, self.slot) }
    }
}

/// What queueing a question did.
#[derive(Clone, Debug, PartialEq)]
pub enum Enqueued {
    /// Queued. `replaced` is the same session's earlier question, now out of the queue.
    Accepted(Option<Queued>),
    /// The queue was full; the newest goes back to its terminal.
    Full,
}

/// The queue, oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Queue {
    pub entries: Vec<Queued>,
}

impl Queue {
    /// An empty queue.
    pub fn new() -> Self {
        Self::default()
    }

    /// The question the card shows.
    pub fn head(&self) -> Option<&Queued> {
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

    /// Whether this question is in the queue.
    pub fn contains(&self, id: &str) -> bool {
        self.entries.iter().any(|entry| entry.id == id)
    }

    /// The question with this id.
    pub fn entry(&self, id: &str) -> Option<&Queued> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// Whether any question waits behind a pill.
    pub fn has_entries_for(&self, pill_id: &str) -> bool {
        self.entries.iter().any(|entry| entry.pill_id == pill_id)
    }

    /// Queues a question behind the others, giving it the lowest record slot free on its pill. A newer
    /// question from the same session takes the older one's place and slot, and the older comes back.
    pub fn enqueue(&mut self, entry: Queued) -> Enqueued {
        let mut entry = entry;
        let replaced = self
            .entries
            .iter()
            .position(|waiting| waiting.session_id == entry.session_id && waiting.pill_id == entry.pill_id)
            .map(|index| self.entries.remove(index));
        if let Some(older) = &replaced {
            entry.slot = older.slot;
        } else {
            let taken: Vec<usize> = self
                .entries
                .iter()
                .filter(|waiting| waiting.pill_id == entry.pill_id)
                .map(|waiting| waiting.slot)
                .collect();
            entry.slot = lowest_free_slot(&taken);
        }
        if self.entries.len() >= MAX_PENDING {
            return Enqueued::Full;
        }
        self.entries.push(entry);
        Enqueued::Accepted(replaced)
    }

    /// Removes a question (the person answered it, or it timed out) and returns it.
    pub fn remove(&mut self, id: &str) -> Option<Queued> {
        let index = self.entries.iter().position(|entry| entry.id == id)?;
        Some(self.entries.remove(index))
    }

    /// The first question behind a pill, oldest first.
    pub fn first_for(&self, pill_id: &str) -> Option<&Queued> {
        self.entries.iter().find(|entry| entry.pill_id == pill_id)
    }

    /// Every question behind a pill, oldest first.
    pub fn for_pill(&self, pill_id: &str) -> Vec<&Queued> {
        self.entries.iter().filter(|entry| entry.pill_id == pill_id).collect()
    }

    /// The questions whose answer is stale: they arrived after the answer was sent.
    pub fn stale_for(&self, session_id: &str, answered_at: u64) -> Vec<&Queued> {
        self.entries.iter().filter(|entry| entry.session_id == session_id && entry.received > answered_at).collect()
    }
}

/// The lowest slot from 1 up that no question of the pill has taken.
pub fn lowest_free_slot(taken: &[usize]) -> usize {
    let mut slot = FIRST_SLOT;
    while taken.contains(&slot) {
        slot += 1;
    }
    slot
}

/// How long a question waits for an answer before its terminal gets it back (milliseconds).
pub const TIMEOUT_MS: u64 = 120_000;

/// Whether a question has waited too long.
pub fn is_stale(entry: &Queued, now: u64) -> bool {
    now.saturating_sub(entry.received) >= TIMEOUT_MS
}

/// The questions whose time ran out, oldest first.
pub fn timed_out(queue: &Queue, now: u64) -> Vec<&Queued> {
    queue.entries.iter().filter(|entry| is_stale(entry, now)).collect()
}

/// How long a question has left before its terminal gets it back.
pub fn time_left(entry: &Queued, now: u64) -> u64 {
    TIMEOUT_MS.saturating_sub(now.saturating_sub(entry.received))
}

/// How a question reads on a card: "Claude Code · Which pill?".
pub fn question_line(entry: &Queued, project: &str) -> String {
    if project.is_empty() {
        format!("{} · {}", entry.display_pill(), entry.question)
    } else {
        format!("{project} · {}", entry.question)
    }
}

/// The line the card shows for the whole queue.
pub fn queue_line(queue: &Queue) -> String {
    match queue.head() {
        None => "No question waiting".to_owned(),
        Some(head) if queue.len() == 1 => format!("1 waiting · {}", head.question),
        Some(head) => format!("{} waiting · {}", queue.len(), head.question),
    }
}

/// Summary rows for the card.
pub fn summary(queue: &Queue) -> Vec<(&'static str, String)> {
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
        ("max", MAX_PENDING.to_string()),
    ]
}

/// The state the card reads.
pub fn state(queue: &Queue) -> Value {
    let head = queue.head();
    json!({
        "count": queue.len(),
        "head": head.map(|entry| entry.question.clone()),
        "pill": head.map(|entry| entry.display_pill().to_owned()),
        "record": head.map(Queued::phone_record_id),
        "slot": head.map(|entry| entry.slot),
        "full": queue.len() >= MAX_PENDING,
        "line": queue_line(queue),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn question(id: &str, session: &str, pill: &str) -> Queued {
        Queued::new(id, session, pill, "Codync", "Which pill?", 1_000)
    }

    #[test]
    fn constants() {
        assert_eq!(MAX_PENDING, 5);
        assert_eq!(FIRST_SLOT, 1);
        assert_eq!(Queue::default(), Queue::new());
    }

    #[test]
    fn where_a_question_shows() {
        let entry = question("q1", "s1", "integration_claude");
        assert_eq!(entry.display_pill(), "integration_claude");
        assert_eq!(entry.phone_record_id(), "integration_claude");
        // the second question behind the same pill gets its own record
        let second = Queued { slot: 2, ..entry.clone() };
        assert_eq!(second.phone_record_id(), "integration_claude#q2");
        // a popped-out session shows on its own pill, and its record is that pill's
        let popped = Queued { shown_pill: Some("agent_cursor#2".to_owned()), ..entry.clone() };
        assert_eq!(popped.display_pill(), "agent_cursor#2");
        assert_eq!(popped.phone_record_id(), "agent_cursor#2");
    }

    #[test]
    fn the_queue_is_a_line() {
        let mut queue = Queue::new();
        assert!(queue.is_empty());
        assert_eq!(queue_line(&queue), "No question waiting");
        queue.enqueue(question("q1", "s1", "cli"));
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.head().unwrap().id, "q1");
        assert_eq!(queue_line(&queue), "1 waiting · Which pill?");
        queue.enqueue(question("q2", "s2", "cli"));
        assert_eq!(queue_line(&queue), "2 waiting · Which pill?");
    }

    #[test]
    fn slots_are_handed_out_per_pill() {
        let mut queue = Queue::new();
        queue.enqueue(question("q1", "s1", "cli"));
        queue.enqueue(question("q2", "s2", "cli"));
        queue.enqueue(question("q3", "s3", "cli"));
        assert_eq!(queue.entry("q1").unwrap().slot, 1);
        assert_eq!(queue.entry("q2").unwrap().slot, 2);
        assert_eq!(queue.entry("q3").unwrap().slot, 3);
        // another pill starts again at one
        queue.enqueue(question("q4", "s4", "cursor"));
        assert_eq!(queue.entry("q4").unwrap().slot, 1);
        // a freed slot is reused
        queue.remove("q2");
        queue.enqueue(question("q5", "s5", "cli"));
        assert_eq!(queue.entry("q5").unwrap().slot, 2);
        assert_eq!(lowest_free_slot(&[]), 1);
        assert_eq!(lowest_free_slot(&[1, 3]), 2);
        assert_eq!(lowest_free_slot(&[1, 2]), 3);
    }

    #[test]
    fn a_session_waits_on_one_question() {
        let mut queue = Queue::new();
        queue.enqueue(question("first", "s1", "cli"));
        queue.enqueue(question("other", "s2", "cli"));
        let older = question("newer", "s1", "cli");
        let result = queue.enqueue(older);
        // the newer took the older's place and slot, and the older came back
        match result {
            Enqueued::Accepted(Some(replaced)) => {
                assert_eq!(replaced.id, "first");
                assert_eq!(replaced.slot, 1);
            }
            other => panic!("expected the older question back, got {other:?}"),
        }
        assert_eq!(queue.len(), 2);
        assert!(!queue.contains("first"));
        let newer = queue.entry("newer").unwrap();
        assert_eq!(newer.id, "newer");
        assert_eq!(newer.slot, 1);
        // the other session's question is untouched
        assert!(queue.contains("other"));
    }

    #[test]
    fn the_queue_has_a_ceiling() {
        let mut queue = Queue::new();
        for index in 0..MAX_PENDING {
            queue.enqueue(question(&format!("q{index}"), &format!("s{index}"), "cli"));
        }
        assert_eq!(queue.len(), MAX_PENDING);
        assert!(queue.len() >= MAX_PENDING);
        // one more does not fit
        let result = queue.enqueue(question("extra", "sx", "cli"));
        assert_eq!(result, Enqueued::Full);
        assert_eq!(queue.len(), MAX_PENDING);
        assert!(!queue.contains("extra"));
        // a replacement from a session already waiting still fits at the ceiling
        let result = queue.enqueue(question("again", "s0", "cli"));
        match result {
            Enqueued::Accepted(Some(replaced)) => assert_eq!(replaced.id, "q0"),
            other => panic!("expected a replacement, got {other:?}"),
        }
        assert_eq!(queue.len(), MAX_PENDING);
    }

    #[test]
    fn reading_the_queue() {
        let mut queue = Queue::new();
        queue.enqueue(question("a1", "s1", "cli"));
        queue.enqueue(question("a2", "s2", "cli"));
        queue.enqueue(question("b1", "s3", "cursor"));
        assert!(queue.has_entries_for("cli"));
        assert!(queue.has_entries_for("cursor"));
        assert!(!queue.has_entries_for("codex"));
        assert_eq!(queue.first_for("cli").unwrap().id, "a1");
        assert_eq!(queue.for_pill("cli").len(), 2);
        assert_eq!(queue.for_pill("cursor").len(), 1);
        assert!(queue.for_pill("codex").is_empty());
        assert!(queue.entry("nothing").is_none());
        // removing what is not there is harmless
        assert!(queue.remove("nothing").is_none());
        // the removed one comes back with its slot
        let taken = queue.remove("a2").unwrap();
        assert_eq!(taken.slot, 2);
        assert_eq!(queue.len(), 2);
    }

    #[test]
    fn answers_that_arrived_too_early() {
        let mut queue = Queue::new();
        queue.enqueue(Queued { received: 1_000, ..question("old", "s1", "cli") });
        queue.enqueue(Queued { received: 5_000, ..question("new", "s1", "cli") });
        // an answer sent at 3 s is for the old one, not the new one
        let stale = queue.stale_for("s1", 3_000);
        assert_eq!(stale.len(), 1);
        assert_eq!(stale[0].id, "new");
        // an answer sent after both covers both
        assert!(queue.stale_for("s1", 6_000).is_empty());
        // another session's questions are not affected
        assert!(queue.stale_for("s9", 0).is_empty());
    }

    #[test]
    fn words_and_state() {
        let entry = question("q1", "s1", "cli");
        assert_eq!(question_line(&entry, "Codync"), "Codync · Which pill?");
        assert_eq!(question_line(&entry, ""), "cli · Which pill?");
        let mut queue = Queue::new();
        queue.enqueue(entry);
        let state = state(&queue);
        assert_eq!(state["count"], 1);
        assert_eq!(state["pill"], "cli");
        assert_eq!(state["record"], "cli");
        assert_eq!(state["slot"], 1);
        assert_eq!(state["full"], false);
        assert_eq!(summary(&queue).len(), 4);
        assert_eq!(summary(&queue)[2].1, "4");
        // an empty queue reads plainly
        assert_eq!(state(&Queue::new())["head"], Value::Null);
    }

    #[test]
    fn a_question_that_waited_too_long() {
        assert_eq!(TIMEOUT_MS, 120_000);
        let entry = question("q1", "s1", "cli");
        assert!(!is_stale(&entry, 1_000));
        assert!(!is_stale(&entry, 120_999));
        assert!(is_stale(&entry, 121_000));
        // an answer long after the question arrived still counts as stale
        assert!(is_stale(&entry, 999_999));
        let mut queue = Queue::new();
        queue.enqueue(entry);
        queue.enqueue(Queued { received: 200_000, ..question("q2", "s2", "cli") });
        let timed = timed_out(&queue, 130_000);
        assert_eq!(timed.len(), 1);
        assert_eq!(timed[0].id, "q1");
        assert_eq!(timed_out(&queue, 0).len(), 0);
        assert_eq!(time_left(&queue.entries[0], 1_000), TIMEOUT_MS);
        assert_eq!(time_left(&queue.entries[0], 40_000), 81_000);
        assert_eq!(time_left(&queue.entries[0], 999_999), 0);
    }
}
