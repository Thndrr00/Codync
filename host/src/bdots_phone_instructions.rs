#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/PhoneLink/InstructionRunner.swift`: an
//! instruction written on the phone continues a Claude Code conversation on the Mac, in the background.
//!
//! The app does not get the shell's PATH, so it has to know where `claude` usually lives. It takes each
//! instruction once, drops one that waited too long, runs it in the session's own folder — never one the
//! phone named — and resumes that same conversation. Only `botInsights` uses this.

use serde_json::{Value, json};

/// Where `claude` usually lives when the app cannot see the shell's PATH, in the order it is looked for.
pub const CLAUDE_PATHS: [&str; 6] = [
    ".claude/local/claude",
    ".local/bin/claude",
    "/opt/homebrew/bin/claude",
    "/usr/local/bin/claude",
    ".npm-global/bin/claude",
    ".bun/bin/claude",
];

/// An instruction older than this is dropped instead of run (milliseconds).
pub const MAX_AGE_MS: u64 = 10 * 60_000;

/// How often the Mac looks for instructions with no push arriving (milliseconds).
pub const POLL_MS: u64 = 15_000;

/// How often it looks while pushes are arriving (the push itself is the trigger).
pub const POLL_WITH_PUSH_MS: u64 = 90_000;

/// A push counts as working for this long after the last one (milliseconds).
pub const PUSH_FRESH_MS: u64 = 30 * 60_000;

/// The flag a Mac can never pass to a resumed turn: the text is the prompt.
pub const PROMPT_FLAG: &str = "-p";

/// The flag that picks the conversation to continue.
pub const RESUME_FLAG: &str = "--resume";

/// Whether an instruction has waited too long to be run.
pub fn is_expired(created_at: u64, now: u64) -> bool {
    now.saturating_sub(created_at) >= MAX_AGE_MS
}

/// How long to wait before looking again: the safety net when no push came.
pub fn poll_interval(pushes_working: bool) -> u64 {
    if pushes_working { POLL_WITH_PUSH_MS } else { POLL_MS }
}

/// Whether a push is fresh enough to be the trigger instead of the poll.
pub fn pushes_working(last_push: Option<u64>, now: u64) -> bool {
    last_push.is_some_and(|at| now.saturating_sub(at) < PUSH_FRESH_MS)
}

/// The arguments a resumed turn is started with: the prompt, then the session to continue.
pub fn arguments(text: &str, session_id: &str) -> Vec<String> {
    vec![PROMPT_FLAG.to_owned(), text.to_owned(), RESUME_FLAG.to_owned(), session_id.to_owned()]
}

/// Where `claude` lives for this home folder, if it is at one of the usual places. The Mac's own binary
/// paths are absolute: only the home-relative ones depend on `home`.
pub fn claude_executable(home: &str, exists: &[String]) -> Option<String> {
    CLAUDE_PATHS.iter().map(|path| resolve(path, home)).find(|candidate| exists.iter().any(|found| found == candidate))
}

/// A path from the table, with the home folder in front of the ones that live under it.
pub fn resolve(path: &str, home: &str) -> String {
    if path.starts_with('/') {
        return path.to_owned();
    }
    if home.is_empty() {
        return path.to_owned();
    }
    format!("{}/{path}", home.trim_end_matches('/'))
}

/// Why an instruction will not run, in a word, or nothing when it will.
pub fn refusal(expired: bool, has_folder: bool, has_session: bool, has_executable: bool) -> Option<&'static str> {
    if expired {
        return Some("too old");
    }
    if !has_folder {
        return Some("no folder");
    }
    if !has_session {
        return Some("no session");
    }
    if !has_executable {
        return Some("no claude");
    }
    None
}

/// How a refusal reads.
pub fn refusal_text(kind: &str) -> String {
    match kind {
        "too old" => "ignored: older than 10 min".to_owned(),
        "no folder" => "ignored: the session's folder is unknown".to_owned(),
        "no session" => "ignored: the session is unknown".to_owned(),
        "no claude" => "can't find the claude command".to_owned(),
        _ => "ignored".to_owned(),
    }
}

/// The session a pill resumes: a popped-out pill ("integration_claude#2") resumes its own session, else
/// the one behind the plain pill.
pub fn session_for_pill(pill: &str, behind: Option<&str>) -> Option<String> {
    match pill.split_once('#') {
        Some((_, tail)) if !tail.is_empty() && tail.chars().all(|ch| ch.is_ascii_digit()) => Some(pill.to_owned()),
        _ => behind.map(str::to_owned),
    }
}

