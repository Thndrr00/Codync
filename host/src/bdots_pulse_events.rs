#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/GitHubPulse.swift`: telling what changed
//! between two polls of a profile — a PR whose checks failed or passed, a default branch that broke, a
//! review someone asked for — without ringing twice for the same thing.
//!
//! The commit id is what makes it right: a fresh push that already finished is worth an alert, while a
//! check still running is left for the next poll rather than announced twice. Only `botInsights` uses
//! this. `bdots_github` formats an alert once an event exists; this decides the events.

use serde_json::{Value, json};

/// The four events a poll can raise.
pub const EVENT_KINDS: [&str; 4] = ["ciFailed", "ciPassed", "mainFailed", "reviewRequested"];

/// The check states, worst first for a card.
pub const CI_STATES: [&str; 4] = ["failure", "pending", "success", "unknown"];

/// The plain words a CI state maps from.
pub const CI_RAW: [(&str, &str); 5] = [
    ("PENDING", "pending"),
    ("EXPECTED", "pending"),
    ("SUCCESS", "success"),
    ("ERROR", "failure"),
    ("FAILURE", "failure"),
];

/// The plain words a review decision maps from.
pub const REVIEW_RAW: [(&str, &str); 3] =
    [("APPROVED", "approved"), ("CHANGES_REQUESTED", "changesRequested"), ("REVIEW_REQUIRED", "pending")];

/// How long a poll stays good before it must be fetched again (milliseconds).
pub const STALE_AFTER_MS: u64 = 60_000;

/// One pull request as a poll saw it.
#[derive(Clone, Debug, PartialEq)]
pub struct Pulse {
    /// "owner/repo#num".
    pub id: String,
    pub repo: String,
    /// "failure", "pending", "success" or "unknown".
    pub ci: String,
    /// "approved", "changesRequested", "pending" or "unknown".
    pub review: String,
    /// The commit the checks ran on, when the poll fetched it.
    pub head_sha: Option<String>,
}

/// One default branch as a poll saw it.
#[derive(Clone, Debug, PartialEq)]
pub struct RepoCi {
    pub repo: String,
    pub ci: String,
    pub head_sha: Option<String>,
}

/// Everything one poll found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub mine: Vec<Pulse>,
    pub to_review: Vec<Pulse>,
    pub main: Vec<RepoCi>,
}

/// One thing worth telling the person about.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    CiFailed(String),
    CiPassed(String),
    MainFailed(String),
    ReviewRequested(String),
}

impl Event {
    /// The word the alert uses.
    pub fn kind(&self) -> &'static str {
        match self {
            Event::CiFailed(_) => "ciFailed",
            Event::CiPassed(_) => "ciPassed",
            Event::MainFailed(_) => "mainFailed",
            Event::ReviewRequested(_) => "reviewRequested",
        }
    }

    /// What the event points at: a PR's id, or a repo's name.
    pub fn subject(&self) -> &str {
        match self {
            Event::CiFailed(id) | Event::CiPassed(id) | Event::ReviewRequested(id) => id,
            Event::MainFailed(repo) => repo,
        }
    }
}

/// A GitHub check state from the word the API sends.
pub fn ci_state(raw: Option<&str>) -> &'static str {
    let Some(raw) = raw else {
        return "unknown";
    };
    let folded = raw.to_uppercase();
    CI_RAW.iter().find(|(known, _)| *known == folded).map_or("unknown", |(_, state)| *state)
}

/// A review decision from the word the API sends.
pub fn review_state(raw: Option<&str>) -> &'static str {
    let Some(raw) = raw else {
        return "unknown";
    };
    let folded = raw.to_uppercase();
    REVIEW_RAW.iter().find(|(known, _)| *known == folded).map_or("unknown", |(_, state)| *state)
}

/// Whether a snapshot has anything still running (which is what calls for a quicker poll).
pub fn has_pending(snapshot: &Snapshot) -> bool {
    snapshot.mine.iter().any(|pr| pr.ci == "pending") || snapshot.main.iter().any(|repo| repo.ci == "pending")
}

/// Whether a poll is too old to trust.
pub fn is_stale(fetched_at: Option<u64>, now: u64) -> bool {
    fetched_at.is_none_or(|at| now.saturating_sub(at) > STALE_AFTER_MS)
}

