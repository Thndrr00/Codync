#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/CoucouKit/TurnSnapshot.swift`: what a finished turn
//! records — the files it touched and their diff, the actions it ran — and how the record is named.
//!
//! A diff arrives as hunks; they are laid out with a gap line between them, every line is cut to four hundred
//! characters, and a file that would pass the line budget says it was truncated. The record is named after
//! its pill, so the same turn can be found again from the name alone. Only `botInsights` uses this.
//!
//! `bdots_turn_archive` keeps the turns; this describes the one being written.

use serde_json::{Value, json};

/// How much of a diff line is kept.
pub const MAX_LINE_CHARS: usize = 400;

/// The record kinds, and the prefix each gives its name.
pub const RECORDS: [&str; 2] = ["turn", "service"];

/// The kinds a diff line may have.
pub const LINE_KINDS: [&str; 4] = ["context", "added", "removed", "gap"];

/// One line of a file's diff.
#[derive(Clone, Debug, PartialEq)]
pub struct DiffLine {
    pub kind: String,
    pub text: String,
}

/// One file a turn touched.
#[derive(Clone, Debug, PartialEq)]
pub struct TurnFile {
    pub path: String,
    pub added: i64,
    pub removed: i64,
    pub is_new: bool,
    pub lines: Vec<DiffLine>,
    pub truncated: bool,
}

/// One action a turn ran.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    /// "Bash", "Edit", "Read"…
    pub tool: String,
    /// The command, the file or the pattern.
    pub summary: String,
    pub failed: bool,
}

/// The name a record is stored under: "turn-<pill>", "service-<pill>".
pub fn record_name(kind: &str, pill: &str) -> String {
    format!("{kind}-{pill}")
}

/// The pill a record name belongs to, when the name is of that kind.
pub fn pill_from_record<'a>(kind: &str, name: &'a str) -> Option<&'a str> {
    let prefix = format!("{kind}-");
    name.strip_prefix(prefix.as_str()).filter(|pill| !pill.is_empty())
}

/// The file name of a path, without its folders.
pub fn file_name(path: &str) -> &str {
    path.rsplit(|ch: char| ch == '/' || ch == '\\').next().unwrap_or(path)
}

/// Whether a kind is one a diff line may have.
pub fn is_line_kind(kind: &str) -> bool {
    LINE_KINDS.contains(&kind)
}

/// A text cut to a number of characters.
fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max { text.to_owned() } else { text.chars().take(max).collect() }
}

/// A diff line cut to the limit.
pub fn clip_line(text: &str) -> String {
    clip(text, MAX_LINE_CHARS)
}

/// The lines of a diff: hunks with a gap between them, cut to the budget.
pub fn diff_lines(hunks: &[Vec<(String, String)>], max: usize) -> (Vec<DiffLine>, bool) {
    let mut lines: Vec<DiffLine> = Vec::new();
    let mut truncated = false;
    for (index, hunk) in hunks.iter().enumerate() {
        if index > 0 {
            lines.push(DiffLine { kind: "gap".to_owned(), text: String::new() });
        }
        for (kind, text) in hunk {
            if lines.len() >= max {
                truncated = true;
                break;
            }
            let kind = if is_line_kind(kind) { kind.clone() } else { "context".to_owned() };
            lines.push(DiffLine { kind, text: clip_line(text) });
        }
        if truncated {
            break;
        }
    }
    (lines, truncated)
}

/// The lines added and removed by a set of files.
pub fn totals(files: &[TurnFile]) -> (i64, i64) {
    files.iter().fold((0, 0), |(added, removed), file| (added + file.added, removed + file.removed))
}

/// How many files a turn actually changed.
pub fn changed_files(files: &[TurnFile]) -> usize {
    files.iter().filter(|file| file.added + file.removed > 0).count()
}

/// How many of the files are new.
pub fn new_files(files: &[TurnFile]) -> usize {
    files.iter().filter(|file| file.is_new).count()
}

/// The file that changed the most lines.
pub fn largest_file(files: &[TurnFile]) -> Option<&TurnFile> {
    files.iter().max_by_key(|file| file.added + file.removed)
}

