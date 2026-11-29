#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/core/update.ts`: update phases, offers, progress
//! and the rules for opening an update card. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Update phases (UpdatePhase.kind).
pub const UPDATE_PHASES: [&str; 5] = ["idle", "downloading", "verifying", "installing", "error"];

/// Update checks (UpdateCheck).
pub const UPDATE_CHECKS: [&str; 4] = ["none", "checking", "upToDate", "unreachable"];

/// Offers Rust can make (UpdateOffer).
pub const UPDATE_OFFERS: [&str; 3] = ["ask", "announce", "show"];

/// Platforms with installable updates.
pub const UPDATE_PLATFORMS: [&str; 2] = ["windows", "linux"];

/// A status with no update at all (NO_UPDATE).
pub fn no_update() -> Value {
    json!({
        "consent": Value::Null,
        "current": "",
        "latest": Value::Null,
        "canInstall": false,
        "phase": json!({"kind":"idle"}),
        "check": "none",
        "platform": "windows",
    })
}

/// Whether the island may open its update card (mayOffer).
pub fn may_offer(offer: &str, paused: bool, pending: bool, mode: &str, view: &str) -> bool {
    if pending {
        return false;
    }
    if offer == "show" {
        return true;
    }
    if paused {
        return false;
    }
    mode != "expanded" || view == "update"
}

/// Download progress as a whole percentage (percent).
pub fn percent(fraction: f64) -> i64 {
    if !fraction.is_finite() {
        return 0;
    }
    (fraction.clamp(0.0, 1.0) * 100.0).round() as i64
}

/// The line under "Coucou X is out" (headerLine).
pub fn header_line(headline: Option<&str>, you_have: &str) -> String {
    match headline.map(str::trim).filter(|value| !value.is_empty()) {
        Some(headline) => format!("{headline}  ·  {you_have}"),
        None => you_have.to_owned(),
    }
}

/// Whether an update is downloading, verifying or installing (isBusy).
pub fn is_busy(phase: &str) -> bool {
    matches!(phase, "downloading" | "verifying" | "installing")
}

/// The phase of a status value.
pub fn phase_kind(status: &Value) -> &str {
    status["phase"]["kind"].as_str().unwrap_or("idle")
}

/// A phase value of a given kind.
pub fn phase(kind: &str, fraction: f64, message: &str) -> Value {
    match kind {
        "downloading" => json!({"kind":"downloading","fraction":fraction}),
        "error" => json!({"kind":"error","message":message}),
        _ => json!({"kind":kind}),
    }
}

/// Whether an offer is a known one.
pub fn is_offer(offer: &str) -> bool {
    UPDATE_OFFERS.contains(&offer)
}

/// Whether a check is done (up to date or unreachable).
pub fn check_done(check: &str) -> bool {
    matches!(check, "upToDate" | "unreachable")
}

/// Whether a status has a newer release to show.
pub fn has_release(status: &Value) -> bool {
    status["latest"].is_object()
}

/// The version of the newest release, or the running version.
pub fn display_version(status: &Value) -> &str {
    status["latest"]["version"].as_str().or_else(|| status["current"].as_str()).unwrap_or("")
}

/// Progress line for a downloading phase.
pub fn progress_line(fraction: f64) -> String {
    format!("{}%", percent(fraction))
}

/// Whether the user has answered the consent question.
pub fn has_consent(status: &Value) -> bool {
    status["consent"].as_bool().is_some()
}

/// One line describing an update (updateLine).
pub fn update_line(status: &Value) -> String {
    format!("{} · {}", phase_kind(status), display_version(status))
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(phases: usize, checks: usize, offers: usize, busy: bool) -> Vec<(&'static str, String)> {
    vec![
        ("phases", count_label(phases)),
        ("checks", count_label(checks)),
        ("offers", count_label(offers)),
        ("busy", if busy { "yes" } else { "no" }.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_status() {
        assert_eq!(UPDATE_PHASES.len(), 5);
        assert_eq!(UPDATE_CHECKS.len(), 4);
        assert_eq!(UPDATE_OFFERS.len(), 3);
        assert_eq!(UPDATE_PLATFORMS.len(), 2);
        let status = no_update();
        assert_eq!(phase_kind(&status), "idle");
        assert!(!has_release(&status));
        assert!(!has_consent(&status));
        assert_eq!(display_version(&status), "");
        assert_eq!(phase("error", 0.0, "boom")["message"], "boom");
        assert_eq!(phase("downloading", 0.5, "")["fraction"], 0.5);
    }

    #[test]
    fn offers() {
        assert!(!may_offer("ask", false, true, "compact", "chat"));
        assert!(may_offer("show", false, true, "expanded", "chat"));
        assert!(!may_offer("ask", true, false, "compact", "chat"));
        assert!(may_offer("announce", false, false, "compact", "chat"));
        assert!(!may_offer("announce", false, false, "expanded", "chat"));
        assert!(may_offer("announce", false, false, "expanded", "update"));
        assert!(is_offer("show"));
        assert!(!is_offer("other"));
        assert!(check_done("upToDate"));
        assert!(!check_done("checking"));
    }

    #[test]
    fn progress_and_lines() {
        assert_eq!(percent(0.5), 50);
        assert_eq!(percent(2.0), 100);
        assert_eq!(percent(-1.0), 0);
        assert_eq!(percent(f64::NAN), 0);
        assert_eq!(header_line(Some(" New "), "2.44.0"), "New  ·  2.44.0");
        assert_eq!(header_line(None, "2.44.0"), "2.44.0");
        assert!(is_busy("downloading"));
        assert!(is_busy("installing"));
        assert!(!is_busy("idle"));
        assert!(!is_busy("error"));
        assert_eq!(progress_line(0.25), "25%");
        let status = json!({"current":"2.44.0","latest":{"version":"2.45.0"},"phase":{"kind":"downloading"}});
        assert!(has_release(&status));
        assert_eq!(display_version(&status), "2.45.0");
        assert_eq!(update_line(&status), "downloading · 2.45.0");
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(5, 4, 3, false).len(), 4);
    }
}