/// Whether an instruction may run at all, from its four facts.
pub fn can_run(expired: bool, has_folder: bool, has_session: bool, has_executable: bool) -> bool {
    refusal(expired, has_folder, has_session, has_executable).is_none()
}

/// The folder an instruction runs in: the session's own, never one the phone named.
pub fn folder_for(session_folder: Option<&str>, from_phone: Option<&str>) -> Option<&str> {
    let _ = from_phone;
    session_folder
}

/// The line a card shows: whether an instruction can run and why not.
pub fn instruction_line(refusal: Option<&str>) -> String {
    match refusal {
        None => "Ready · resumes the conversation".to_owned(),
        Some(kind) => refusal_text(kind),
    }
}

/// Summary rows for the card.
pub fn summary(executable: Option<&str>, pushes: bool) -> Vec<(&'static str, String)> {
    vec![
        (
            "claude",
            executable
                .map_or_else(|| "not found".to_owned(), |path| path.rsplit('/').next().unwrap_or(path).to_owned()),
        ),
        ("poll", format!("{} s", if pushes { POLL_WITH_PUSH_MS } else { POLL_MS } / 1_000)),
        ("age", format!("{} min", MAX_AGE_MS / 60_000)),
        ("paths", CLAUDE_PATHS.len().to_string()),
    ]
}

