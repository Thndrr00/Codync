#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/usage.ts`
//! (Apache 2.0): where each agent keeps its usage history, which files count, which lines are worth
//! parsing, reading on from where a log stopped, and a database's change signature. Only `botInsights` uses it.

use serde_json::{Value, json};

/// Bytes read per chunk.
pub const CHUNK: usize = 1 << 20;

/// Bytes between yields to the event loop.
pub const YIELD_EVERY: usize = 8 * CHUNK;

/// The newline byte.
pub const NL: u8 = b'\n';

/// The agents whose history is files of lines.
pub const LOG_KINDS: [&str; 5] = ["claude", "codex", "grok", "pi", "gemini"];

/// The agents whose history is a SQLite database.
pub const DB_KINDS: [&str; 2] = ["opencode", "copilot"];

/// How long a log is worth keeping, in days (the longest range plus a day).
pub const KEEP_DAYS: u64 = 31;

/// Where Grok's own folder starts under home.
pub const GROK_HOME: &str = ".grok";

/// Where Gemini CLI keeps its chats under home.
pub const GEMINI_TMP: &str = ".gemini/tmp";

/// Where Pi keeps its sessions.
pub const PI_SESSIONS: &str = ".pi/agent/sessions";

/// Whether a kind's history is a database.
pub fn is_db(kind: &str) -> bool {
    DB_KINDS.contains(&kind)
}

/// Whether a kind's history is a log file.
pub fn is_log(kind: &str) -> bool {
    LOG_KINDS.contains(&kind)
}

/// The lines worth parsing for a kind (everything else skips `JSON.parse`).
pub fn markers(kind: &str) -> &'static [&'static str] {
    match kind {
        "claude" => &["\"usage\""],
        "codex" => &["\"token_count\"", "\"turn_context\"", "\"session_meta\""],
        "grok" => &["\"turn_completed\""],
        "pi" => &["\"usage\"", "\"session\""],
        "gemini" => &["\"tokens\""],
        _ => &[],
    }
}

/// Whether a line has any of the markers (the only lines parsed).
pub fn line_wanted(line: &str, kind: &str) -> bool {
    markers(kind).iter().any(|marker| line.contains(marker))
}

/// Whether a path under a source's folder is one of its logs.
pub fn is_log_file(kind: &str, path: &str) -> bool {
    match kind {
        "claude" | "codex" | "pi" => path.ends_with(".jsonl"),
        "grok" => path.rsplit(['/', '\\']).next() == Some("updates.jsonl"),
        "gemini" => path.contains("/chats/") || path.contains("\\chats\\"),
        _ => false,
    }
}

/// Whether a Gemini chat is an older `.json` file (rewritten whole each time).
pub fn is_gemini_json(path: &str) -> bool {
    path.ends_with(".json") && !path.ends_with(".jsonl")
}

/// The folder each agent keeps its history in, from home and its own variables.
pub fn source_dir(
    agent: &str,
    home: &str,
    grok_home: Option<&str>,
    opencode_data: Option<&str>,
    xdg_data: Option<&str>,
    pi_dir: Option<&str>,
) -> Option<String> {
    match agent {
        "claude-code" => Some(format!("{home}/.claude/projects")),
        "codex" => Some(format!("{home}/.codex/sessions")),
        "grok" => {
            let base = match grok_home.filter(|dir| !dir.trim().is_empty()) {
                Some(dir) => dir.to_owned(),
                None => format!("{home}/{GROK_HOME}"),
            };
            Some(format!("{base}/sessions"))
        }
        "opencode" => Some(
            opencode_data
                .and_then(|dirs| dirs.split(',').next())
                .map(|dir| dir.trim().to_owned())
                .filter(|dir| !dir.is_empty())
                .or_else(|| xdg_data.map(|dir| format!("{dir}/opencode")))
                .unwrap_or_else(|| format!("{home}/.local/share/opencode")),
        ),
        "copilot" => Some(format!("{home}/.copilot")),
        "gemini" => Some(format!("{home}/{GEMINI_TMP}")),
        "pi" => Some(
            pi_dir.filter(|dir| !dir.trim().is_empty()).map_or_else(|| format!("{home}/{PI_SESSIONS}"), str::to_owned),
        ),
        _ => None,
    }
}

