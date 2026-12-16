#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from Coucou's `NotchBuddy/Sources/App/LaunchScript.swift`: starting a new Claude
//! Code session from the notch — the `.command` file a terminal runs, the way each terminal is asked to
//! run it, and how a dropped file is typed into the prompt.
//!
//! The prompt travels in an environment variable, never pasted into the command line, and the shell is
//! the person's own login shell so `claude` is found as in any terminal. Only `botInsights` uses this.
//!
//! `bdots_launch` holds the project list and the drop-target layout; this holds the script itself.

use serde_json::{Value, json};

/// Where the prompt travels: an environment variable, so quoting never reaches the command line.
pub const PROMPT_VAR: &str = "COUCOU_PROMPT";

/// The command that starts a session, with and without a prompt.
pub const START: &str = "claude";
pub const START_WITH_PROMPT: &str = "claude \"$COUCOU_PROMPT\"";

/// What runs the command: the person's login shell, whatever it is.
pub const SHELL_FALLBACK: &str = "${SHELL:-/bin/zsh}";

/// The terminals that can be handed a `.command` file, and those that take arguments.
pub const OPEN_TERMINALS: [&str; 2] = ["com.apple.Terminal", "com.googlecode.iterm2"];

/// A terminal's arguments, the script's path standing in for `%s`.
pub const ARG_TERMINALS: [(&str, &[&str]); 4] = [
    ("com.mitchellh.ghostty", &["-e", "%s"]),
    ("org.alacritty", &["-e", "%s"]),
    ("net.kovidgoyal.kitty", &["%s"]),
    ("com.github.wez.wezterm", &["start", "--", "%s"]),
];

/// The terminal used when nothing better is known.
pub const FALLBACK_TERMINAL: &str = "com.apple.Terminal";

/// The characters a terminal puts a backslash before when a file is dragged onto it.
pub const SPECIAL_CHARS: &str = " ()'\"\\&;|<>*?[]{}$`!#~";

/// How a terminal runs the script.
#[derive(Clone, Debug, PartialEq)]
pub enum Way {
    /// Hand it the `.command` file (Terminal, iTerm2).
    Open,
    /// Start a new instance with these arguments, the script's path in place of `%s`.
    Args(Vec<String>),
}

/// A shell-quoted string: `'it'\''s'` for `it's`.
pub fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// The `.command` file: it removes itself, goes to the project, exports the prompt, and starts Claude
/// Code in the person's login shell. When Claude Code quits the shell stays open in the project.
pub fn script(prompt: &str, folder: &str) -> String {
    let trimmed = prompt.trim();
    let run = if trimmed.is_empty() { START.to_owned() } else { START_WITH_PROMPT.to_owned() };
    let mut out = String::new();
    out.push_str("#!/bin/sh\n");
    out.push_str("rm -f \"$0\"\n");
    out.push_str(&format!("cd {} || exit 1\n", quote(folder)));
    out.push_str(&format!("export {PROMPT_VAR}={}\n", quote(trimmed)));
    out.push_str(&format!("exec \"{SHELL_FALLBACK}\" -lic {}\n", quote(&format!("{run}; exec $SHELL -l"))));
    out
}

/// How a terminal runs the script, or nothing when it cannot be handed a command.
pub fn way(bundle_id: &str) -> Option<Way> {
    if OPEN_TERMINALS.contains(&bundle_id) {
        return Some(Way::Open);
    }
    ARG_TERMINALS
        .iter()
        .find(|(known, _)| *known == bundle_id)
        .map(|(_, args)| Way::Args(args.iter().map(|arg| (*arg).to_owned()).collect()))
}

/// Whether a terminal can run the script at all.
pub fn can_launch(bundle_id: &str) -> bool {
    way(bundle_id).is_some()
}

/// The terminal to use: the last session's when it can run the script, else the first running one that
/// can, else Terminal.
pub fn terminal(last_session: Option<&str>, running: &[String], known: &[String]) -> String {
    if let Some(own) = last_session.filter(|id| can_launch(id)) {
        return own.to_owned();
    }
    known
        .iter()
        .find(|id| running.contains(id) && can_launch(id))
        .cloned()
        .unwrap_or_else(|| FALLBACK_TERMINAL.to_owned())
}

/// What a file dropped on a session types into its prompt: the paths as a terminal writes them when files
/// are dragged on (a backslash before spaces and shell characters), then a space.
pub fn drop_text(paths: &[String]) -> String {
    let escaped: Vec<String> = paths
        .iter()
        .map(|path| {
            path.chars().map(|ch| if SPECIAL_CHARS.contains(ch) { format!("\\{ch}") } else { ch.to_string() }).collect()
        })
        .collect();
    format!("{} ", escaped.join(" "))
}