/// The state the card reads.
pub fn state(
    text: &str,
    session_id: &str,
    home: &str,
    exists: &[String],
    now: u64,
    created_at: u64,
    last_push: Option<u64>,
) -> Value {
    let executable = claude_executable(home, exists);
    let expired = is_expired(created_at, now);
    let behind = refusal(expired, true, !session_id.is_empty(), executable.is_some());
    json!({
        "executable": executable,
        "expired": expired,
        "arguments": arguments(text, session_id),
        "refusal": behind,
        "poll": poll_interval(pushes_working(last_push, now)),
        "resumes": RESUME_FLAG,
        "line": instruction_line(behind),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOME: &str = "/Users/edwin";

    #[test]
    fn constants() {
        assert_eq!(CLAUDE_PATHS.len(), 6);
        assert_eq!(MAX_AGE_MS, 600_000);
        assert_eq!(POLL_MS, 15_000);
        assert_eq!(POLL_WITH_PUSH_MS, 90_000);
        assert_eq!(PROMPT_FLAG, "-p");
        assert_eq!(RESUME_FLAG, "--resume");
    }

    #[test]
    fn an_instruction_goes_stale() {
        assert!(!is_expired(0, MAX_AGE_MS - 1));
        assert!(is_expired(0, MAX_AGE_MS));
        assert!(is_expired(0, MAX_AGE_MS * 3));
        // an instruction from the future is not expired
        assert!(!is_expired(10_000, 0));
    }

    #[test]
    fn the_poll_cadence_follows_the_pushes() {
        assert_eq!(poll_interval(false), POLL_MS);
        assert_eq!(poll_interval(true), POLL_WITH_PUSH_MS);
        assert!(!pushes_working(None, 0));
        assert!(pushes_working(Some(1_000), 1_000));
        assert!(pushes_working(Some(1_000), 1_000 + PUSH_FRESH_MS - 1));
        assert!(!pushes_working(Some(1_000), 1_000 + PUSH_FRESH_MS));
    }

    #[test]
    fn the_arguments_of_a_resumed_turn() {
        assert_eq!(arguments("add the tests", "abc123"), ["-p", "add the tests", "--resume", "abc123"]);
        // the prompt is one argument, spaces and all
        let spaced = arguments("fix the bug in auth.ts", "s1");
        assert_eq!(spaced.len(), 4);
        assert_eq!(spaced[1], "fix the bug in auth.ts");
    }

    #[test]
    fn finding_claude() {
        // the usual places, resolved against the home folder
        assert_eq!(resolve(".claude/local/claude", HOME), "/Users/edwin/.claude/local/claude");
        assert_eq!(resolve("/opt/homebrew/bin/claude", HOME), "/opt/homebrew/bin/claude");
        assert_eq!(resolve(".local/bin/claude", ""), ".local/bin/claude");
        assert_eq!(resolve(".local/bin/claude", "/home/e/"), "/home/e/.local/bin/claude");
        // the first match in the table wins
        let exists = vec!["/usr/local/bin/claude".to_owned(), "/Users/edwin/.local/bin/claude".to_owned()];
        assert_eq!(claude_executable(HOME, &exists).as_deref(), Some("/Users/edwin/.local/bin/claude"));
        // a Homebrew-only install
        let brew = vec!["/opt/homebrew/bin/claude".to_owned()];
        assert_eq!(claude_executable(HOME, &brew).as_deref(), Some("/opt/homebrew/bin/claude"));
        // nothing installed
        assert!(claude_executable(HOME, &[]).is_none());
        // a binary somewhere else is not one of the usual places
        assert!(claude_executable(HOME, &["/tmp/claude".to_owned()]).is_none());
    }

    #[test]
    fn why_an_instruction_will_not_run() {
        assert_eq!(refusal(false, true, true, true), None);
        // each reason is checked in order
        assert_eq!(refusal(true, false, false, false), Some("too old"));
        assert_eq!(refusal(false, false, true, true), Some("no folder"));
        assert_eq!(refusal(false, true, false, true), Some("no session"));
        assert_eq!(refusal(false, true, true, false), Some("no claude"));
        assert_eq!(refusal_text("too old"), "ignored: older than 10 min");
        assert_eq!(refusal_text("no folder"), "ignored: the session's folder is unknown");
        assert_eq!(refusal_text("no session"), "ignored: the session is unknown");
        assert_eq!(refusal_text("no claude"), "can't find the claude command");
    }

    #[test]
    fn a_popped_out_pill_resumes_its_own_session() {
        // a popped-out pill carries its own session id after the #
        assert_eq!(session_for_pill("integration_claude#2", Some("behind")).as_deref(), Some("integration_claude#2"));
        // the plain pill resumes the session behind it
        assert_eq!(session_for_pill("integration_claude", Some("s1")).as_deref(), Some("s1"));
        // nothing behind a plain pill
        assert!(session_for_pill("integration_claude", None).is_none());
        // a "#" that is not a number is part of the name, so the session behind is used
        assert_eq!(session_for_pill("a#b", Some("s1")).as_deref(), Some("s1"));
        assert_eq!(session_for_pill("a#", Some("s1")).as_deref(), Some("s1"));
    }

    #[test]
    fn words_and_state() {
        assert_eq!(instruction_line(None), "Ready · resumes the conversation");
        assert_eq!(instruction_line(Some("no claude")), "can't find the claude command");
        let exists = vec!["/Users/edwin/.local/bin/claude".to_owned()];
        let state = state("add tests", "s1", HOME, &exists, 1_000, 0, Some(500));
        assert_eq!(state["executable"], "/Users/edwin/.local/bin/claude");
        assert_eq!(state["expired"], false);
        assert_eq!(state["refusal"], Value::Null);
        // a fresh push means the slower poll
        assert_eq!(state["poll"], POLL_WITH_PUSH_MS);
        assert_eq!(state["arguments"].as_array().unwrap().len(), 4);
        // an old instruction is refused
        let old = state("add tests", "s1", HOME, &exists, MAX_AGE_MS, 0, None);
        assert_eq!(old["refusal"], "too old");
        // and with no claude anywhere
        let missing = state("x", "s1", HOME, &[], 1_000, 0, None);
        assert_eq!(missing["refusal"], "no claude");
        assert_eq!(summary(Some("/opt/homebrew/bin/claude"), false).len(), 4);
        assert_eq!(summary(None, false)[0].1, "not found");
        assert_eq!(summary(Some("/opt/homebrew/bin/claude"), true)[1].1, "90 s");
    }

    #[test]
    fn the_two_readers_around_the_refusal() {
        assert!(can_run(false, true, true, true));
        assert!(!can_run(false, true, true, false));
        assert!(!can_run(true, true, true, true));
        // the folder comes from what the Mac saw, never from the phone
        assert_eq!(folder_for(Some("/Users/edwin/Codync"), Some("/etc")), Some("/Users/edwin/Codync"));
        assert_eq!(folder_for(Some("/Users/edwin/Codync"), None), Some("/Users/edwin/Codync"));
        assert_eq!(folder_for(None, Some("/etc")), None);
    }
}