/// How much of a turn's change one file holds, from 0 to 1.
pub fn file_share(file: &TurnFile, files: &[TurnFile]) -> f64 {
    let (added, removed) = totals(files);
    let total = added + removed;
    if total <= 0 {
        return 0.0;
    }
    (file.added + file.removed) as f64 / total as f64
}

/// How many diff lines a turn holds.
pub fn line_count(files: &[TurnFile]) -> usize {
    files.iter().map(|file| file.lines.len()).sum()
}

/// How an action reads: its tool, its summary, and whether it failed.
pub fn action_line(action: &Action) -> String {
    let line = format!("{} · {}", action.tool, action.summary);
    if action.failed { format!("{line} · failed") } else { line }
}

/// How many actions failed.
pub fn failed_actions(actions: &[Action]) -> usize {
    actions.iter().filter(|action| action.failed).count()
}

/// The line a card shows for the files: "2 files +120 -40".
pub fn files_line(files: &[TurnFile]) -> String {
    let changed = changed_files(files);
    if changed == 0 {
        return "No file changed".to_owned();
    }
    let (added, removed) = totals(files);
    format!("{} +{added} -{removed}", crate::bdots_voice_answer::plural(changed, "file", "files"))
}

/// The line a card shows for the whole turn.
pub fn turn_line(prompt: &str, files: &[TurnFile], actions: &[Action]) -> String {
    let prompt = clip(prompt.trim(), 80);
    let failed = failed_actions(actions);
    let tail = if failed == 0 { files_line(files) } else { format!("{} · {failed} failed", files_line(files)) };
    if prompt.is_empty() { tail } else { format!("{prompt} · {tail}") }
}

/// Summary rows for the card.
pub fn summary(files: &[TurnFile], actions: &[Action]) -> Vec<(&'static str, String)> {
    let (added, removed) = totals(files);
    vec![
        ("files", changed_files(files).to_string()),
        ("added", added.to_string()),
        ("removed", removed.to_string()),
        ("new", new_files(files).to_string()),
        ("actions", actions.len().to_string()),
    ]
}