/// The events between two polls. Nothing at all on a first poll: nobody wants alerts for state that was
/// already there when the app opened.
pub fn events(old: Option<&Snapshot>, new: &Snapshot) -> Vec<Event> {
    let Some(old) = old else {
        return Vec::new();
    };
    let mut raised = Vec::new();
    for pr in &new.mine {
        match old.mine.iter().find(|prev| prev.id == pr.id) {
            // The same commit: only a real change is news.
            Some(prev) if prev.head_sha == pr.head_sha => {
                if pr.ci == "failure" && prev.ci != "failure" {
                    raised.push(Event::CiFailed(pr.id.clone()));
                } else if pr.ci == "success" && prev.ci == "pending" {
                    raised.push(Event::CiPassed(pr.id.clone()));
                }
            }
            // A new PR or a new push: announce it only if the checks already finished, since a
            // running one is caught by the same-commit rule on the next poll.
            _ => {
                if pr.ci == "success" {
                    raised.push(Event::CiPassed(pr.id.clone()));
                } else if pr.ci == "failure" {
                    raised.push(Event::CiFailed(pr.id.clone()));
                }
            }
        }
    }
    for repo in &new.main {
        match old.main.iter().find(|prev| prev.repo == repo.repo) {
            // A broken default branch is news; a fixed one is not.
            Some(prev) if prev.head_sha == repo.head_sha => {
                if repo.ci == "failure" && prev.ci != "failure" {
                    raised.push(Event::MainFailed(repo.repo.clone()));
                }
            }
            _ => {
                if repo.ci == "failure" {
                    raised.push(Event::MainFailed(repo.repo.clone()));
                }
            }
        }
    }
    for pr in &new.to_review {
        if !old.to_review.iter().any(|prev| prev.id == pr.id) {
            raised.push(Event::ReviewRequested(pr.id.clone()));
        }
    }
    raised
}

/// How an event reads: "CI failed · owner/repo#12".
pub fn event_line(event: &Event) -> String {
    let word = match event {
        Event::CiFailed(_) => "CI failed",
        Event::CiPassed(_) => "CI passed",
        Event::MainFailed(_) => "Default branch failed",
        Event::ReviewRequested(_) => "Review requested",
    };
    format!("{word} · {}", event.subject())
}

/// The event as the alert helper in `bdots_github` reads it.
pub fn event_value(event: &Event) -> Value {
    match event {
        Event::CiFailed(id) | Event::CiPassed(id) => json!({ "kind": event.kind(), "prId": id }),
        Event::ReviewRequested(id) => json!({ "kind": "reviewRequested", "prId": id }),
        Event::MainFailed(repo) => json!({ "kind": "mainFailed", "repo": repo }),
    }
}

/// The first event worth an alert, as `bdots_github::github_alert` would read it.
pub fn first_alert(raised: &[Event]) -> Value {
    let values: Vec<Value> = raised.iter().map(event_value).collect();
    crate::bdots_github::github_alert(&values)
}

/// How a check state reads.
pub fn ci_label(state: &str) -> &'static str {
    match state {
        "failure" => "failed",
        "pending" => "running",
        "success" => "passed",
        _ => "not run",
    }
}

/// The line a card shows: how many PRs and repos a poll found, and whether anything runs.
pub fn pulse_line(snapshot: &Snapshot) -> String {
    let running = if has_pending(snapshot) { " · checks running" } else { "" };
    format!(
        "{} mine · {} to review · {} branches{running}",
        snapshot.mine.len(),
        snapshot.to_review.len(),
        snapshot.main.len()
    )
}

/// Summary rows for the card.
pub fn summary(snapshot: &Snapshot, raised: usize) -> Vec<(&'static str, String)> {
    vec![
        ("mine", crate::bdots_desk::compact_count(snapshot.mine.len() as u64)),
        ("review", crate::bdots_desk::compact_count(snapshot.to_review.len() as u64)),
        ("events", raised.to_string()),
        ("poll", format!("{} s", STALE_AFTER_MS / 1_000)),
    ]
}

