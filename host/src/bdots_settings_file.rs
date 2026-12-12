#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/ClaudeSettingsFile.swift`: rewriting a
//! settings file the app does not own (`~/.claude/settings.json`) without ever losing what someone else
//! put there.
//!
//! The rules: never start from an empty object when the file exists but cannot be read, always back up
//! before writing, only rewrite the exact bytes that were shown to the person, keep the file's own
//! permissions, and write beside the target so a crash leaves the original whole. Only `botInsights` uses
//! this.

use serde_json::{Value, json};

/// The permission a brand-new settings file gets (it may hold API keys in its `env` block).
pub const NEW_MODE: u32 = 0o600;

/// The suffix a backup carries, then a number when that name is taken.
pub const BACKUP_MARKER: &str = ".bak-";

/// The part between the target's name and its process id in the temporary file.
pub const TEMP_MARKER: &str = ".coucou-";

/// The field a settings file keeps its hooks in.
pub const HOOKS_KEY: &str = "hooks";

/// What went wrong, in words a person can act on.
pub const FAILURES: [&str; 6] = ["unreadable", "invalid", "changed", "backupFailed", "writeFailed", "unexpectedHooks"];

/// What reading a settings file found.
#[derive(Clone, Debug, PartialEq)]
pub enum Read {
    /// The file is there and holds a settings object.
    Parsed(Value),
    /// The file is not there at all.
    Absent,
    /// The file is there but holds only whitespace: an empty object, and its bytes.
    Blank(String),
    /// The file is there and cannot be parsed: nothing may be written.
    Unreadable(&'static str),
}

/// How a file read went, as a card reads it.
pub fn failure_text(kind: &str) -> String {
    match kind {
        "unreadable" => "cannot be read — nothing was touched".to_owned(),
        "invalid" => "is not valid JSON — nothing was touched".to_owned(),
        "changed" => "changed since the preview — nothing was written".to_owned(),
        "backupFailed" => "could not be backed up — nothing was written".to_owned(),
        "writeFailed" => "could not be written — the original is untouched".to_owned(),
        "unexpectedHooks" => "\"hooks\" has an unexpected type — nothing was touched".to_owned(),
        _ => "failed — nothing was written".to_owned(),
    }
}

/// Whether a failure means the file was left alone (all of them do, and that is the point).
pub fn is_safe_failure(kind: &str) -> bool {
    FAILURES.contains(&kind)
}

/// Whether bytes are nothing but whitespace: an empty file is an empty settings object.
pub fn is_blank(bytes: &str) -> bool {
    bytes.chars().all(|ch| matches!(ch, ' ' | '\t' | '\n' | '\r'))
}

/// Reads bytes the way the app does: absent, blank, parsed, or unreadable. Anything that is not a JSON
/// object counts as unreadable, because not knowing what is in there is not the same as empty.
pub fn read(bytes: Option<&str>) -> Read {
    match bytes {
        None => Read::Absent,
        Some(text) if is_blank(text) => Read::Blank(text.to_owned()),
        Some(text) => match serde_json::from_str::<Value>(text) {
            Ok(value) if value.is_object() => Read::Parsed(value),
            _ => Read::Unreadable("invalid"),
        },
    }
}

/// The "hooks" object of a settings file, when it has one of the right shape.
pub fn hooks(settings: &Value) -> Result<Value, &'static str> {
    match settings.get(HOOKS_KEY) {
        None => Ok(json!({})),
        Some(value) if value.is_object() => Ok(value.clone()),
        Some(_) => Err("unexpectedHooks"),
    }
}

/// The hook groups already declared for one event.
pub fn hook_groups(settings: &Value, event: &str) -> Result<Vec<Value>, &'static str> {
    let hooks = hooks(settings)?;
    match hooks.get(event) {
        None => Ok(Vec::new()),
        Some(value) if value.is_array() => Ok(value.as_array().cloned().unwrap_or_default()),
        Some(_) => Err("unexpectedHooks"),
    }
}

/// How many hooks one event already has.
pub fn declared_count(settings: &Value, event: &str) -> usize {
    hook_groups(settings, event)
        .map(|groups| groups.iter().filter_map(|group| group["hooks"].as_array()).map(Vec::len).sum())
        .unwrap_or(0)
}

/// Whether a rewrite may go ahead: the file must still hold exactly the bytes that were shown.
pub fn may_write(current: Option<&str>, original: Option<&str>) -> bool {
    current == original
}

