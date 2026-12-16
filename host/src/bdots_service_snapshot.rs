#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `CoucouKit/ServiceSnapshot.swift` and `Phone/ServiceViews.swift`: what
//! the phone shows for one service — its state dot, why it has that colour, and the latest items the Mac
//! fetched.
//!
//! Three rules matter. The Mac builds the snapshot from the pollers it already runs and writes it only when
//! something other than the date changed, so a poll that finds the same thing writes nothing at all. And a
//! service that is not connected on the Mac says so rather than showing an empty card. Only `botInsights`
//! uses this.

use serde_json::{Value, json};

/// The services the phone shows, in this order.
pub const PHONE_SERVICES: [&str; 7] = [
    "integration_github",
    "integration_stripe",
    "integration_vercel",
    "integration_resend",
    "integration_calcom",
    "integration_n8n",
    "integration_notion",
];

/// The record type the snapshot is written as.
pub const RECORD_TYPE: &str = "Service";

/// The prefix a snapshot's record name carries.
pub const RECORD_PREFIX: &str = "service-";

/// What a service with no snapshot says.
pub const NOT_CONNECTED: &str = "Not connected on your Mac";

/// The five tones a service reads with, in the order the phone lists them.
pub const TONES: [&str; 5] = ["ok", "warning", "error", "info", "idle"];

/// One item of a section.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub title: String,
    pub detail: String,
    pub tone: String,
    /// The link it opens, when it has one.
    pub url: Option<String>,
}

/// One section of the snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: String,
    pub items: Vec<Item>,
}

/// What the phone shows for one service.
#[derive(Clone, Debug, PartialEq)]
pub struct Snapshot {
    pub pill_id: String,
    pub tone: String,
    /// One line under the name ("Balance 1 240,00 EUR", "2 pull requests").
    pub headline: String,
    /// Why the dot has its colour ("CI failing on coucou · main").
    pub reason: String,
    pub sections: Vec<Section>,
    /// When the Mac wrote it (milliseconds).
    pub updated_at: u64,
}

impl Snapshot {
    /// A snapshot with no sections yet.
    pub fn new(pill_id: &str, tone: &str, headline: &str, reason: &str, updated_at: u64) -> Self {
        Snapshot {
            pill_id: pill_id.to_owned(),
            tone: tone.to_owned(),
            headline: headline.to_owned(),
            reason: reason.to_owned(),
            sections: Vec::new(),
            updated_at,
        }
    }
}

/// Whether a tone is one the phone knows.
pub fn is_tone(tone: &str) -> bool {
    TONES.contains(&tone)
}

/// The name of the record that carries a service's snapshot.
pub fn record_name(pill_id: &str) -> String {
    format!("{RECORD_PREFIX}{pill_id}")
}

/// The pill a record name names.
pub fn pill_of(record: &str) -> Option<&str> {
    record.strip_prefix(RECORD_PREFIX)
}

/// Whether a pill is one of the services the phone shows.
pub fn is_phone_service(pill_id: &str) -> bool {
    PHONE_SERVICES.contains(&pill_id)
}

/// Whether a pill is an agent session rather than a service or an AI provider.
pub fn is_session(pill_id: &str) -> bool {
    !pill_id.starts_with("integration_") && !pill_id.starts_with("ai_")
}

/// Whether two snapshots say the same thing, apart from when they were written: then there is nothing to
/// write again.
pub fn same_content(left: &Snapshot, right: &Snapshot) -> bool {
    left.pill_id == right.pill_id
        && left.tone == right.tone
        && left.headline == right.headline
        && left.reason == right.reason
        && left.sections == right.sections
}

/// The snapshots the Mac must write: those whose content changed, in the order they came.
pub fn changed<'a>(previous: &[Snapshot], fresh: &'a [Snapshot]) -> Vec<&'a Snapshot> {
    fresh
        .iter()
        .filter(|next| {
            previous.iter().find(|old| old.pill_id == next.pill_id).is_none_or(|old| !same_content(old, next))
        })
        .collect()
}