/// A profile's own folder for its base agent's logs.
pub fn profile_dir(profile_home: &str, base_kind: &str) -> String {
    if base_kind == "claude" { format!("{profile_home}/projects") } else { format!("{profile_home}/sessions") }
}

/// The name a built-in source shows when it has profiles.
pub fn source_name(name: &str, has_profiles: bool, profile_name: &str, main_label: &str) -> String {
    if has_profiles { format!("{name} · {profile_name}") } else { name.to_owned() }
}

/// Whether a log seen before may be read on (unchanged: skip; smaller: rewritten from the start).
pub fn resume_offset(prev_size: u64, prev_offset: u64, size: u64, same_stamp: bool) -> Option<u64> {
    if same_stamp {
        return None;
    }
    if size >= prev_offset && size >= prev_size { Some(prev_offset) } else { Some(0) }
}

/// Whether a file was touched inside the window.
pub fn is_fresh(mtime_ms: u64, keep_from: u64) -> bool {
    mtime_ms >= keep_from
}

/// A database's change signature: its own file and its WAL.
pub fn db_signature(size: u64, mtime_ms: u64, wal_size: Option<u64>, wal_mtime_ms: Option<u64>) -> String {
    match (wal_size, wal_mtime_ms) {
        (Some(size), Some(mtime)) => format!("{size}:{mtime_ms}|{size}:{mtime}"),
        _ => format!("{size}:{mtime_ms}|-"),
    }
}

/// Whether a WAL signature marks a change against the stored one.
pub fn db_changed(previous: Option<&str>, next: &str) -> bool {
    !next.is_empty() && previous != Some(next)
}

/// A database that is gone has an empty signature.
pub fn db_gone(signature: &str) -> bool {
    signature.is_empty()
}

/// The lines taken from a chunk: how many whole lines, and the carried tail's length.
pub fn split_lines(chunk: &str) -> (usize, usize) {
    let whole = chunk.matches('\n').count();
    let tail = chunk.len() - chunk.rfind('\n').map_or(0, |at| at + 1);
    (whole, tail)
}

/// The offset after the lines taken from a chunk that started at `offset`.
pub fn advance_offset(offset: u64, chunk_len: usize, tail_len: usize) -> u64 {
    offset + (chunk_len.saturating_sub(tail_len)) as u64
}

/// Whether a carried tail can be taken now (it parses) or is still being written.
pub fn tail_is_complete(tail: &str) -> bool {
    serde_json::from_str::<Value>(tail).is_ok()
}

/// Whether the walk has to yield to the event loop.
pub fn should_yield(since_yield: usize) -> bool {
    since_yield >= YIELD_EVERY
}

