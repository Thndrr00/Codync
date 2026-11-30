#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from coucou's `windows/src/views/mailplan.ts`: the mail plan card's lines,
//! notes, phases and controls. Only `botInsights` calls this.

use serde_json::Value;

/// Class of the card.
pub const PLAN_CLASS: &str = "mail-plan";

/// Title used when the plan has no summary.
pub const PLAN_TITLE: &str = "Mail plan";

/// Note kinds the plan can carry (PlanRun.notes kinds).
pub const NOTE_KINDS: [&str; 3] = ["missing", "noPdf", "fileMissing"];

/// Phases of a plan run.
pub const PHASES: [&str; 5] = ["preparing", "ready", "countdown", "running", "cancelled"];

/// Seconds of the run countdown.
pub const COUNTDOWN_SECONDS: u64 = 5;

/// Last path component, for either separator (fileName).
pub fn file_name(path: &str) -> &str {
    path.rsplit(|character| character == '\\' || character == '/').next().unwrap_or(path)
}

/// Whether a note kind is known.
pub fn is_note_kind(kind: &str) -> bool {
    NOTE_KINDS.contains(&kind)
}

/// Text of a plan note (noteText).
pub fn note_text(kind: &str, value: &str) -> String {
    match kind {
        "missing" => format!("Message {value} is not in the list"),
        "noPdf" => "No PDF found in that message".to_owned(),
        "fileMissing" => format!("File not found: {value}"),
        _ => String::new(),
    }
}

/// Title of the card: the run's summary, else the answer's, else the default.
pub fn plan_title(summary: Option<&str>, fallback: &str) -> String {
    summary
        .filter(|text| !text.is_empty())
        .or_else(|| Some(fallback).filter(|text| !text.is_empty()))
        .unwrap_or(PLAN_TITLE)
        .to_owned()
}

/// Line for a sorting rule.
pub fn sort_line(action: &str, messages: usize) -> String {
    format!("{action}: {messages} messages")
}

/// Line for a reply draft.
pub fn reply_line(sender: &str) -> String {
    format!("Reply draft to {sender}")
}

/// Line for saving attachments.
pub fn save_line(sender: &str, folder: &str) -> String {
    format!("Save the attachments of {sender} in {folder}")
}

/// Line that announces the mails to send.
pub fn mails_line(count: usize) -> String {
    format!("{count} mails to send")
}

/// Problem label of a mail row.
pub fn problem_label(problem: &str) -> &'static str {
    match problem {
        "noPage" => "no page found",
        "invalidAddress" | "invalid" => "invalid address",
        _ => "",
    }
}

/// Attachment label: its file name plus a `+N` for the rest.
pub fn attachment_label(path: &str, count: usize) -> String {
    let extra = count.saturating_sub(1);
    if extra == 0 { file_name(path).to_owned() } else { format!("{} +{extra}", file_name(path)) }
}

/// Run button label.
pub fn run_label(steps: usize) -> String {
    format!("Run ({steps})")
}

/// Test button label.
pub fn test_label() -> &'static str {
    "Send me a test"
}

/// Whether a phase is waiting for the person.
pub fn is_idle_phase(phase: &str) -> bool {
    phase == "ready" || phase == "cancelled"
}

/// Seconds left in a countdown phase.
pub fn countdown_seconds(phase: &Value) -> Option<u64> {
    (phase["kind"].as_str() == Some("countdown")).then(|| phase["seconds"].as_u64().unwrap_or(COUNTDOWN_SECONDS))
}

/// Status text of a run.
pub fn status_text(phase: &Value, cancelled: bool, test_sent_to: Option<&str>) -> String {
    let kind = phase["kind"].as_str().unwrap_or("");
    match kind {
        "preparing" => "Preparing…".to_owned(),
        "countdown" => format!("Starting in {} s", phase["seconds"].as_u64().unwrap_or(COUNTDOWN_SECONDS)),
        "cancelled" => "Cancelled".to_owned(),
        _ if test_sent_to.is_some_and(|to| !to.is_empty()) => format!("Test sent to {}", test_sent_to.unwrap_or("")),
        _ if cancelled => "Cancelled".to_owned(),
        _ => String::new(),
    }
}

