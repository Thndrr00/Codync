#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/Parakeet.swift` (`State`) and
//! `FlowHubSettings.swift` (`HubRecognitionSettings`): the speech model that is downloaded once and the row
//! that shows how it is going.
//!
//! The model is either not supported on this Mac, missing, downloading (with a fraction), ready, or failed;
//! each state has its label, its colour, its icon and the one button that makes sense — download, remove or
//! retry. While Parakeet is not ready the Mac's own recognition is used, and the row says so. An unknown
//! state is read as missing, so a page never breaks on a value it did not expect. Only `botInsights` uses
//! this.

use serde_json::{Value, json};

/// The speech model, and the languages it understands.
pub const MODEL: &str = "parakeet-ultra";
pub const MODEL_LANGUAGES: usize = 25;

/// The states of the model, in the order the row meets them.
pub const MODEL_STATES: [&str; 5] = ["unsupported", "missing", "downloading", "ready", "failed"];

/// What each state's button reads.
pub const LABELS: [(&str, &str); 5] = [
    ("unsupported", "Not supported on this Mac"),
    ("missing", "Download"),
    ("downloading", "Downloading"),
    ("ready", "Installed"),
    ("failed", "Retry"),
];

/// The one thing each state lets a person do.
pub const ACTIONS: [(&str, &str); 4] =
    [("missing", "download"), ("downloading", "none"), ("ready", "remove"), ("failed", "retry")];

/// What the row says while the model is not ready.
pub const FALLBACK: &str = "Parakeet is not ready yet: the Mac's own recognition is used until it is.";

/// What the row knows about the download.
#[derive(Clone, Debug, PartialEq)]
pub struct Download {
    pub state: String,
    /// Only while downloading: 0 to 1.
    pub fraction: Option<f64>,
    pub error: Option<String>,
}

/// Whether a value names a model state.
pub fn is_model_state(state: &str) -> bool {
    MODEL_STATES.contains(&state)
}

/// The state a stored value names; an unknown one is read as missing.
pub fn download_state(value: &Value) -> &'static str {
    value
        .get("state")
        .and_then(Value::as_str)
        .and_then(|state| MODEL_STATES.iter().copied().find(|known| *known == state))
        .unwrap_or("missing")
}

/// The fraction a stored value holds, kept between nothing and all.
pub fn download_fraction(value: &Value) -> Option<f64> {
    value.get("fraction").and_then(Value::as_f64).map(|fraction| fraction.clamp(0.0, 1.0))
}

/// What a state's button reads.
pub fn download_label(state: &str) -> &'static str {
    LABELS.iter().find(|(known, _)| *known == state).map_or("Download", |(_, label)| *label)
}

/// The tone the row uses.
pub fn download_tone(state: &str) -> &'static str {
    match state {
        "ready" => "good",
        "failed" => "warning",
        "unsupported" => "secondary",
        _ => "accent",
    }
}

/// The icon the row shows.
pub fn download_icon(state: &str) -> &'static str {
    match state {
        "ready" => "checkmark.circle.fill",
        "failed" => "exclamationmark.triangle",
        "unsupported" => "xmark.circle",
        _ => "arrow.down.circle",
    }
}

/// The one thing a state lets a person do.
pub fn download_action(state: &str) -> &'static str {
    ACTIONS.iter().find(|(known, _)| *known == state).map_or("download", |(_, action)| *action)
}

/// A fraction as it is written: "43%".
pub fn percent_label(fraction: f64) -> String {
    format!("{:.0}%", fraction.clamp(0.0, 1.0) * 100.0)
}

/// Whether the model can be used now.
pub fn is_downloaded(state: &str) -> bool {
    state == "ready"
}

/// Whether the row offers to start, or restart, the download.
pub fn needs_download(state: &str) -> bool {
    matches!(state, "missing" | "failed")
}

/// Whether this Mac cannot run the model at all.
pub fn is_unsupported(state: &str) -> bool {
    state == "unsupported"
}

/// How the row reads: its label, and the fraction while downloading.
pub fn download_line(state: &str, fraction: Option<f64>) -> String {
    match (state, fraction) {
        ("downloading", Some(fraction)) => format!("Downloading {}", percent_label(fraction)),
        _ => download_label(state).to_owned(),
    }
}

/// How a failed download reads: what went wrong, after its label.
pub fn failure_line(reason: &str) -> String {
    let reason = reason.trim();
    if reason.is_empty() { "Download failed".to_owned() } else { format!("Download failed: {reason}") }
}

/// What the row says while the chosen recogniser is not ready, and nothing when it is.
pub fn model_fallback_line(state: &str, engine: &str) -> String {
    if engine == "parakeet" && !is_downloaded(state) { FALLBACK.to_owned() } else { String::new() }
}

/// Summary rows for the card.
pub fn summary(download: &Download) -> Vec<(&'static str, String)> {
    vec![
        ("state", download.state.clone()),
        ("label", download_line(&download.state, download.fraction)),
        ("languages", MODEL_LANGUAGES.to_string()),
        ("model", MODEL.to_owned()),
    ]
}