/// A source row for the card.
pub fn source_row(id: &str, name: &str, kind: &str, dir: &str) -> Value {
    json!({"id": id, "name": name, "kind": kind, "dir": dir, "database": is_db(kind)})
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(sources: usize, logs: usize, dbs: usize) -> Vec<(&'static str, String)> {
    vec![
        ("sources", count_label(sources)),
        ("logs", count_label(logs)),
        ("databases", count_label(dbs)),
        ("keep", count_label(KEEP_DAYS as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_and_markers() {
        assert_eq!(CHUNK, 1_048_576);
        assert_eq!(YIELD_EVERY, 8_388_608);
        assert_eq!(LOG_KINDS.len(), 5);
        assert_eq!(DB_KINDS.len(), 2);
        assert_eq!(KEEP_DAYS, 31);
        assert!(is_db("opencode"));
        assert!(is_db("copilot"));
        assert!(!is_db("claude"));
        assert!(is_log("claude"));
        assert!(is_log("gemini"));
        assert!(!is_log("copilot"));
        assert_eq!(markers("codex").len(), 3);
        assert_eq!(markers("unknown").len(), 0);
        assert!(line_wanted("{\"usage\":{}}", "claude"));
        assert!(!line_wanted("{\"other\":1}", "claude"));
        assert!(line_wanted("{\"token_count\":1}", "codex"));
        assert!(line_wanted("{\"turn_completed\":true}", "grok"));
        assert!(is_log_file("claude", "/a/b.jsonl"));
        assert!(!is_log_file("claude", "/a/b.json"));
        assert!(is_log_file("grok", "/a/updates.jsonl"));
        assert!(!is_log_file("grok", "/a/events.jsonl"));
        assert!(is_log_file("gemini", "/a/chats/session-1.jsonl"));
        assert!(is_log_file("gemini", "C:\\a\\chats\\s.json"));
        assert!(!is_log_file("gemini", "/a/other.json"));
        assert!(!is_log_file("pi", "/a/b.json"));
        assert!(is_gemini_json("/a/session.json"));
        assert!(!is_gemini_json("/a/session.jsonl"));
    }

    #[test]
    fn folders() {
        assert_eq!(
            source_dir("claude-code", "/home/a", None, None, None, None).as_deref(),
            Some("/home/a/.claude/projects")
        );
        assert_eq!(source_dir("codex", "/home/a", None, None, None, None).as_deref(), Some("/home/a/.codex/sessions"));
        assert_eq!(source_dir("grok", "/home/a", None, None, None, None).as_deref(), Some("/home/a/.grok/sessions"));
        assert_eq!(source_dir("grok", "/home/a", Some("/g"), None, None, None).as_deref(), Some("/g/sessions"));
        assert_eq!(
            source_dir("opencode", "/home/a", None, None, None, None).as_deref(),
            Some("/home/a/.local/share/opencode")
        );
        assert_eq!(source_dir("opencode", "/home/a", None, Some("/d1,/d2"), None, None).as_deref(), Some("/d1"));
        assert_eq!(source_dir("opencode", "/home/a", None, None, Some("/xdg"), None).as_deref(), Some("/xdg/opencode"));
        assert_eq!(source_dir("copilot", "/home/a", None, None, None, None).as_deref(), Some("/home/a/.copilot"));
        assert_eq!(source_dir("gemini", "/home/a", None, None, None, None).as_deref(), Some("/home/a/.gemini/tmp"));
        assert_eq!(source_dir("pi", "/home/a", None, None, None, None).as_deref(), Some("/home/a/.pi/agent/sessions"));
        assert_eq!(source_dir("pi", "/home/a", None, None, None, Some("/p")).as_deref(), Some("/p"));
        assert_eq!(source_dir("other", "/home/a", None, None, None, None), None);
        assert_eq!(profile_dir("/prof", "claude"), "/prof/projects");
        assert_eq!(profile_dir("/prof", "codex"), "/prof/sessions");
        assert_eq!(source_name("Claude Code", true, "Work", "Main"), "Claude Code · Work");
        assert_eq!(source_name("Claude Code", false, "Work", "Main"), "Claude Code");
    }

    #[test]
    fn reading_on() {
        assert_eq!(resume_offset(100, 100, 100, true), None);
        assert_eq!(resume_offset(100, 80, 200, false), Some(80));
        assert_eq!(resume_offset(100, 100, 200, false), Some(100));
        assert_eq!(resume_offset(200, 150, 100, false), Some(0));
        assert_eq!(resume_offset(100, 150, 90, false), Some(0));
        assert!(is_fresh(100, 100));
        assert!(!is_fresh(99, 100));
        assert_eq!(db_signature(10, 20, Some(5), Some(6)), "10:20|5:6");
        assert_eq!(db_signature(10, 20, None, None), "10:20|-");
        assert!(db_changed(None, "10:20|-"));
        assert!(!db_changed(Some("10:20|-"), "10:20|-"));
        assert!(!db_changed(Some("x"), ""));
        assert!(db_gone(""));
        assert!(!db_gone("x"));
    }

    #[test]
    fn chunks() {
        assert_eq!(split_lines("a\nb\nc"), (2, 1));
        assert_eq!(split_lines("a\nb\n"), (2, 0));
        assert_eq!(split_lines(""), (0, 0));
        assert_eq!(advance_offset(10, 10, 3), 17);
        assert_eq!(advance_offset(10, 10, 0), 20);
        assert_eq!(advance_offset(10, 5, 9), 10);
        assert!(tail_is_complete("{\"a\":1}"));
        assert!(!tail_is_complete("{\"a\":"));
        assert!(should_yield(YIELD_EVERY));
        assert!(!should_yield(YIELD_EVERY - 1));
        let row = source_row("claude-code", "Claude Code", "claude", "/p");
        assert_eq!(row["database"], false);
        assert_eq!(source_row("opencode", "OpenCode", "opencode", "/o")["database"], true);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(3, 2, 1).len(), 4);
    }
}