/// The command line a terminal is started with, the script's path in place of `%s`.
pub fn argv(bundle_id: &str, script_path: &str) -> Option<Vec<String>> {
    match way(bundle_id)? {
        Way::Open => None,
        Way::Args(args) => Some(args.iter().map(|arg| arg.replace("%s", script_path)).collect()),
    }
}

/// Whether a terminal runs the script by being handed the file.
pub fn opens_file(bundle_id: &str) -> bool {
    matches!(way(bundle_id), Some(Way::Open))
}

/// How many files a drop would type.
pub fn dropped_count(paths: &[String]) -> usize {
    paths.iter().filter(|path| !path.is_empty()).count()
}

/// Whether a session starts with a prompt (rather than bare `claude`).
pub fn has_prompt(prompt: &str) -> bool {
    !prompt.trim().is_empty()
}

/// The line a card shows: the terminal chosen and how the script reaches it.
pub fn launch_line(bundle_id: &str) -> String {
    match way(bundle_id) {
        None => format!("{bundle_id} cannot be handed a command"),
        Some(Way::Open) => format!("{bundle_id} runs the .command file"),
        Some(Way::Args(args)) => format!("{bundle_id} is started with {}", args.join(" ")),
    }
}

/// Summary rows for the card.
pub fn summary(prompt: &str, folder: &str, terminal_id: &str) -> Vec<(&'static str, String)> {
    vec![
        ("terminal", crate::bdots_launch::project_name(terminal_id)),
        ("prompt", crate::bdots_desk::compact_count(prompt.trim().len() as u64)),
        ("folder", crate::bdots_launch::project_name(folder)),
        ("way", if matches!(way(terminal_id), Some(Way::Open)) { "file" } else { "args" }.to_owned()),
    ]
}