/// The records the Mac must delete: the services that had a snapshot and no longer do.
pub fn deletions(previous: &[Snapshot], fresh: &[Snapshot]) -> Vec<String> {
    previous
        .iter()
        .filter(|old| !fresh.iter().any(|next| next.pill_id == old.pill_id))
        .map(|old| record_name(&old.pill_id))
        .collect()
}

/// The line a row shows: the headline, or that the service is not connected.
pub fn row_line(snapshot: Option<&Snapshot>) -> String {
    match snapshot {
        None => NOT_CONNECTED.to_owned(),
        Some(snapshot) if snapshot.headline.is_empty() => snapshot.reason.clone(),
        Some(snapshot) => snapshot.headline.clone(),
    }
}

/// The rows the list shows, in the phone's order, each with its snapshot when it has one.
pub fn rows(snapshots: &[Snapshot]) -> Vec<(&'static str, Option<&Snapshot>)> {
    PHONE_SERVICES.iter().map(|pill| (*pill, snapshots.iter().find(|snapshot| snapshot.pill_id == *pill))).collect()
}

/// How many of the phone's services are connected.
pub fn connected(snapshots: &[Snapshot]) -> usize {
    PHONE_SERVICES.iter().filter(|pill| snapshots.iter().any(|snapshot| snapshot.pill_id == **pill)).count()
}

/// The line a card shows: how many services are connected and when the last was read.
pub fn snapshot_line(snapshots: &[Snapshot]) -> String {
    let newest = snapshots.iter().map(|snapshot| snapshot.updated_at).max().unwrap_or(0);
    format!("{} of {} connected · read {newest}", connected(snapshots), PHONE_SERVICES.len())
}

/// Summary rows for the card.
pub fn summary(snapshots: &[Snapshot]) -> Vec<(&'static str, String)> {
    let warnings = snapshots.iter().filter(|snapshot| snapshot.tone == "warning" || snapshot.tone == "error").count();
    vec![
        ("connected", format!("{}/{}", connected(snapshots), PHONE_SERVICES.len())),
        ("warnings", warnings.to_string()),
        ("sections", snapshots.iter().map(|snapshot| snapshot.sections.len()).sum::<usize>().to_string()),
        ("services", PHONE_SERVICES.len().to_string()),
    ]
}