/// The state the card reads.
pub fn view(prompt: &str, pill: &str, files: &[TurnFile], actions: &[Action]) -> Value {
    let (added, removed) = totals(files);
    json!({
        "record": record_name("turn", pill),
        "prompt": clip(prompt.trim(), 120),
        "files": changed_files(files),
        "new": new_files(files),
        "added": added,
        "removed": removed,
        "lines": line_count(files),
        "largest": largest_file(files).map(|file| file_name(&file.path)),
        "failed": failed_actions(actions),
        "line": turn_line(prompt, files, actions),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, added: i64, removed: i64) -> TurnFile {
        TurnFile { path: path.to_owned(), added, removed, is_new: false, lines: Vec::new(), truncated: false }
    }

    fn action(tool: &str, summary: &str, failed: bool) -> Action {
        Action { tool: tool.to_owned(), summary: summary.to_owned(), failed }
    }

    #[test]
    fn constants() {
        assert_eq!(MAX_LINE_CHARS, 400);
        assert_eq!(RECORDS, ["turn", "service"]);
        assert_eq!(LINE_KINDS, ["context", "added", "removed", "gap"]);
    }

    #[test]
    fn the_record_names() {
        assert_eq!(record_name("turn", "alpha"), "turn-alpha");
        assert_eq!(record_name("service", "github"), "service-github");
        assert_eq!(pill_from_record("turn", "turn-alpha"), Some("alpha"));
        assert_eq!(pill_from_record("turn", "service-github"), None);
        assert_eq!(pill_from_record("service", "service-github"), Some("github"));
        // a bare prefix names no pill
        assert_eq!(pill_from_record("turn", "turn-"), None);
        assert_eq!(pill_from_record("turn", "alpha"), None);
    }

    #[test]
    fn the_file_names() {
        assert_eq!(file_name("src/main.rs"), "main.rs");
        assert_eq!(file_name("C:\\work\\app.ts"), "app.ts");
        assert_eq!(file_name("main.rs"), "main.rs");
        assert_eq!(file_name(""), "");
    }

    #[test]
    fn the_lines_of_a_diff() {
        let hunks = vec![
            vec![("context".to_owned(), "fn main() {".to_owned()), ("added".to_owned(), "    run();".to_owned())],
            vec![("removed".to_owned(), "    old();".to_owned())],
        ];
        let (lines, truncated) = diff_lines(&hunks, 100);
        assert!(!truncated);
        assert_eq!(lines.len(), 4);
        // hunks are separated by a gap
        assert_eq!(lines[2].kind, "gap");
        assert_eq!(lines[2].text, "");
        assert_eq!(lines[3].kind, "removed");
        // an unknown kind reads as context
        let (lines, _) = diff_lines(&[vec![("moved".to_owned(), "x".to_owned())]], 10);
        assert_eq!(lines[0].kind, "context");
        // an empty diff has no lines
        assert!(diff_lines(&[], 10).0.is_empty());
    }

    #[test]
    fn a_budget_cuts_the_diff() {
        let hunk: Vec<(String, String)> = (0..10).map(|index| ("added".to_owned(), format!("line {index}"))).collect();
        let (lines, truncated) = diff_lines(&[hunk], 4);
        assert!(truncated);
        assert_eq!(lines.len(), 4);
        // and a line is never longer than the limit
        let long = vec![vec![("added".to_owned(), "x".repeat(MAX_LINE_CHARS + 50))]];
        let (lines, _) = diff_lines(&long, 10);
        assert_eq!(lines[0].text.chars().count(), MAX_LINE_CHARS);
        assert!(!is_line_kind("moved"));
        assert!(is_line_kind("gap"));
    }

    #[test]
    fn the_totals_and_the_files() {
        let files = vec![file("a.rs", 10, 2), file("b.rs", 0, 0), file("c.rs", 5, 5)];
        assert_eq!(totals(&files), (15, 7));
        assert_eq!(changed_files(&files), 2);
        assert_eq!(new_files(&files), 0);
        // the file that changed the most lines
        assert_eq!(largest_file(&files).unwrap().path, "c.rs");
        assert!(largest_file(&[]).is_none());
        // its share of the change
        let largest = largest_file(&files).unwrap();
        assert!((file_share(largest, &files) - 10.0 / 22.0).abs() < 1e-9);
        assert_eq!(file_share(&files[1], &files), 0.0);
        assert_eq!(file_share(&file("x", 0, 0), &[file("y", 0, 0)]), 0.0);
    }

    #[test]
    fn the_lines_of_a_turn() {
        let files = vec![file("a.rs", 100, 0), file("b.rs", 20, 40)];
        assert_eq!(files_line(&files), "2 files +120 -40");
        // one file reads in the singular
        assert_eq!(files_line(&[file("a.rs", 1, 0)]), "1 file +1 -0");
        assert_eq!(files_line(&[file("a.rs", 0, 0)]), "No file changed");
        assert_eq!(files_line(&[]), "No file changed");

        let actions = vec![action("Bash", "npm test", false), action("Edit", "src/main.rs", true)];
        assert_eq!(action_line(&actions[0]), "Bash · npm test");
        assert_eq!(action_line(&actions[1]), "Edit · src/main.rs · failed");
        assert_eq!(failed_actions(&actions), 1);
        assert_eq!(failed_actions(&[]), 0);
        assert_eq!(turn_line("add a test", &files, &actions), "add a test · 2 files +120 -40 · 1 failed");
        assert_eq!(turn_line("   ", &files, &[action("Read", "x", false)]), "2 files +120 -40");
    }

    #[test]
    fn the_state() {
        let files = vec![TurnFile {
            is_new: true,
            lines: vec![DiffLine { kind: "added".to_owned(), text: "x".to_owned() }],
            ..file("a.rs", 3, 0)
        }];
        let actions = vec![action("Bash", "ls", false)];
        let state = view("fix the bug", "alpha", &files, &actions);
        assert_eq!(state["record"], "turn-alpha");
        assert_eq!(state["prompt"], "fix the bug");
        assert_eq!(state["files"], 1);
        assert_eq!(state["new"], 1);
        assert_eq!(state["added"], 3);
        assert_eq!(state["removed"], 0);
        assert_eq!(state["lines"], 1);
        assert_eq!(state["largest"], "a.rs");
        assert_eq!(state["failed"], 0);
        assert_eq!(state["line"], "fix the bug · 1 file +3 -0");
        assert_eq!(summary(&files, &actions).len(), 5);
        assert_eq!(summary(&files, &actions)[2].1, "0");
        assert_eq!(line_count(&files), 1);
    }
}