/// The state the card reads.
pub fn state(prompt: &str, folder: &str, terminal_id: &str, dropped: &[String]) -> Value {
    json!({
        "terminal": terminal_id,
        "canLaunch": can_launch(terminal_id),
        "way": if matches!(way(terminal_id), Some(Way::Open)) { "open" } else { "args" },
        "prompt": prompt.trim(),
        "folder": folder,
        "script": script(prompt, folder),
        "drop": drop_text(dropped),
        "dropped": dropped_count(dropped),
        "line": launch_line(terminal_id),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(PROMPT_VAR, "COUCOU_PROMPT");
        assert_eq!(START, "claude");
        assert_eq!(OPEN_TERMINALS.len(), 2);
        assert_eq!(ARG_TERMINALS.len(), 4);
        assert_eq!(FALLBACK_TERMINAL, "com.apple.Terminal");
        assert!(SPECIAL_CHARS.contains(' '));
        assert!(SPECIAL_CHARS.contains('&'));
    }

    #[test]
    fn quoting_for_the_shell() {
        assert_eq!(quote("plain"), "'plain'");
        // a single quote closes, escapes, and opens again
        assert_eq!(quote("it's"), "'it'\\''s'");
        assert_eq!(quote(""), "''");
        // spaces and dollars stay inside the quotes
        assert_eq!(quote("a b $c"), "'a b $c'");
    }

    #[test]
    fn the_script_with_a_prompt() {
        let s = script("add the tests", "/Users/edwin/Codync");
        assert!(s.starts_with("#!/bin/sh\n"));
        assert!(s.contains("rm -f \"$0\""));
        assert!(s.contains("cd '/Users/edwin/Codync' || exit 1"));
        assert!(s.contains("export COUCOU_PROMPT='add the tests'"));
        assert!(s.contains(START_WITH_PROMPT));
        // the prompt is trimmed before it travels
        assert!(script("  spaced  ", "/tmp").contains("COUCOU_PROMPT='spaced'"));
    }

    #[test]
    fn the_script_without_a_prompt() {
        let s = script("   ", "/tmp/project");
        assert!(s.contains("export COUCOU_PROMPT=''"));
        // no prompt variable on the command line, just claude
        assert!(!s.contains(START_WITH_PROMPT));
        assert!(s.contains(&format!("{START}; exec $SHELL -l")));
    }

    #[test]
    fn the_script_quotes_a_folder_with_a_space() {
        let s = script("go", "/Users/edwin/My Projects");
        assert!(s.contains("cd '/Users/edwin/My Projects'"));
        // a quote in the folder cannot break out
        let tricky = script("go", "/tmp/it's");
        assert!(tricky.contains("cd '/tmp/it'\\''s'"));
    }

    #[test]
    fn how_each_terminal_runs_it() {
        assert_eq!(way("com.apple.Terminal"), Some(Way::Open));
        assert_eq!(way("com.googlecode.iterm2"), Some(Way::Open));
        assert_eq!(way("com.mitchellh.ghostty"), Some(Way::Args(vec!["-e".to_owned(), "%s".to_owned()])));
        assert_eq!(way("net.kovidgoyal.kitty"), Some(Way::Args(vec!["%s".to_owned()])));
        assert_eq!(
            way("com.github.wez.wezterm"),
            Some(Way::Args(vec!["start".to_owned(), "--".to_owned(), "%s".to_owned()]))
        );
        // Warp and cmux cannot be handed a command
        assert_eq!(way("dev.warp.Warp-Stable"), None);
        assert_eq!(way("com.cmuxterm.app"), None);
        assert!(!can_launch("dev.warp.Warp-Stable"));
        assert!(can_launch("com.apple.Terminal"));
    }

    #[test]
    fn the_starting_arguments() {
        assert_eq!(argv("com.apple.Terminal", "/tmp/x.command"), None);
        assert_eq!(
            argv("com.mitchellh.ghostty", "/tmp/x.command"),
            Some(vec!["-e".to_owned(), "/tmp/x.command".to_owned()])
        );
        assert_eq!(
            argv("com.github.wez.wezterm", "/s/x.command"),
            Some(vec!["start".to_owned(), "--".to_owned(), "/s/x.command".to_owned()])
        );
        assert_eq!(argv("dev.warp.Warp-Stable", "/tmp/x"), None);
    }

    #[test]
    fn choosing_the_terminal() {
        let known = ["com.apple.Terminal", "net.kovidgoyal.kitty", "dev.warp.Warp-Stable"];
        let running = vec!["net.kovidgoyal.kitty".to_owned(), "dev.warp.Warp-Stable".to_owned()];
        // the last session's terminal, when it can run the script
        assert_eq!(terminal(Some("net.kovidgoyal.kitty"), &running, &known), "net.kovidgoyal.kitty");
        // a terminal that cannot run it is skipped
        assert_eq!(terminal(Some("dev.warp.Warp-Stable"), &running, &known), "net.kovidgoyal.kitty");
        // nothing known running: Terminal
        assert_eq!(terminal(None, &[], &known), FALLBACK_TERMINAL);
        assert_eq!(terminal(None, &["dev.warp.Warp-Stable".to_owned()], &known), FALLBACK_TERMINAL);
    }

    #[test]
    fn dropping_files_into_a_prompt() {
        // a plain path is typed as is, then a space
        assert_eq!(drop_text(&["/tmp/a.txt".to_owned()]), "/tmp/a.txt ");
        // spaces and shell characters get a backslash
        assert_eq!(drop_text(&["/tmp/my file.png".to_owned()]), "/tmp/my\\ file.png ");
        assert_eq!(drop_text(&["/tmp/a&b".to_owned()]), "/tmp/a\\&b ");
        assert_eq!(drop_text(&["/tmp/a(b)".to_owned()]), "/tmp/a\\(b\\) ");
        // several paths are joined with a space, then one space at the end
        let text = drop_text(&["/tmp/a".to_owned(), "/tmp/b c".to_owned()]);
        assert_eq!(text, "/tmp/a /tmp/b\\ c ");
        // nothing dropped types nothing
        assert_eq!(drop_text(&[]), " ");
    }

    #[test]
    fn words_and_state() {
        assert_eq!(launch_line("com.apple.Terminal"), "com.apple.Terminal runs the .command file");
        assert_eq!(launch_line("net.kovidgoyal.kitty"), "net.kovidgoyal.kitty is started with %s");
        assert_eq!(launch_line("dev.warp.Warp-Stable"), "dev.warp.Warp-Stable cannot be handed a command");
        let state = state("add tests", "/Users/edwin/Codync", "com.apple.Terminal", &["/tmp/a b".to_owned()]);
        assert_eq!(state["canLaunch"], true);
        assert_eq!(state["way"], "open");
        assert_eq!(state["prompt"], "add tests");
        assert_eq!(state["drop"], "/tmp/a\\ b ");
        assert!(state["script"].as_str().unwrap().contains("COUCOU_PROMPT"));
        let args = state("x", "/tmp", "net.kovidgoyal.kitty", &[]);
        assert_eq!(args["way"], "args");
        assert_eq!(summary("add tests", "/Users/edwin/Codync", "com.apple.Terminal").len(), 4);
        assert_eq!(summary("", "/tmp", "com.apple.Terminal")[3].1, "file");
    }

    #[test]
    fn the_small_readers() {
        assert!(opens_file("com.apple.Terminal"));
        assert!(opens_file("com.googlecode.iterm2"));
        assert!(!opens_file("net.kovidgoyal.kitty"));
        assert!(!opens_file("dev.warp.Warp-Stable"));
        assert_eq!(dropped_count(&["/a".to_owned(), "/b".to_owned()]), 2);
        assert_eq!(dropped_count(&["/a".to_owned(), String::new()]), 1);
        assert_eq!(dropped_count(&[]), 0);
        assert!(has_prompt("add tests"));
        assert!(!has_prompt("   "));
        assert!(!has_prompt(""));
    }
}