/// Controls a phase offers: run, test or cancel.
pub fn controls_for(phase: &str, steps: usize, has_mails: bool, has_address: bool) -> Vec<&'static str> {
    match phase {
        "ready" | "cancelled" => {
            let mut out = Vec::new();
            if steps > 0 {
                out.push("run");
            }
            if has_mails && has_address {
                out.push("test");
            }
            out
        }
        "countdown" => vec!["cancel"],
        _ => Vec::new(),
    }
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(phase: &str, steps: usize, mails: usize) -> Vec<(&'static str, String)> {
    vec![
        ("phase", phase.to_owned()),
        ("steps", count_label(steps)),
        ("mails", count_label(mails)),
        ("countdown", format!("{COUNTDOWN_SECONDS}s")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn files_and_notes() {
        assert_eq!(PLAN_CLASS, "mail-plan");
        assert_eq!(PLAN_TITLE, "Mail plan");
        assert_eq!(NOTE_KINDS.len(), 3);
        assert_eq!(PHASES.len(), 5);
        assert_eq!(COUNTDOWN_SECONDS, 5);
        assert_eq!(file_name("C:\\mail\\outlook.pdf"), "outlook.pdf");
        assert_eq!(file_name("/tmp/outlook.pdf"), "outlook.pdf");
        assert_eq!(file_name("file.pdf"), "file.pdf");
        assert!(is_note_kind("missing"));
        assert!(!is_note_kind("other"));
        assert_eq!(note_text("missing", "m1"), "Message m1 is not in the list");
        assert_eq!(note_text("noPdf", ""), "No PDF found in that message");
        assert_eq!(note_text("fileMissing", "x.pdf"), "File not found: x.pdf");
        assert_eq!(note_text("other", ""), "");
    }

    #[test]
    fn lines_and_controls() {
        assert_eq!(plan_title(Some("Plan"), "fallback"), "Plan");
        assert_eq!(plan_title(None, "fallback"), "fallback");
        assert_eq!(plan_title(None, ""), PLAN_TITLE);
        assert_eq!(sort_line("Archive", 3), "Archive: 3 messages");
        assert_eq!(reply_line("Ada"), "Reply draft to Ada");
        assert_eq!(save_line("Ada", "Docs"), "Save the attachments of Ada in Docs");
        assert_eq!(mails_line(2), "2 mails to send");
        assert_eq!(problem_label("noPage"), "no page found");
        assert_eq!(problem_label("invalid"), "invalid address");
        assert_eq!(problem_label("other"), "");
        assert_eq!(attachment_label("/tmp/a.pdf", 1), "a.pdf");
        assert_eq!(attachment_label("/tmp/a.pdf", 3), "a.pdf +2");
        assert_eq!(run_label(4), "Run (4)");
        assert_eq!(test_label(), "Send me a test");
        assert!(is_idle_phase("ready"));
        assert!(!is_idle_phase("countdown"));
        assert_eq!(countdown_seconds(&json!({"kind":"countdown","seconds":3})), Some(3));
        assert_eq!(countdown_seconds(&json!({"kind":"ready"})), None);
    }

    #[test]
    fn phases() {
        assert_eq!(status_text(&json!({"kind":"preparing"}), false, None), "Preparing…");
        assert_eq!(status_text(&json!({"kind":"countdown","seconds":5}), false, None), "Starting in 5 s");
        assert_eq!(status_text(&json!({"kind":"ready"}), true, None), "Cancelled");
        assert_eq!(status_text(&json!({"kind":"ready"}), false, Some("a@x")), "Test sent to a@x");
        assert_eq!(controls_for("ready", 2, true, true), ["run", "test"]);
        assert_eq!(controls_for("ready", 0, true, false), Vec::<&str>::new());
        assert_eq!(controls_for("countdown", 2, true, true), ["cancel"]);
        assert!(controls_for("running", 2, true, true).is_empty());
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary("ready", 2, 3).len(), 4);
    }
}