/// The state the card reads.
pub fn state(snapshot: &Snapshot, old: Option<&Snapshot>, fetched_at: Option<u64>, now: u64) -> Value {
    let raised = events(old, snapshot);
    json!({
        "mine": snapshot.mine.len(),
        "review": snapshot.to_review.len(),
        "branches": snapshot.main.len(),
        "pending": has_pending(snapshot),
        "stale": is_stale(fetched_at, now),
        "events": raised.iter().map(|event| json!({ "kind": event.kind(), "subject": event.subject() })).collect::<Vec<Value>>(),
        "alert": first_alert(&raised),
        "line": pulse_line(snapshot),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pr(id: &str, ci: &str, sha: &str) -> Pulse {
        Pulse {
            id: id.to_owned(),
            repo: id.split('#').next().unwrap_or("").to_owned(),
            ci: ci.to_owned(),
            review: "unknown".to_owned(),
            head_sha: Some(sha.to_owned()),
        }
    }

    fn repo(name: &str, ci: &str, sha: &str) -> RepoCi {
        RepoCi { repo: name.to_owned(), ci: ci.to_owned(), head_sha: Some(sha.to_owned()) }
    }

    fn review(id: &str) -> Pulse {
        Pulse {
            id: id.to_owned(),
            repo: id.split('#').next().unwrap_or("").to_owned(),
            ci: "unknown".to_owned(),
            review: "pending".to_owned(),
            head_sha: None,
        }
    }

    #[test]
    fn constants() {
        assert_eq!(EVENT_KINDS.len(), 4);
        assert_eq!(CI_STATES.len(), 4);
        assert_eq!(CI_RAW.len(), 5);
        assert_eq!(REVIEW_RAW.len(), 3);
        assert_eq!(STALE_AFTER_MS, 60_000);
        assert_eq!(Event::CiFailed("x".to_owned()).kind(), "ciFailed");
        assert_eq!(Event::ReviewRequested("x".to_owned()).kind(), "reviewRequested");
        assert_eq!(Event::MainFailed("o/r".to_owned()).subject(), "o/r");
    }

    #[test]
    fn reading_the_api_words() {
        assert_eq!(ci_state(Some("SUCCESS")), "success");
        assert_eq!(ci_state(Some("failure")), "failure");
        assert_eq!(ci_state(Some("ERROR")), "failure");
        assert_eq!(ci_state(Some("EXPECTED")), "pending");
        assert_eq!(ci_state(Some("")), "unknown");
        assert_eq!(ci_state(None), "unknown");
        assert_eq!(review_state(Some("APPROVED")), "approved");
        assert_eq!(review_state(Some("CHANGES_REQUESTED")), "changesRequested");
        assert_eq!(review_state(Some("REVIEW_REQUIRED")), "pending");
        assert_eq!(review_state(None), "unknown");
    }

    #[test]
    fn a_first_poll_raises_nothing() {
        let new = Snapshot {
            mine: vec![pr("o/r#1", "failure", "a")],
            to_review: vec![review("o/r#2")],
            main: vec![repo("o/r", "failure", "a")],
        };
        assert!(events(None, &new).is_empty());
    }

    #[test]
    fn the_same_commit_only_reports_changes() {
        let old = Snapshot { mine: vec![pr("o/r#1", "pending", "a")], ..Default::default() };
        // pending to success is news
        let new = Snapshot { mine: vec![pr("o/r#1", "success", "a")], ..Default::default() };
        assert_eq!(events(Some(&old), &new), [Event::CiPassed("o/r#1".to_owned())]);
        // success to success is not
        assert!(events(Some(&new), &new).is_empty());
        // anything to failure is news, once
        let broke = Snapshot { mine: vec![pr("o/r#1", "failure", "a")], ..Default::default() };
        assert_eq!(events(Some(&new), &broke), [Event::CiFailed("o/r#1".to_owned())]);
        assert!(events(Some(&broke), &broke).is_empty());
        // pending appearing is not news
        let again = Snapshot { mine: vec![pr("o/r#1", "pending", "a")], ..Default::default() };
        assert!(events(Some(&new), &again).is_empty());
    }

    #[test]
    fn a_new_push_is_announced_only_if_it_already_finished() {
        let old = Snapshot { mine: vec![pr("o/r#1", "success", "a")], ..Default::default() };
        // a new commit that already passed
        let new = Snapshot { mine: vec![pr("o/r#1", "success", "b")], ..Default::default() };
        assert_eq!(events(Some(&old), &new), [Event::CiPassed("o/r#1".to_owned())]);
        // a new commit that failed
        let failed = Snapshot { mine: vec![pr("o/r#1", "failure", "c")], ..Default::default() };
        assert_eq!(events(Some(&old), &failed), [Event::CiFailed("o/r#1".to_owned())]);
        // a new commit still running waits for the next poll
        let running = Snapshot { mine: vec![pr("o/r#1", "pending", "d")], ..Default::default() };
        assert!(events(Some(&old), &running).is_empty());
        // and that next poll catches it
        let done = Snapshot { mine: vec![pr("o/r#1", "success", "d")], ..Default::default() };
        assert_eq!(events(Some(&running), &done), [Event::CiPassed("o/r#1".to_owned())]);
    }

    #[test]
    fn a_brand_new_pr_reports_a_finished_check() {
        let old = Snapshot::default();
        let new = Snapshot { mine: vec![pr("o/r#9", "failure", "a")], ..Default::default() };
        assert_eq!(events(Some(&old), &new), [Event::CiFailed("o/r#9".to_owned())]);
    }

    #[test]
    fn the_default_branch_never_celebrates() {
        let old = Snapshot { main: vec![repo("o/r", "success", "a")], ..Default::default() };
        // a new commit that passed raises nothing
        let green = Snapshot { main: vec![repo("o/r", "success", "b")], ..Default::default() };
        assert!(events(Some(&old), &green).is_empty());
        // a broken branch is news
        let broke = Snapshot { main: vec![repo("o/r", "failure", "b")], ..Default::default() };
        assert_eq!(events(Some(&old), &broke), [Event::MainFailed("o/r".to_owned())]);
        // the same failure is not repeated
        assert!(events(Some(&broke), &broke).is_empty());
        // and a branch fixed then broken again is news once more
        let fixed = Snapshot { main: vec![repo("o/r", "success", "b")], ..Default::default() };
        assert_eq!(events(Some(&fixed), &broke), [Event::MainFailed("o/r".to_owned())]);
    }

    #[test]
    fn a_review_asked_only_counts_once() {
        let old = Snapshot::default();
        let new = Snapshot { to_review: vec![review("o/r#3")], ..Default::default() };
        assert_eq!(events(Some(&old), &new), [Event::ReviewRequested("o/r#3".to_owned())]);
        // a second poll with the same request says nothing
        assert!(events(Some(&new), &new).is_empty());
        // a second request is news
        let two = Snapshot { to_review: vec![review("o/r#3"), review("o/r#4")], ..Default::default() };
        assert_eq!(events(Some(&new), &two), [Event::ReviewRequested("o/r#4".to_owned())]);
    }

    #[test]
    fn pending_and_staleness() {
        let mut snapshot = Snapshot { mine: vec![pr("o/r#1", "success", "a")], ..Default::default() };
        assert!(!has_pending(&snapshot));
        snapshot.main = vec![repo("o/r", "pending", "a")];
        assert!(has_pending(&snapshot));
        // staleness
        assert!(is_stale(None, 0));
        assert!(!is_stale(Some(1_000), 1_000));
        assert!(!is_stale(Some(1_000), 61_000));
        assert!(is_stale(Some(1_000), 61_001));
    }

    #[test]
    fn words_and_state() {
        assert_eq!(ci_label("failure"), "failed");
        assert_eq!(ci_label("pending"), "running");
        assert_eq!(ci_label("success"), "passed");
        assert_eq!(ci_label("nothing"), "not run");
        let snapshot = Snapshot {
            mine: vec![pr("o/r#1", "pending", "a")],
            to_review: vec![review("o/r#2")],
            main: vec![repo("o/r", "success", "a")],
        };
        assert_eq!(pulse_line(&snapshot), "1 mine · 1 to review · 1 branches · checks running");
        let old = Snapshot { mine: vec![pr("o/r#1", "failure", "a")], ..Default::default() };
        let state = state(&snapshot, Some(&old), Some(0), 30_000);
        assert_eq!(state["mine"], 1);
        assert_eq!(state["pending"], true);
        assert_eq!(state["stale"], false);
        assert_eq!(state["events"].as_array().unwrap().len(), 2);
        // the alert helper leans on bdots_github and picks the failure first
        assert_eq!(state["alert"]["kind"], "ciFailed");
        assert_eq!(summary(&snapshot, 2).len(), 4);
        assert_eq!(event_line(&Event::MainFailed("o/r".to_owned())), "Default branch failed · o/r");
    }
}