/// The state the card reads.
pub fn view(download: &Download) -> Value {
    json!({
        "state": download.state,
        "known": is_model_state(&download.state),
        "label": download_line(&download.state, download.fraction),
        "tone": download_tone(&download.state),
        "icon": download_icon(&download.state),
        "action": download_action(&download.state),
        "ready": is_downloaded(&download.state),
        "needs": needs_download(&download.state),
        "percent": download.fraction.map(percent_label),
        "error": download.error.as_deref().map(failure_line),
        "languages": MODEL_LANGUAGES,
        "line": download_line(&download.state, download.fraction),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(MODEL, "parakeet-ultra");
        assert_eq!(MODEL_LANGUAGES, 25);
        assert_eq!(MODEL_STATES.len(), 5);
        assert_eq!(LABELS.len(), 5);
        assert_eq!(ACTIONS.len(), 4);
        assert!(FALLBACK.starts_with("Parakeet is not ready"));
    }

    #[test]
    fn the_states_of_a_stored_download() {
        assert!(is_model_state("ready"));
        assert!(is_model_state("downloading"));
        assert!(!is_model_state("paused"));
        assert_eq!(download_state(&json!({"state": "ready"})), "ready");
        assert_eq!(download_state(&json!({"state": "downloading", "fraction": 0.42})), "downloading");
        // an unknown state, or none at all, reads as missing
        assert_eq!(download_state(&json!({"state": "paused"})), "missing");
        assert_eq!(download_state(&json!({})), "missing");
        assert_eq!(download_state(&json!({"state": 5})), "missing");
    }

    #[test]
    fn the_fraction_stays_between_nothing_and_all() {
        assert_eq!(download_fraction(&json!({"fraction": 0.42})), Some(0.42));
        assert_eq!(download_fraction(&json!({"fraction": -1.0})), Some(0.0));
        assert_eq!(download_fraction(&json!({"fraction": 9.0})), Some(1.0));
        assert_eq!(download_fraction(&json!({})), None);
        assert_eq!(download_fraction(&json!({"fraction": "half"})), None);
    }

    #[test]
    fn what_each_state_looks_like() {
        assert_eq!(download_label("ready"), "Installed");
        assert_eq!(download_label("missing"), "Download");
        assert_eq!(download_label("failed"), "Retry");
        // a state we do not know still offers the download
        assert_eq!(download_label("paused"), "Download");
        assert_eq!(download_action("ready"), "remove");
        assert_eq!(download_action("failed"), "retry");
        assert_eq!(download_action("downloading"), "none");
        assert_eq!(download_action("paused"), "download");
        assert_eq!(download_tone("ready"), "good");
        assert_eq!(download_tone("failed"), "warning");
        assert_eq!(download_tone("missing"), "accent");
        assert_eq!(download_icon("unsupported"), "xmark.circle");
        assert_eq!(download_icon("ready"), "checkmark.circle.fill");
    }

    #[test]
    fn what_can_be_done_now() {
        assert!(is_downloaded("ready"));
        assert!(!is_downloaded("missing"));
        assert!(needs_download("missing"));
        assert!(needs_download("failed"));
        assert!(!needs_download("downloading"));
        assert!(is_unsupported("unsupported"));
        assert!(!is_unsupported("failed"));
    }

    #[test]
    fn the_lines() {
        assert_eq!(percent_label(0.426), "43%");
        assert_eq!(percent_label(-1.0), "0%");
        assert_eq!(percent_label(2.0), "100%");
        assert_eq!(download_line("downloading", Some(0.42)), "Downloading 42%");
        // downloading without a fraction still reads as downloading
        assert_eq!(download_line("downloading", None), "Downloading");
        assert_eq!(download_line("missing", None), "Download");
        assert_eq!(failure_line("no network"), "Download failed: no network");
        assert_eq!(failure_line("  "), "Download failed");
    }

    #[test]
    fn the_fallback_only_shows_for_parakeet() {
        assert_eq!(model_fallback_line("missing", "parakeet"), FALLBACK);
        assert_eq!(model_fallback_line("failed", "parakeet"), FALLBACK);
        // ready, or another recogniser chosen: nothing to say
        assert_eq!(model_fallback_line("ready", "parakeet"), "");
        assert_eq!(model_fallback_line("missing", "apple"), "");
    }

    #[test]
    fn the_state_of_the_card() {
        let downloading = Download { state: "downloading".to_owned(), fraction: Some(0.426), error: None };
        let view = view(&downloading);
        assert_eq!(view["known"], true);
        assert_eq!(view["label"], "Downloading 43%");
        assert_eq!(view["tone"], "accent");
        assert_eq!(view["ready"], false);
        assert_eq!(view["needs"], false);
        assert_eq!(view["percent"], "43%");
        assert!(view["error"].is_null());
        // a failure carries its reason
        let failed = Download { state: "failed".to_owned(), fraction: None, error: Some("no network".to_owned()) };
        let view = view(&failed);
        assert_eq!(view["action"], "retry");
        assert_eq!(view["error"], "Download failed: no network");
        // a state we do not know is still safe to show
        let odd = Download { state: "paused".to_owned(), fraction: None, error: None };
        assert_eq!(view(&odd)["known"], false);
        assert_eq!(view(&odd)["action"], "download");
        assert_eq!(summary(&downloading).len(), 4);
        assert_eq!(summary(&downloading)[1].1, "Downloading 43%");
    }
}
