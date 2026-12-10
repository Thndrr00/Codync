#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/Phone/CoucouPhoneApp.swift` (the notification taps):
//! what a tap on a banner decides — allow or deny an approval, pick one of a question's choices, send the
//! next instruction to a finished agent — and which banner is the one already on screen.
//!
//! An approval carries no "kind", only its fingerprint; a finished or question banner carries one. Allow and
//! Deny are answered there (iOS asks to unlock first); Review, or a tap on the banner, opens the command.
//! The iCloud alert and the local one are the same banner, so only one of them is shown. Only `botInsights`
//! uses this.
//!
//! `bdots_phone_notify` owns the identifiers and the categories; this reads the tap.

use crate::bdots_phone_notify::{ALLOW, DENY, pick_of};
use serde_json::{Value, json};

/// The identifier of an approval's local banner.
pub const APPROVAL_PREFIX: &str = "approval-";

/// What a denial says when the command is not at hand.
pub const FALLBACK_DENIAL: &str = "Denied from the notification";

/// The kinds a banner may carry.
pub const KINDS: [&str; 2] = ["done", "question"];

/// What a tap was on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tap {
    /// "done", "question", or nothing for an approval.
    pub kind: String,
    pub fingerprint: String,
    pub pill_id: String,
    pub is_approval: bool,
}

/// The identifier of an approval's local banner.
pub fn approval_id(fingerprint: &str) -> String {
    format!("{APPROVAL_PREFIX}{fingerprint}")
}

/// The fingerprint a banner carries, when it carries one.
pub fn fingerprint_of(user_info: &Value) -> Option<String> {
    user_info.get("fingerprint").and_then(Value::as_str).filter(|value| !value.is_empty()).map(str::to_owned)
}

/// Whether a banner is an approval's: no kind, and a fingerprint.
pub fn is_approval_request(user_info: &Value) -> bool {
    user_info.get("kind").and_then(Value::as_str).is_none() && fingerprint_of(user_info).is_some()
}

/// The kind a banner carries.
pub fn kind_of(user_info: &Value) -> String {
    user_info.get("kind").and_then(Value::as_str).unwrap_or("").to_owned()
}

/// The pill a banner belongs to.
pub fn pill_of(user_info: &Value) -> String {
    user_info.get("pillId").and_then(Value::as_str).unwrap_or("").to_owned()
}

/// What a tapped action decides: "allow", "deny" or "review".
pub fn decision_for(action: &str) -> &'static str {
    match action {
        ALLOW => "allow",
        DENY => "deny",
        _ => "review",
    }
}

/// Whether a decision needs the person to unlock the phone first.
pub fn requires_unlock(decision: &str) -> bool {
    decision == "allow"
}

/// Whether Allow and Deny are answered on the banner itself.
pub fn answered_here(action: &str) -> bool {
    matches!(action, ALLOW | DENY)
}

/// Whether an action is one of the approval's own.
pub fn is_approval_action(action: &str) -> bool {
    matches!(action, ALLOW | DENY) || action == crate::bdots_phone_notify::REVIEW
}

/// The instruction typed in a banner, when it says something.
pub fn reply_instruction(typed: &str) -> Option<String> {
    let text = typed.trim();
    if text.is_empty() { None } else { Some(text.to_owned()) }
}

/// The option a "COUCOU_PICK_<n>" action names, when it is in range.
pub fn picked_option(action: &str, options: &[String]) -> Option<String> {
    let index = pick_of(action)?;
    options.get(index).cloned()
}

/// What a tap was on.
pub fn tap_of(user_info: &Value) -> Tap {
    Tap {
        kind: kind_of(user_info),
        fingerprint: fingerprint_of(user_info).unwrap_or_default(),
        pill_id: pill_of(user_info),
        is_approval: is_approval_request(user_info),
    }
}

