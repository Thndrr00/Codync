//! The files a bot reported touching, most recent last, so a link that names only a file opens the
//! file the bot itself wrote even when it sits outside the bot's workspace (openbot triage-20466).
//!
//! Only paths a finished tool call carried (`diffs` or `locations`) enter here: never a path read
//! from a message, a page or another agent's text.

use crate::hub::Hub;
use serde_json::Value;
use std::path::Path;

/// How many paths a bot keeps. Old ones fall out; the newest use of a path moves it to the end.
pub const MAX_PATHS: usize = 200;

/// The kv row holding one bot's paths, as a JSON array.
pub(crate) fn key(bot: &str) -> String {
    format!("file-paths:{bot}")
}

/// The bot's paths, oldest first. A missing or unreadable row is an empty history: it never
/// becomes a reason to refuse work.
pub fn load(hub: &Hub, bot: &str) -> Vec<String> {
    hub.store.kv_get(&key(bot)).and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok()).unwrap_or_default()
}

/// Adds the paths one finished tool call reported, dropping repeats so the newest use is last and
/// keeping only [`MAX_PATHS`]. Pure part: [`trimmed`].
pub fn record(hub: &Hub, bot: &str, paths: impl IntoIterator<Item = String>) {
    let added: Vec<String> = paths.into_iter().collect();
    if added.is_empty() {
        return;
    }
    let all = trimmed(load(hub, bot), added);
    if let Err(error) = hub.store.kv_set(&key(bot), &Value::from(all).to_string()) {
        tracing::warn!(bot = %bot, error = format!("{error:#}"), "couldn't keep the files the bot touched");
    }
}

/// `known` plus `added`, without repeats, `added` last, cut to the newest [`MAX_PATHS`]. Pure.
pub fn trimmed(known: Vec<String>, added: Vec<String>) -> Vec<String> {
    let mut all: Vec<String> = known;
    for path in added {
        let path = path.trim().to_owned();
        if path.is_empty() {
            continue;
        }
        all.retain(|seen| seen != &path);
        all.push(path);
    }
    let over = all.len().saturating_sub(MAX_PATHS);
    all.drain(..over);
    all
}

/// The files one tool call reported, kept once it completes and only then. A call already completed
/// (an update that repeats it) adds nothing.
pub(super) fn track(hub: &Hub, bot: &str, data: &Value, was_completed: bool) {
    if data["status"] == "completed" && !was_completed {
        record(hub, bot, paths_in(data));
    }
}

/// Every absolute path a tool call's data reports: its `diffs` and `locations`.
pub(super) fn paths_in(data: &Value) -> Vec<String> {
    ["diffs", "locations"]
        .into_iter()
        .filter_map(|key| data[key].as_array())
        .flatten()
        .filter_map(|item| item["path"].as_str())
        .filter(|path| Path::new(path).is_absolute())
        .map(str::to_owned)
        .collect()
}

/// The path in `paths` whose file name is `name`, newest first; `None` when `name` isn't a bare
/// file name or no reported path ends in it. Pure, so the rule is testable without a host: only a
/// bare name is resolved, never a path or anything that looks like one.
pub fn resolve_in(paths: &[String], name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains(':') {
        return None;
    }
    // A name that isn't UTF-8 can't match a reported path, which is a `String` to begin with.
    let wanted = Path::new(name).file_name()?.to_str()?;
    paths.iter().rev().find(|path| Path::new(path).file_name().and_then(|file| file.to_str()) == Some(wanted)).cloned()
}

/// The path the bot last reported under `name` (see [`resolve_in`]).
pub fn resolve(hub: &Hub, bot: &str, name: &str) -> Option<String> {
    resolve_in(&load(hub, bot), name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bare_file_name_resolves_and_the_newest_match_wins() {
        let paths = vec![
            "/work/app/src/main.rs".to_owned(),
            "/notes/trip.md".to_owned(),
            "/work/vendor/trip.md".to_owned(),
        ];
        assert_eq!(resolve_in(&paths, "main.rs").as_deref(), Some("/work/app/src/main.rs"));
        assert_eq!(resolve_in(&paths, "trip.md").as_deref(), Some("/work/vendor/trip.md"), "the newest use wins");
        assert_eq!(resolve_in(&paths, "gone.md"), None);
        assert_eq!(resolve_in(&paths, "src/main.rs"), None, "a path is not a bare name");
        assert_eq!(resolve_in(&paths, "/notes/trip.md"), None, "an absolute path is not a bare name");
        assert_eq!(resolve_in(&paths, ".\\trip.md"), None, "a drive-relative path is not a bare name");
        assert_eq!(resolve_in(&paths, "  "), None);
    }

    #[test]
    fn a_history_keeps_the_newest_entries_once() {
        let known = vec!["/a.rs".to_owned(), "/b.rs".to_owned()];
        assert_eq!(trimmed(known.clone(), vec!["/a.rs".to_owned()]), ["/b.rs", "/a.rs"], "a repeat moves to the end");
        assert_eq!(trimmed(known.clone(), vec!["  ".to_owned(), "/c.rs".to_owned()]), ["/a.rs", "/b.rs", "/c.rs"]);
        let many: Vec<String> = (0..=MAX_PATHS).map(|i| format!("/f{i}.rs")).collect();
        let kept = trimmed(Vec::new(), many);
        assert_eq!(kept.len(), MAX_PATHS, "the oldest fall out");
        assert_eq!(kept.first().map(String::as_str), Some("/f1.rs"));
        assert_eq!(kept.last().map(String::as_str), Some("/f200.rs"));
    }

    #[test]
    fn only_absolute_reported_paths_are_kept() {
        let data = serde_json::json!({
            "diffs": [{"path": "/work/a.rs"}, {"path": "relative/b.rs"}],
            "locations": [{"path": "/notes/c.md"}, {}],
        });
        assert_eq!(paths_in(&data), ["/work/a.rs", "/notes/c.md"]);
        assert!(paths_in(&serde_json::json!({"title": "Terminal"})).is_empty());
    }
}
