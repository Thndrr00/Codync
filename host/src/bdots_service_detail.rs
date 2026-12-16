#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `CoucouKit/ServiceDetail.swift` and `Phone/ServiceStatus.swift`: a
//! service seen up close on the phone — figures, lists, and the actions it offers on each item.
//!
//! Two rules matter. An action that cannot be undone asks first, and says what it will do; and an action is
//! only run when the phone asked for one the Mac itself offered on that very item, so a forged action never
//! runs. No key ever leaves the Mac. Only `botInsights` uses this.

use serde_json::{Value, json};

/// How long a finished action stays on the screen as a banner (milliseconds).
pub const RESULT_BANNER_MS: u64 = 10 * 60_000;

/// The five tones a service reads with.
pub const TONES: [&str; 5] = ["ok", "warning", "error", "info", "idle"];

/// What each tone says in a word.
pub const TONE_LABELS: [(&str, &str); 5] = [
    ("ok", "all good"),
    ("warning", "needs a look"),
    ("error", "something failed"),
    ("info", "news"),
    ("idle", "quiet"),
];

/// The colour each tone dots.
pub const TONE_COLOURS: [(&str, &str); 5] =
    [("ok", "green"), ("warning", "orange"), ("error", "red"), ("info", "blue"), ("idle", "secondary")];

/// The face the mascot makes for each tone.
pub const TONE_FACES: [(&str, &str); 5] =
    [("ok", "finished"), ("warning", "question"), ("error", "error"), ("info", "idle"), ("idle", "idle")];

/// The record kinds the phone and the Mac exchange.
pub const RECORD_TYPE: &str = "ServiceDetail";
pub const REQUEST_TYPE: &str = "ServiceAction";

/// The kind of record that asks the Mac to read the service again.
pub const REFRESH_KIND: &str = "refresh";

/// The prefix a detail record's name carries.
pub const RECORD_PREFIX: &str = "detail-";

/// One thing the Mac can do on an item.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    /// "vercel.redeploy", "github.merge"…
    pub kind: String,
    pub title: String,
    pub symbol: String,
    /// The thing it acts on (a deployment id, "owner/repo#12"…).
    pub target: String,
    pub destructive: bool,
    /// Asked before doing it, when it cannot be undone.
    pub confirm: Option<String>,
}

impl Action {
    /// An action that can be undone.
    pub fn plain(kind: &str, target: &str) -> Self {
        Action {
            kind: kind.to_owned(),
            title: kind.to_owned(),
            symbol: "arrow.clockwise".to_owned(),
            target: target.to_owned(),
            destructive: false,
            confirm: None,
        }
    }

    /// Whether it asks before doing it.
    pub fn asks(&self) -> bool {
        self.confirm.is_some()
    }
}

/// One item of a section.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub title: String,
    pub subtitle: String,
    pub tone: String,
    /// A short tag on the right ("Production", "Draft"…).
    pub badge: Option<String>,
    pub actions: Vec<Action>,
}

/// One section of the detail.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: String,
    pub items: Vec<Item>,
    pub footer: Option<String>,
}

/// How a tone reads.
pub fn tone_label(tone: &str) -> &'static str {
    TONE_LABELS.iter().find(|(known, _)| *known == tone).map_or("quiet", |(_, label)| *label)
}

/// The colour a tone dots.
pub fn tone_colour(tone: &str) -> &'static str {
    TONE_COLOURS.iter().find(|(known, _)| *known == tone).map_or("secondary", |(_, colour)| *colour)
}

/// The face the mascot makes for a tone.
pub fn tone_face(tone: &str) -> &'static str {
    TONE_FACES.iter().find(|(known, _)| *known == tone).map_or("idle", |(_, face)| *face)
}

/// Whether a tone is one the phone knows.
pub fn is_tone(tone: &str) -> bool {
    TONES.contains(&tone)
}

/// The name of the record that carries a service's detail.
pub fn record_name(pill_id: &str) -> String {
    format!("{RECORD_PREFIX}{pill_id}")
}

/// The pill a record name names.
pub fn pill_of(record: &str) -> Option<&str> {
    record.strip_prefix(RECORD_PREFIX)
}

/// Whether a found action is one the Mac offered on that item: the phone may only ask for those.
pub fn is_offered(offered: &[Action], asked: &Action) -> bool {
    offered.iter().any(|action| action.kind == asked.kind && action.target == asked.target)
}