/// The state the card reads.
pub fn state(snapshots: &[Snapshot]) -> Value {
    json!({
        "connected": connected(snapshots),
        "services": PHONE_SERVICES.len(),
        "warnings": snapshots.iter().filter(|snapshot| snapshot.tone == "warning" || snapshot.tone == "error").count(),
        "rows": rows(snapshots).iter().map(|(pill, snapshot)| json!({
            "pill": pill,
            "connected": snapshot.is_some(),
            "tone": snapshot.map(|snapshot| snapshot.tone.clone()),
            "line": row_line(*snapshot),
        })).collect::<Vec<Value>>(),
        "line": snapshot_line(snapshots),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(pill: &str, tone: &str, headline: &str, updated: u64) -> Snapshot {
        Snapshot::new(pill, tone, headline, "because", updated)
    }

    #[test]
    fn constants() {
        assert_eq!(PHONE_SERVICES.len(), 7);
        assert_eq!(RECORD_TYPE, "Service");
        assert_eq!(RECORD_PREFIX, "service-");
        assert!(NOT_CONNECTED.contains("Not connected"));
        assert_eq!(TONES.len(), 5);
    }

    #[test]
    fn the_record_names() {
        assert_eq!(record_name("integration_github"), "service-integration_github");
        assert_eq!(pill_of("service-integration_github"), Some("integration_github"));
        assert_eq!(pill_of("detail-integration_github"), None);
        // a round trip keeps the id
        assert_eq!(pill_of(&record_name("integration_stripe")), Some("integration_stripe"));
    }

    #[test]
    fn what_the_phone_shows() {
        assert!(is_phone_service("integration_github"));
        assert!(is_phone_service("integration_notion"));
        assert!(!is_phone_service("integration_slack"));
        assert!(!is_phone_service("agent_codex"));
        // a session is neither a service nor an AI provider
        assert!(is_session("agent_codex"));
        assert!(is_session("integration_claude"));
        assert!(!is_session("integration_github"));
        assert!(!is_session("ai_google"));
        assert!(is_tone("warning"));
        assert!(!is_tone("nope"));
    }

    #[test]
    fn the_same_thing_writes_nothing() {
        let first = snapshot("integration_github", "ok", "2 pull requests", 1_000);
        // a newer read of the same content is not a reason to write
        let again = Snapshot { updated_at: 5_000, ..first.clone() };
        assert!(same_content(&first, &again));
        // any real change is
        let changed_tone = Snapshot { tone: "warning".to_owned(), ..again.clone() };
        assert!(!same_content(&first, &changed_tone));
        let changed_headline = Snapshot { headline: "3 pull requests".to_owned(), ..again.clone() };
        assert!(!same_content(&first, &changed_headline));
        let changed_reason = Snapshot { reason: "CI failing".to_owned(), ..again.clone() };
        assert!(!same_content(&first, &changed_reason));
        // a section changing counts too
        let with_section =
            Snapshot { sections: vec![Section { title: "PRs".to_owned(), items: vec![] }], ..again.clone() };
        assert!(!same_content(&first, &with_section));
    }

    #[test]
    fn only_the_changed_snapshots_are_written() {
        let previous = vec![
            snapshot("integration_github", "ok", "2 pull requests", 1_000),
            snapshot("integration_stripe", "ok", "Balance 10 EUR", 1_000),
        ];
        let fresh = vec![
            // same content, newer date: not written
            snapshot("integration_github", "ok", "2 pull requests", 9_000),
            // changed: written
            snapshot("integration_stripe", "warning", "Balance 0 EUR", 9_000),
            // new: written
            snapshot("integration_vercel", "ok", "3 deployments", 9_000),
        ];
        let writes = changed(&previous, &fresh);
        assert_eq!(writes.len(), 2);
        assert_eq!(writes[0].pill_id, "integration_stripe");
        assert_eq!(writes[1].pill_id, "integration_vercel");
        // and what disappeared is deleted
        let previous = vec![snapshot("integration_notion", "ok", "5 pages", 1_000)];
        assert_eq!(deletions(&previous, &fresh), ["service-integration_notion"]);
        assert!(deletions(&fresh, &fresh).is_empty());
    }

    #[test]
    fn the_rows_in_the_phones_order() {
        let snapshots = vec![
            // given in another order on purpose
            snapshot("integration_stripe", "ok", "Balance 10 EUR", 2_000),
            snapshot("integration_github", "ok", "2 pull requests", 3_000),
        ];
        let rows = rows(&snapshots);
        assert_eq!(rows.len(), 7);
        // the order is the phone's, not the input's
        assert_eq!(rows[0].0, "integration_github");
        assert_eq!(rows[0].1.unwrap().headline, "2 pull requests");
        assert_eq!(rows[1].0, "integration_stripe");
        // a service with no snapshot shows as not connected
        assert_eq!(rows[2].0, "integration_vercel");
        assert!(rows[2].1.is_none());
        assert_eq!(connected(&snapshots), 2);
    }

    #[test]
    fn words_and_state() {
        assert_eq!(row_line(None), NOT_CONNECTED);
        // no headline: the reason says it
        let silent = Snapshot::new("integration_n8n", "idle", "", "quiet since Monday", 1_000);
        assert_eq!(row_line(Some(&silent)), "quiet since Monday");
        let snapshots = vec![
            snapshot("integration_github", "error", "CI failing", 500),
            snapshot("integration_stripe", "ok", "Balance 10 EUR", 900),
        ];
        assert_eq!(snapshot_line(&snapshots), "2 of 7 connected · read 900");
        let state = state(&snapshots);
        assert_eq!(state["connected"], 2);
        assert_eq!(state["services"], 7);
        assert_eq!(state["warnings"], 1);
        assert_eq!(state["rows"].as_array().unwrap().len(), 7);
        assert_eq!(state["rows"][0]["connected"], true);
        assert_eq!(state["rows"][2]["connected"], false);
        assert_eq!(summary(&snapshots).len(), 4);
        assert_eq!(summary(&snapshots)[1].1, "1");
    }
}
