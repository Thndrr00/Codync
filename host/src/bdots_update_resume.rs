#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/updateRestart.ts`
//! (Apache 2.0): when a downloaded update may restart, the resume file's verdict and the install
//! attempt record. Only `botInsights` calls this.

use serde_json::{Value, json};

/// The user did something this recently: not now.
pub const USER_QUIET_MS: u64 = 2 * 60_000;

/// Busy bots this long after the download don't hold the restart back.
pub const FORCE_AFTER_MS: u64 = 6 * 3_600_000;

/// An install that hasn't quit after this long failed.
pub const INSTALL_GIVE_UP_MS: u64 = 15_000;

/// A resume file older than this is stale.
pub const RESUME_MAX_AGE_MS: u64 = 24 * 3_600_000;

/// Calls that mean someone is using the app right now.
pub const ACTIVITY_METHODS: [&str; 10] = [
    "chat.send",
    "chat.answer",
    "chat.cancel",
    "chat.react",
    "permissions.respond",
    "voice.transcribe",
    "voice.speak",
    "voice.warm",
    "computer.control",
    "computer.liveInput",
];

/// What the bot is told when the restart cut its turn short.
pub const RESUME_PROMPT: &str = "AppuBot just restarted to install an update, which interrupted what you were doing in this chat. Continue where you left off. Start with one short sentence saying what you are picking up, then carry on. If the task was already done, say so briefly.";

/// Where the resume file lives.
pub fn resume_file(data_dir: &str) -> String {
    format!("{data_dir}/resume-after-update.json")
}

/// Where the last install attempt is recorded.
pub fn attempt_file(data_dir: &str) -> String {
    format!("{data_dir}/update-attempt.json")
}

/// Whether a method means someone is using the app.
pub fn is_activity(method: &str) -> bool {
    ACTIVITY_METHODS.contains(&method)
}

/// Whether to restart for the update now (shouldRestart).
pub fn should_restart(state: &Value) -> bool {
    let tried = state["triedBefore"].as_bool() == Some(true);
    let voice = state["voiceCall"].as_bool() == Some(true);
    if tried || voice {
        return false;
    }
    let busy = state["busyThreads"].as_u64().unwrap_or(0);
    if state["required"].as_bool() == Some(true) {
        return busy == 0;
    }
    let now = state["now"].as_u64().unwrap_or(0);
    let last = state["lastActivity"].as_u64().unwrap_or(0);
    if state["focused"].as_bool() == Some(true) || now.saturating_sub(last) < USER_QUIET_MS {
        return false;
    }
    busy == 0 || now.saturating_sub(state["readySince"].as_u64().unwrap_or(0)) >= FORCE_AFTER_MS
}

/// Whether a stored thread entry is usable.
pub fn is_valid_thread(thread: &Value) -> bool {
    thread["threadId"].as_str().is_some_and(|id| !id.is_empty())
}

/// Whether a resume file has the fields it needs.
pub fn is_valid_resume(file: &Value) -> bool {
    file["at"].as_u64().is_some()
        && file["from"].as_str().is_some_and(|from| !from.is_empty())
        && file["to"].as_str().is_some_and(|to| !to.is_empty())
        && file["threads"].as_array().map_or(true, |threads| threads.iter().all(is_valid_thread))
}

/// Whether a resume file is too old (or from the future).
pub fn is_stale(at: u64, now: u64) -> bool {
    now.saturating_sub(at) > RESUME_MAX_AGE_MS || now + 60_000 < at
}

/// Verdict for a resume file: none, stale, pending or use (inspectResumeFile).
pub fn resume_verdict(file: Option<&Value>, version: &str, now: u64) -> &'static str {
    let Some(file) = file else {
        return "none";
    };
    if !is_valid_resume(file) {
        return "stale";
    }
    let at = file["at"].as_u64().unwrap_or(0);
    if is_stale(at, now) {
        return "stale";
    }
    let to = file["to"].as_str().unwrap_or("");
    let from = file["from"].as_str().unwrap_or("");
    if crate::bdots_app_update::compare_versions(version, to) >= 0 {
        "use"
    } else if crate::bdots_app_update::compare_versions(version, from) > 0 {
        "use"
    } else {
        "pending"
    }
}

/// The resume file when this version should use it.
pub fn read_resume<'a>(file: Option<&'a Value>, version: &str, now: u64) -> Option<&'a Value> {
    if resume_verdict(file, version, now) == "use" { file } else { None }
}

/// Whether the relaunch after an update stays in the menu bar.
pub fn relaunch_hidden(file: Option<&Value>, version: &str, now: u64) -> bool {
    resume_verdict(file, version, now) == "use" && file.is_some_and(|file| file["hidden"].as_bool() == Some(true))
}

/// Whether an install of this version was tried already.
pub fn install_tried(attempt: Option<&Value>, version: &str) -> bool {
    attempt.is_some_and(|attempt| attempt["version"].as_str() == Some(version))
}

/// The record written when an install starts.
pub fn attempt_record(version: &str, at: u64) -> Value {
    json!({"version": version, "at": at})
}