/// The action a phone asked for, when the Mac offered it on that item.
pub fn accepted<'a>(offered: &'a [Action], asked: &Action) -> Option<&'a Action> {
    offered.iter().find(|action| action.kind == asked.kind && action.target == asked.target)
}

/// Whether a switch has to ask before running: the action said so, or it cannot be undone.
pub fn needs_confirm(action: &Action) -> bool {
    action.destructive || action.asks()
}

/// The question a confirmation shows: the action's own words, else one built from its title.
pub fn confirm_text(action: &Action) -> Option<String> {
    if !needs_confirm(action) {
        return None;
    }
    Some(action.confirm.clone().unwrap_or_else(|| format!("{} cannot be undone. Do it?", action.title)))
}

/// Whether a finished action still shows as a banner.
pub fn shows_result(completed_at: u64, now: u64) -> bool {
    now.saturating_sub(completed_at) < RESULT_BANNER_MS
}

/// How a result reads: "ok · Merged".
pub fn result_line(ok: bool, title: &str) -> String {
    format!("{} · {title}", if ok { "ok" } else { "failed" })
}

/// How a finished action reads after it has faded: nothing, so the card stays quiet.
pub fn faded_result(completed_at: u64, now: u64) -> Option<String> {
    if shows_result(completed_at, now) { None } else { Some("finished".to_owned()) }
}

/// The line a card shows: the tone, and whether an error explains it.
pub fn detail_line(tone: &str, error: Option<&str>) -> String {
    match error {
        Some(error) => format!("{} · {error}", tone_label(tone)),
        None => tone_label(tone).to_owned(),
    }
}

/// Summary rows for the card.
pub fn summary(sections: &[Section], tone: &str) -> Vec<(&'static str, String)> {
    let items: usize = sections.iter().map(|section| section.items.len()).sum();
    let actions: usize = sections.iter().flat_map(|section| section.items.iter()).map(|item| item.actions.len()).sum();
    vec![
        ("tone", tone_label(tone).to_owned()),
        ("sections", sections.len().to_string()),
        ("items", items.to_string()),
        ("actions", actions.to_string()),
    ]
}