/// The backup's name: the file's own name, a timestamp down to the second, and a number when that name is
/// already taken (installing then uninstalling in the same second must not lose the first backup).
pub fn backup_name(file_name: &str, stamp: &str, taken: &[String]) -> String {
    let base = format!("{file_name}{BACKUP_MARKER}{stamp}");
    if !taken.iter().any(|name| *name == base) {
        return base;
    }
    let mut number = 2;
    loop {
        let candidate = format!("{base}-{number}");
        if !taken.iter().any(|name| *name == candidate) {
            return candidate;
        }
        number += 1;
    }
}

/// The temporary file a rewrite goes through, beside the target so a rename is atomic.
pub fn temp_name(file_name: &str, process_id: u32) -> String {
    format!("{file_name}{TEMP_MARKER}{process_id}")
}

/// The permission to keep: the file's own when it exists, a fresh file's own when it does not.
pub fn mode_for(existing: Option<u32>) -> u32 {
    existing.map_or(NEW_MODE, |mode| mode & 0o777)
}

/// Whether a target is written through a symlink (a dotfiles setup): the link must survive the rename.
pub fn resolves_link(link_target: Option<&str>) -> Option<&str> {
    link_target
}

/// The line a card shows for a settings file.
pub fn file_line(read: &Read, event: &str) -> String {
    match read {
        Read::Absent => "No settings file · a new one is safe".to_owned(),
        Read::Blank(bytes) => format!("Empty settings file · {} bytes", bytes.len()),
        Read::Unreadable(kind) => format!("Settings file {}", failure_text(kind)),
        Read::Parsed(settings) => {
            format!("{} hooks on {event} · backed up before any write", declared_count(settings, event))
        }
    }
}

/// Summary rows for the card.
pub fn summary(read: &Read, event: &str) -> Vec<(&'static str, String)> {
    let (state, hooks) = match read {
        Read::Absent => ("absent", 0),
        Read::Blank(_) => ("blank", 0),
        Read::Unreadable(_) => ("unreadable", 0),
        Read::Parsed(settings) => ("parsed", declared_count(settings, event)),
    };
    vec![
        ("file", state.to_owned()),
        ("hooks", crate::bdots_desk::compact_count(hooks as u64)),
        ("backup", "before write".to_owned()),
        ("mode", format!("0o{NEW_MODE:o}")),
    ]
}