/// Whether a banner is the approval's own local one.
pub fn same_banner(request_id: &str, fingerprint: &str) -> bool {
    request_id == approval_id(fingerprint)
}

/// Whether a banner should be shown: the iCloud alert is skipped when the local one is already there.
pub fn should_present(request_id: &str, user_info: &Value, shown: &[String]) -> bool {
    let Some(fingerprint) = fingerprint_of(user_info) else {
        return true;
    };
    if !same_banner(request_id, &fingerprint) {
        return true;
    }
    !shown.iter().any(|id| same_banner(id, &fingerprint))
}

/// What a denial records when the command is not at hand.
pub fn denial_summary(summary: Option<&str>) -> String {
    summary.map(str::trim).filter(|value| !value.is_empty()).map_or(FALLBACK_DENIAL.to_owned(), str::to_owned)
}

/// How a tap reads: what it was on, and what it decides.
pub fn tap_line(tap: &Tap, action: &str) -> String {
    let what = if tap.is_approval {
        "approval".to_owned()
    } else if tap.kind.is_empty() {
        "tap".to_owned()
    } else {
        tap.kind.clone()
    };
    format!("{what} · {}", decision_for(action))
}

/// Summary rows for the card.
pub fn summary(tap: &Tap, action: &str) -> Vec<(&'static str, String)> {
    vec![
        ("kind", tap.kind.clone()),
        ("fingerprint", tap.fingerprint.clone()),
        ("pill", tap.pill_id.clone()),
        ("decision", decision_for(action).to_owned()),
    ]
}