/// The state the card reads.
pub fn state(sections: &[Section], tone: &str, error: Option<&str>, completed_at: Option<u64>, now: u64) -> Value {
    let pending_confirms = sections
        .iter()
        .flat_map(|section| section.items.iter())
        .flat_map(|item| item.actions.iter())
        .filter(|action| needs_confirm(action))
        .count();
    json!({
        "tone": tone,
        "label": tone_label(tone),
        "colour": tone_colour(tone),
        "face": tone_face(tone),
        "known": is_tone(tone),
        "sections": sections.len(),
        "error": error,
        "confirmFirst": pending_confirms,
        "result": completed_at.map(|at| shows_result(at, now)),
        "line": detail_line(tone, error),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn destructive() -> Action {
        Action {
            kind: "github.merge".to_owned(),
            title: "Merge".to_owned(),
            symbol: "arrow.triangle.merge".to_owned(),
            target: "o/r#12".to_owned(),
            destructive: true,
            confirm: Some("This merges the pull request.".to_owned()),
        }
    }

    fn item(actions: Vec<Action>) -> Item {
        Item { title: "Deploy".to_owned(), subtitle: "main".to_owned(), tone: "ok".to_owned(), badge: None, actions }
    }

    #[test]
    fn constants() {
        assert_eq!(RESULT_BANNER_MS, 600_000);
        assert_eq!(TONES.len(), 5);
        assert_eq!(TONE_LABELS.len(), 5);
        assert_eq!(RECORD_TYPE, "ServiceDetail");
        assert_eq!(REQUEST_TYPE, "ServiceAction");
        assert_eq!(REFRESH_KIND, "refresh");
        assert_eq!(RECORD_PREFIX, "detail-");
    }

    #[test]
    fn the_five_tones() {
        assert_eq!(tone_label("ok"), "all good");
        assert_eq!(tone_label("warning"), "needs a look");
        assert_eq!(tone_label("error"), "something failed");
        assert_eq!(tone_label("info"), "news");
        assert_eq!(tone_label("idle"), "quiet");
        assert_eq!(tone_colour("error"), "red");
        assert_eq!(tone_face("ok"), "finished");
        assert_eq!(tone_face("warning"), "question");
        // an unknown tone is quiet, not a crash
        assert_eq!(tone_label("nope"), "quiet");
        assert_eq!(tone_colour("nope"), "secondary");
        assert_eq!(tone_face("nope"), "idle");
        assert!(is_tone("info"));
        assert!(!is_tone("nope"));
    }

    #[test]
    fn the_record_names() {
        assert_eq!(record_name("integration_vercel"), "detail-integration_vercel");
        assert_eq!(pill_of("detail-integration_vercel"), Some("integration_vercel"));
        assert_eq!(pill_of("something-else"), None);
        // a round trip keeps the id
        assert_eq!(pill_of(&record_name("agent_codex")), Some("agent_codex"));
    }

    #[test]
    fn only_an_offered_action_may_run() {
        let offered = vec![Action::plain("vercel.redeploy", "dep_1"), destructive()];
        // exactly what the Mac offered
        assert!(is_offered(&offered, &Action::plain("vercel.redeploy", "dep_1")));
        // the right kind on another target is not offered
        assert!(!is_offered(&offered, &Action::plain("vercel.redeploy", "dep_2")));
        // another kind on the same target is not offered either
        assert!(!is_offered(&offered, &Action::plain("vercel.delete", "dep_1")));
        // nothing offered, nothing runs
        assert!(!is_offered(&[], &Action::plain("x", "y")));
        // and the accepted one is the Mac's own, not the phone's copy
        let asked = Action { destructive: false, ..destructive() };
        let accepted = accepted(&offered, &asked).unwrap();
        assert!(accepted.destructive);
    }

    #[test]
    fn a_destructive_action_asks_first() {
        let merge = destructive();
        assert!(needs_confirm(&merge));
        assert_eq!(confirm_text(&merge).as_deref(), Some("This merges the pull request."));
        // an action that said it cannot be undone, with no words of its own
        let bare = Action { confirm: None, destructive: true, ..merge.clone() };
        assert_eq!(confirm_text(&bare).as_deref(), Some("Merge cannot be undone. Do it?"));
        // an action that only wants to confirm
        let slow = Action { destructive: false, confirm: Some("Sure?".to_owned()), ..Action::plain("x", "y") };
        assert!(needs_confirm(&slow));
        assert_eq!(confirm_text(&slow).as_deref(), Some("Sure?"));
        // a plain one runs at once
        let plain = Action::plain("vercel.redeploy", "dep_1");
        assert!(!needs_confirm(&plain));
        assert_eq!(confirm_text(&plain), None);
    }

    #[test]
    fn the_result_banner_fades() {
        assert!(shows_result(0, 0));
        assert!(shows_result(0, RESULT_BANNER_MS - 1));
        assert!(!shows_result(0, RESULT_BANNER_MS));
        assert_eq!(result_line(true, "Merged"), "ok · Merged");
        assert_eq!(result_line(false, "Redeploy"), "failed · Redeploy");
        // once faded the card stays quiet
        assert!(faded_result(0, RESULT_BANNER_MS).is_some());
        assert!(faded_result(0, 0).is_none());
    }

    #[test]
    fn words_and_state() {
        assert_eq!(detail_line("ok", None), "all good");
        assert_eq!(detail_line("error", Some("401")), "something failed · 401");
        let sections = vec![Section {
            title: "Deployments".to_owned(),
            items: vec![item(vec![destructive()])],
            footer: Some("Read a minute ago".to_owned()),
        }];
        let state = state(&sections, "warning", Some("needs a key"), None, 0);
        assert_eq!(state["label"], "needs a look");
        assert_eq!(state["colour"], "orange");
        assert_eq!(state["face"], "question");
        assert_eq!(state["sections"], 1);
        assert_eq!(state["confirmFirst"], 1);
        assert_eq!(state["result"], Value::Null);
        assert_eq!(state["line"], "needs a look · needs a key");
        assert_eq!(summary(&sections, "warning").len(), 4);
        assert_eq!(summary(&sections, "warning")[3].1, "1");
        // a result that just came shows
        assert_eq!(state(&sections, "ok", None, Some(0), 1_000)["result"], true);
    }
}