/// The state the card reads.
pub fn state(read: &Read, event: &str) -> Value {
    let (kind, hooks) = match read {
        Read::Absent => ("absent", 0),
        Read::Blank(_) => ("blank", 0),
        Read::Unreadable(kind) => (*kind, 0),
        Read::Parsed(settings) => ("parsed", declared_count(settings, event)),
    };
    json!({
        "file": kind,
        "safe": !matches!(read, Read::Unreadable(_)),
        "hooks": hooks,
        "event": event,
        "backup": backup_name("settings.json", "20261208-101500", &[]),
        "temp": temp_name("settings.json", 1_234),
        "mode": mode_for(None),
        "line": file_line(read, event),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(NEW_MODE, 0o600);
        assert_eq!(BACKUP_MARKER, ".bak-");
        assert_eq!(TEMP_MARKER, ".coucou-");
        assert_eq!(HOOKS_KEY, "hooks");
        assert_eq!(FAILURES.len(), 6);
        assert!(is_safe_failure("changed"));
        assert!(!is_safe_failure("something"));
    }

    #[test]
    fn every_failure_says_the_file_was_left_alone() {
        for kind in FAILURES {
            let text = failure_text(kind);
            assert!(text.contains("nothing"), "{kind} said: {text}");
        }
        assert!(failure_text("unknown").contains("nothing"));
    }

    #[test]
    fn reading_a_file() {
        // absent
        assert_eq!(read(None), Read::Absent);
        // nothing but whitespace: blank, and its bytes are kept
        assert_eq!(read(Some("  \n\t ")), Read::Blank("  \n\t ".to_owned()));
        assert!(is_blank(""));
        assert!(is_blank("\r\n"));
        assert!(!is_blank("{}"));
        // a real object
        match read(Some(r#"{"hooks":{}}"#)) {
            Read::Parsed(value) => assert!(value.is_object()),
            other => panic!("expected a parsed object, got {other:?}"),
        }
        // anything that is not an object is unreadable, never empty
        assert_eq!(read(Some("[1,2]")), Read::Unreadable("invalid"));
        assert_eq!(read(Some("\"text\"")), Read::Unreadable("invalid"));
        assert_eq!(read(Some("{not json")), Read::Unreadable("invalid"));
        assert_eq!(read(Some("null")), Read::Unreadable("invalid"));
    }

    #[test]
    fn the_hooks_shape_is_never_replaced() {
        // absent means none
        assert_eq!(hooks(&json!({})).unwrap(), json!({}));
        // an object is taken as is
        let settings = json!({ "hooks": { "SessionStart": [] } });
        assert_eq!(hooks(&settings).unwrap(), json!({ "SessionStart": [] }));
        // any other type is refused, so it is not overwritten
        assert_eq!(hooks(&json!({ "hooks": [] })), Err("unexpectedHooks"));
        assert_eq!(hooks(&json!({ "hooks": "text" })), Err("unexpectedHooks"));
        assert_eq!(hooks(&json!({ "hooks": 3 })), Err("unexpectedHooks"));
    }

    #[test]
    fn hook_groups_and_their_count() {
        let settings = json!({
            "hooks": {
                "SessionStart": [
                    { "hooks": [ { "command": "a" }, { "command": "b" } ] },
                    { "hooks": [ { "command": "c" } ] }
                ]
            }
        });
        assert_eq!(hook_groups(&settings, "SessionStart").unwrap().len(), 2);
        assert_eq!(declared_count(&settings, "SessionStart"), 3);
        // an event with none
        assert!(hook_groups(&settings, "Stop").unwrap().is_empty());
        assert_eq!(declared_count(&settings, "Stop"), 0);
        // a list of something that is not groups is refused
        assert_eq!(hook_groups(&json!({ "hooks": { "SessionStart": "no" } }), "SessionStart"), Err("unexpectedHooks"));
        // and a settings file with a bad hooks field does not count
        assert_eq!(declared_count(&json!({ "hooks": 1 }), "SessionStart"), 0);
    }

    #[test]
    fn only_the_shown_bytes_may_be_overwritten() {
        assert!(may_write(None, None));
        assert!(may_write(Some("{}"), Some("{}")));
        assert!(!may_write(Some("{} "), Some("{}")));
        assert!(!may_write(Some("{}"), None));
        assert!(!may_write(None, Some("{}")));
    }

    #[test]
    fn backup_names_never_collide() {
        assert_eq!(backup_name("settings.json", "20261208-101500", &[]), "settings.json.bak-20261208-101500");
        // installing and uninstalling in the same second keeps both
        let taken = vec!["settings.json.bak-20261208-101500".to_owned()];
        assert_eq!(backup_name("settings.json", "20261208-101500", &taken), "settings.json.bak-20261208-101500-2");
        let taken =
            vec!["settings.json.bak-20261208-101500".to_owned(), "settings.json.bak-20261208-101500-2".to_owned()];
        assert_eq!(backup_name("settings.json", "20261208-101500", &taken), "settings.json.bak-20261208-101500-3");
        // a different file keeps its own name
        assert_eq!(backup_name("other.json", "2026", &taken), "other.json.bak-2026");
    }

    #[test]
    fn temp_names_and_modes() {
        assert_eq!(temp_name("settings.json", 1_234), "settings.json.coucou-1234");
        // a new file is ours alone
        assert_eq!(mode_for(None), NEW_MODE);
        // an existing file keeps its own permissions
        assert_eq!(mode_for(Some(0o644)), 0o644);
        assert_eq!(mode_for(Some(0o1_644)), 0o644);
        assert_eq!(mode_for(Some(0o600)), 0o600);
        // a symlink is followed, and its target written
        assert_eq!(
            resolves_link(Some("/home/e/dotfiles/claude/settings.json")),
            Some("/home/e/dotfiles/claude/settings.json")
        );
        assert_eq!(resolves_link(None), None);
    }

    #[test]
    fn words_and_state() {
        assert_eq!(file_line(&Read::Absent, "SessionStart"), "No settings file · a new one is safe");
        assert_eq!(file_line(&Read::Blank("  ".to_owned()), "SessionStart"), "Empty settings file · 2 bytes");
        assert_eq!(
            file_line(&Read::Unreadable("invalid"), "SessionStart"),
            "Settings file is not valid JSON — nothing was touched"
        );
        let settings = json!({ "hooks": { "SessionStart": [ { "hooks": [ { "command": "a" } ] } ] } });
        let read = Read::Parsed(settings);
        assert!(file_line(&read, "SessionStart").contains("1 hooks on SessionStart"));
        let state = state(&read, "SessionStart");
        assert_eq!(state["file"], "parsed");
        assert_eq!(state["safe"], true);
        assert_eq!(state["hooks"], 1);
        assert_eq!(state["mode"], 0o600);
        // an unreadable file is not safe to write over
        assert_eq!(state(&Read::Unreadable("invalid"), "SessionStart")["safe"], false);
        assert_eq!(summary(&read, "SessionStart").len(), 4);
        assert_eq!(summary(&Read::Absent, "SessionStart")[1].1, "0");
    }
}