/// The state the card reads.
pub fn view(user_info: &Value, action: &str, typed: &str) -> Value {
    let tap = tap_of(user_info);
    json!({
        "kind": tap.kind.clone(),
        "fingerprint": tap.fingerprint.clone(),
        "pill": tap.pill_id.clone(),
        "approval": tap.is_approval,
        "decision": decision_for(action),
        "unlock": requires_unlock(decision_for(action)),
        "reply": reply_instruction(typed),
        "line": tap_line(&tap, action),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bdots_phone_notify::{PICK_PREFIX, REVIEW};

    #[test]
    fn constants() {
        assert_eq!(APPROVAL_PREFIX, "approval-");
        assert_eq!(FALLBACK_DENIAL, "Denied from the notification");
        assert_eq!(KINDS, ["done", "question"]);
    }

    #[test]
    fn the_identifier_and_the_fingerprint() {
        assert_eq!(approval_id("abc"), "approval-abc");
        assert!(same_banner("approval-abc", "abc"));
        assert!(!same_banner("approval-other", "abc"));
        assert_eq!(fingerprint_of(&json!({"fingerprint": "abc"})).as_deref(), Some("abc"));
        // a blank fingerprint is no fingerprint
        assert_eq!(fingerprint_of(&json!({"fingerprint": "  "})), Some("  ".to_owned()));
        assert_eq!(fingerprint_of(&json!({"fingerprint": ""})), None);
        assert_eq!(fingerprint_of(&json!({})), None);
    }

    #[test]
    fn an_approval_has_no_kind() {
        let approval = json!({"fingerprint": "abc", "pillId": "claude"});
        assert!(is_approval_request(&approval));
        assert_eq!(kind_of(&approval), "");
        assert_eq!(pill_of(&approval), "claude");
        // a finished or question banner carries a kind, so it is not an approval
        let done = json!({"kind": "done", "fingerprint": "abc", "pillId": "claude"});
        assert!(!is_approval_request(&done));
        assert_eq!(kind_of(&done), "done");
        // a banner with neither is not an approval either
        assert!(!is_approval_request(&json!({"pillId": "x"})));
    }

    #[test]
    fn what_a_tap_decides() {
        assert_eq!(decision_for(ALLOW), "allow");
        assert_eq!(decision_for(DENY), "deny");
        assert_eq!(decision_for(REVIEW), "review");
        // a plain tap on the banner opens the command
        assert_eq!(decision_for("com.apple.UNNotificationDefaultActionIdentifier"), "review");
        assert!(requires_unlock("allow"));
        assert!(!requires_unlock("deny"));
        assert!(!requires_unlock("review"));
        assert!(answered_here(ALLOW));
        assert!(answered_here(DENY));
        assert!(!answered_here(REVIEW));
        assert!(is_approval_action(ALLOW));
        assert!(is_approval_action(DENY));
        assert!(is_approval_action(REVIEW));
        assert!(!is_approval_action(&format!("{PICK_PREFIX}0")));
    }

    #[test]
    fn the_typed_instruction() {
        assert_eq!(reply_instruction("  run the tests  ").as_deref(), Some("run the tests"));
        assert_eq!(reply_instruction("   "), None);
        assert_eq!(reply_instruction(""), None);
    }

    #[test]
    fn the_picked_option() {
        let options = vec!["Yes".to_owned(), "No".to_owned()];
        assert_eq!(picked_option(&format!("{PICK_PREFIX}0"), &options).as_deref(), Some("Yes"));
        assert_eq!(picked_option(&format!("{PICK_PREFIX}1"), &options).as_deref(), Some("No"));
        // out of range, or not a pick at all
        assert_eq!(picked_option(&format!("{PICK_PREFIX}2"), &options), None);
        assert_eq!(picked_option(ALLOW, &options), None);
        assert_eq!(picked_option(&format!("{PICK_PREFIX}x"), &options), None);
    }

    #[test]
    fn the_tap() {
        let tap = tap_of(&json!({"fingerprint": "abc", "pillId": "claude"}));
        assert!(tap.is_approval);
        assert_eq!(tap.fingerprint, "abc");
        assert_eq!(tap.pill_id, "claude");
        assert_eq!(tap.kind, "");
        let tap = tap_of(&json!({"kind": "question", "fingerprint": "q", "pillId": "github"}));
        assert!(!tap.is_approval);
        assert_eq!(tap.kind, "question");
        assert_eq!(tap_line(&tap, &format!("{PICK_PREFIX}1")), "question · review");
        let tap = tap_of(&json!({"fingerprint": "abc"}));
        assert_eq!(tap_line(&tap, DENY), "approval · deny");
    }

    #[test]
    fn only_one_banner_of_each() {
        let approval = json!({"fingerprint": "abc"});
        let local = approval_id("abc");
        // the local banner is shown when it is not already there
        assert!(should_present(&local, &approval, &[]));
        assert!(!should_present(&local, &approval, &[local.clone()]));
        // the iCloud alert is shown whatever the local one's state
        assert!(should_present("icloud-123", &approval, &[local.clone()]));
        // a banner with no fingerprint is always shown
        assert!(should_present("x", &json!({}), &[local]));
    }

    #[test]
    fn the_denial_and_the_state() {
        assert_eq!(denial_summary(Some("Bash · npm test")), "Bash · npm test");
        assert_eq!(denial_summary(Some("   ")), FALLBACK_DENIAL);
        assert_eq!(denial_summary(None), FALLBACK_DENIAL);

        let approval = json!({"fingerprint": "abc", "pillId": "claude"});
        let state = view(&approval, ALLOW, "");
        assert_eq!(state["approval"], true);
        assert_eq!(state["kind"], "");
        assert_eq!(state["decision"], "allow");
        assert_eq!(state["unlock"], true);
        assert!(state["reply"].is_null());
        let done = json!({"kind": "done", "fingerprint": "q", "pillId": "github"});
        let state = view(&done, crate::bdots_phone_notify::REPLY, " run the tests ");
        assert_eq!(state["approval"], false);
        assert_eq!(state["reply"], "run the tests");
        assert_eq!(state["line"], "done · review");
        assert_eq!(summary(&tap_of(&approval), DENY).len(), 4);
    }
}