/// A thread whose work the restart stops.
pub fn resume_thread(thread_id: &str, interrupted: Option<&str>, via: Option<&str>, queued: &[String]) -> Value {
    json!({
        "threadId": thread_id,
        "interrupted": interrupted.filter(|id| !id.is_empty()),
        "via": via.filter(|kind| is_valid_via(kind)),
        "queued": queued,
    })
}

/// Whether a `via` kind is one the resume file knows.
pub fn is_valid_via(via: &str) -> bool {
    ["desktop", "mobile", "routine", "channel", "system", "bot"].contains(&via)
}

/// Number of queued messages across the file's threads.
pub fn queued_count(file: &Value) -> usize {
    file["threads"]
        .as_array()
        .map_or(0, |threads| threads.iter().map(|thread| thread["queued"].as_array().map_or(0, Vec::len)).sum())
}

/// Number of interrupted turns in the file.
pub fn interrupted_count(file: &Value) -> usize {
    file["threads"].as_array().map_or(0, |threads| {
        threads.iter().filter(|thread| thread["interrupted"].as_str().is_some_and(|id| !id.is_empty())).count()
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(file: Option<&Value>, version: &str, now: u64) -> Vec<(&'static str, String)> {
    let verdict = resume_verdict(file, version, now);
    vec![
        ("verdict", verdict.to_owned()),
        (
            "threads",
            file.map_or_else(|| count_label(0), |file| count_label(file["threads"].as_array().map_or(0, Vec::len))),
        ),
        ("queued", file.map_or_else(|| count_label(0), |file| count_label(queued_count(file)))),
        ("prompt", count_label(RESUME_PROMPT.len())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file() -> Value {
        json!({
            "at": 1_000,
            "from": "1.0.0",
            "to": "1.1.0",
            "hidden": true,
            "threads": [
                {"threadId":"t1","interrupted":"m1","via":"desktop","queued":["a"]},
                {"threadId":"t2","queued":["b","c"]}
            ]
        })
    }

    #[test]
    fn restart_rules() {
        assert_eq!(USER_QUIET_MS, 120_000);
        assert_eq!(FORCE_AFTER_MS, 21_600_000);
        assert_eq!(INSTALL_GIVE_UP_MS, 15_000);
        assert_eq!(RESUME_MAX_AGE_MS, 86_400_000);
        assert_eq!(ACTIVITY_METHODS.len(), 10);
        assert!(is_activity("chat.send"));
        assert!(!is_activity("files.list"));
        let state = json!({"now":1_000_000,"readySince":0,"lastActivity":0,"busyThreads":0,"voiceCall":false,"required":false,"focused":false,"triedBefore":false});
        assert!(should_restart(&state));
        let mut busy = state.clone();
        busy["busyThreads"] = json!(2);
        busy["lastActivity"] = json!(1_000_000);
        assert!(!should_restart(&busy));
        let mut forced = busy.clone();
        forced["lastActivity"] = json!(0);
        forced["readySince"] = json!(0);
        forced["now"] = json!(FORCE_AFTER_MS);
        assert!(should_restart(&forced));
        let mut required = busy.clone();
        required["required"] = json!(true);
        assert!(!should_restart(&required));
        let mut tried = state.clone();
        tried["triedBefore"] = json!(true);
        assert!(!should_restart(&tried));
        let mut call = state.clone();
        call["voiceCall"] = json!(true);
        assert!(!should_restart(&call));
    }

    #[test]
    fn resume_verdicts() {
        assert_eq!(resume_file("/d"), "/d/resume-after-update.json");
        assert_eq!(attempt_file("/d"), "/d/update-attempt.json");
        assert_eq!(resume_verdict(None, "1.1.0", 2_000), "none");
        assert_eq!(resume_verdict(Some(&file()), "1.1.0", 2_000), "use");
        assert_eq!(resume_verdict(Some(&file()), "1.0.5", 2_000), "use");
        assert_eq!(resume_verdict(Some(&file()), "1.0.0", 2_000), "pending");
        assert_eq!(resume_verdict(Some(&file()), "1.1.0", 1_000 + RESUME_MAX_AGE_MS + 1), "stale");
        assert_eq!(resume_verdict(Some(&json!({"at":1,"from":"","to":"x"})), "1.1.0", 2_000), "stale");
        assert!(read_resume(Some(&file()), "1.1.0", 2_000).is_some());
        assert!(read_resume(Some(&file()), "1.0.0", 2_000).is_none());
        assert!(relaunch_hidden(Some(&file()), "1.1.0", 2_000));
        assert!(!relaunch_hidden(Some(&file()), "1.0.0", 2_000));
    }

    #[test]
    fn attempts_and_threads() {
        let attempt = attempt_record("1.1.0", 10);
        assert!(install_tried(Some(&attempt), "1.1.0"));
        assert!(!install_tried(Some(&attempt), "1.2.0"));
        assert!(!install_tried(None, "1.1.0"));
        assert!(is_valid_via("routine"));
        assert!(!is_valid_via("other"));
        let thread = resume_thread("t1", Some("m1"), Some("desktop"), &["a".to_owned()]);
        assert_eq!(thread["threadId"], "t1");
        assert_eq!(queued_count(&file()), 3);
        assert_eq!(interrupted_count(&file()), 1);
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(Some(&file()), "1.1.0", 2_000).len(), 4);
    }
}
