#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from two files of Coucou: `NotchBuddy/Sources/App/ClaudeHost.swift` — the app a
//! Claude Code session runs in, read from the hook payload's bundle id or TERM_PROGRAM, and the pill it
//! lands on — and `NotchBuddy/Sources/App/ClaudeHookDetection.swift`, which says whether a parsed
//! `~/.claude/settings.json` routes its sessions here.
//!
//! Both are lookups on plain values, so no AppKit and no file access. Only `botInsights` uses this.

use serde_json::{Value, json};

/// A terminal (or an agent app that runs Claude Code) and the name a person reads.
pub const TERMINALS: [(&str, &str); 14] = [
    ("dev.warp.Warp-Stable", "Warp"),
    ("dev.warp.Warp-Preview", "Warp"),
    ("com.apple.Terminal", "Terminal"),
    ("com.googlecode.iterm2", "iTerm"),
    ("com.mitchellh.ghostty", "Ghostty"),
    ("net.kovidgoyal.kitty", "kitty"),
    ("org.alacritty", "Alacritty"),
    ("com.github.wez.wezterm", "WezTerm"),
    ("co.zeit.hyper", "Hyper"),
    ("dev.zed.Zed", "Zed"),
    ("com.cmuxterm.app", "cmux"),
    ("com.stablyai.orca", "Orca"),
    ("com.conductor.app", "Conductor"),
    ("com.t3tools.t3code", "T3 Code"),
];

/// TERM_PROGRAM as the hooks report it → the bundle id that decides.
pub const TERM_PROGRAMS: [(&str, &str); 9] = [
    ("warpterminal", "dev.warp.Warp-Stable"),
    ("apple_terminal", "com.apple.Terminal"),
    ("iterm.app", "com.googlecode.iterm2"),
    ("ghostty", "com.mitchellh.ghostty"),
    ("kitty", "net.kovidgoyal.kitty"),
    ("alacritty", "org.alacritty"),
    ("wezterm", "com.github.wez.wezterm"),
    ("hyper", "co.zeit.hyper"),
    ("zed", "dev.zed.Zed"),
];

/// The name a session from nowhere recognisable shows: the original routing is the editor.
pub const DEFAULT_HOST: &str = "VS Code";

/// The two labels the one Claude pill may carry.
pub const PILL_NAMES: [&str; 2] = ["VS Code", "Claude Code"];

/// What tells a settings file routes its hooks here.
pub const HOOK_MARKERS: [&str; 2] = ["NotchBuddy", "coucou"];

/// The event whose hooks are looked at.
pub const HOOK_EVENT: &str = "SessionStart";

/// The terminal a session runs in.
#[derive(Clone, Debug, PartialEq)]
pub struct Host {
    pub bundle_id: String,
    pub name: String,
}

/// The terminal a session runs in, or nothing when it is not a known one. The bundle id wins: cmux sets
/// `TERM_PROGRAM=ghostty`, and the id is what tells them apart.
pub fn terminal(term_program: &str, bundle_id: &str) -> Option<Host> {
    if let Some((id, name)) = TERMINALS.iter().find(|(known, _)| *known == bundle_id) {
        return Some(Host { bundle_id: (*id).to_owned(), name: (*name).to_owned() });
    }
    let folded = term_program.trim().to_lowercase();
    let id = TERM_PROGRAMS.iter().find(|(program, _)| *program == folded).map(|(_, id)| *id)?;
    let name = TERMINALS.iter().find(|(known, _)| *known == id).map(|(_, name)| *name)?;
    Some(Host { bundle_id: id.to_owned(), name: name.to_owned() })
}

/// The app name for a task's host; no host means the editor.
pub fn host_name(bundle_id: Option<&str>) -> String {
    match bundle_id.and_then(|id| TERMINALS.iter().find(|(known, _)| *known == id)) {
        Some((_, name)) => (*name).to_owned(),
        None => DEFAULT_HOST.to_owned(),
    }
}

/// The pill a Claude session lands on: the editor's own for a session with no terminal, the Claude pill
/// otherwise.
pub fn pill_name(host_app: Option<&str>) -> &'static str {
    if host_app.is_none() { PILL_NAMES[0] } else { PILL_NAMES[1] }
}

/// Whether a host is a terminal the app can bring forward.
pub fn is_terminal(bundle_id: Option<&str>) -> bool {
    bundle_id.is_some_and(|id| TERMINALS.iter().any(|(known, _)| *known == id))
}

/// Whether a session from this host may show its cards in the notch (off by default: a terminal asks
/// itself).
pub fn shows_terminal_cards(enabled: bool, host_app: Option<&str>) -> bool {
    enabled && host_app.is_some()
}

/// The line a card shows: where the session runs.
pub fn host_line(host_app: Option<&str>) -> String {
    match host_app {
        None => format!("{DEFAULT_HOST} · the editor's own pill"),
        Some(id) => format!("{} · {}", host_name(Some(id)), pill_name(host_app)),
    }
}

/// Whether a parsed `~/.claude/settings.json` routes its SessionStart hooks here. A hook written by the
/// app runs a command carrying its name; the App Store build names the other one.
pub fn hooks_present(settings: &Value) -> bool {
    let Some(groups) = settings["hooks"][HOOK_EVENT].as_array() else {
        return false;
    };
    groups.iter().any(|group| {
        group["hooks"].as_array().is_some_and(|hooks| {
            hooks.iter().any(|hook| {
                hook["command"]
                    .as_str()
                    .is_some_and(|command| HOOK_MARKERS.iter().any(|marker| command.contains(marker)))
            })
        })
    })
}

/// How many hooks a settings file routes here.
pub fn hook_count(settings: &Value) -> usize {
    let Some(groups) = settings["hooks"][HOOK_EVENT].as_array() else {
        return 0;
    };
    groups
        .iter()
        .filter_map(|group| group["hooks"].as_array())
        .flatten()
        .filter(|hook| {
            hook["command"].as_str().is_some_and(|command| HOOK_MARKERS.iter().any(|marker| command.contains(marker)))
        })
        .count()
}

/// Every terminal name, for a picker.
pub fn terminal_names() -> Vec<&'static str> {
    TERMINALS.iter().map(|(_, name)| *name).collect()
}

/// The bundle id of a terminal by its name, when two names do not share it.
pub fn bundle_for_name(name: &str) -> Option<&'static str> {
    TERMINALS.iter().find(|(_, known)| *known == name).map(|(id, _)| *id)
}

/// The line a card shows for the hooks.
pub fn hooks_line(settings: &Value) -> String {
    match hook_count(settings) {
        0 => "No hooks route here".to_owned(),
        1 => "1 hook routes here".to_owned(),
        count => format!("{count} hooks route here"),
    }
}

/// Summary rows for the card.
pub fn summary(host_app: Option<&str>, enabled: bool, hooks: usize) -> Vec<(&'static str, String)> {
    vec![
        ("host", host_name(host_app)),
        ("pill", pill_name(host_app).to_owned()),
        ("cards", if shows_terminal_cards(enabled, host_app) { "on" } else { "off" }.to_owned()),
        ("hooks", crate::bdots_desk::compact_count(hooks as u64)),
    ]
}

/// The state the card reads.
pub fn state(host_app: Option<&str>, enabled: bool, settings: &Value) -> Value {
    json!({
        "host": host_app,
        "name": host_name(host_app),
        "pill": pill_name(host_app),
        "terminal": is_terminal(host_app),
        "cards": shows_terminal_cards(enabled, host_app),
        "hooks": hook_count(settings),
        "hooksPresent": hooks_present(settings),
        "line": host_line(host_app),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings_with(command: &str) -> Value {
        json!({ "hooks": { "SessionStart": [ { "hooks": [ { "type": "command", "command": command } ] } ] } })
    }

    #[test]
    fn constants() {
        assert_eq!(TERMINALS.len(), 14);
        assert_eq!(TERM_PROGRAMS.len(), 9);
        assert_eq!(PILL_NAMES, ["VS Code", "Claude Code"]);
        assert_eq!(HOOK_MARKERS.len(), 2);
        assert_eq!(HOOK_EVENT, "SessionStart");
        assert_eq!(DEFAULT_HOST, "VS Code");
    }

    #[test]
    fn a_bundle_id_decides_first() {
        assert_eq!(terminal("", "com.apple.Terminal").unwrap().name, "Terminal");
        assert_eq!(terminal("ghostty", "com.apple.Terminal").unwrap().name, "Terminal");
        // cmux reports ghostty, but its own id wins
        let cmux = terminal("ghostty", "com.cmuxterm.app").unwrap();
        assert_eq!(cmux.name, "cmux");
        assert_eq!(cmux.bundle_id, "com.cmuxterm.app");
        // no id, a known TERM_PROGRAM
        assert_eq!(terminal("WarpTerminal", "").unwrap().name, "Warp");
        assert_eq!(terminal("APPLE_TERMINAL", "").unwrap().bundle_id, "com.apple.Terminal");
        // neither
        assert!(terminal("", "").is_none());
        assert!(terminal("some-editor", "com.unknown.app").is_none());
    }

    #[test]
    fn both_warp_channels_are_warp() {
        assert_eq!(terminal("", "dev.warp.Warp-Stable").unwrap().name, "Warp");
        assert_eq!(terminal("", "dev.warp.Warp-Preview").unwrap().name, "Warp");
    }

    #[test]
    fn every_term_program_points_at_a_named_terminal() {
        for (program, id) in TERM_PROGRAMS {
            let host = terminal(program, "").unwrap_or_else(|| panic!("{program} did not resolve"));
            assert_eq!(host.bundle_id, id);
            assert!(TERMINALS.iter().any(|(known, name)| *known == id && *name == host.name));
        }
        // and every terminal has a name
        for (id, name) in TERMINALS {
            assert!(!name.is_empty());
            assert_eq!(terminal("", id).unwrap().name, name);
        }
    }

    #[test]
    fn the_name_and_the_pill() {
        // no host: the editor's own
        assert_eq!(host_name(None), "VS Code");
        assert_eq!(pill_name(None), "VS Code");
        // a terminal: its name, on the Claude pill
        assert_eq!(host_name(Some("com.apple.Terminal")), "Terminal");
        assert_eq!(pill_name(Some("com.apple.Terminal")), "Claude Code");
        // an unknown host still says Claude Code
        assert_eq!(host_name(Some("com.unknown")), "VS Code");
        assert_eq!(pill_name(Some("com.unknown")), "Claude Code");
    }

    #[test]
    fn terminals_and_their_cards() {
        assert!(is_terminal(Some("com.googlecode.iterm2")));
        assert!(is_terminal(Some("com.cmuxterm.app")));
        assert!(!is_terminal(None));
        assert!(!is_terminal(Some("com.unknown")));
        // off by default, and never for the editor
        assert!(!shows_terminal_cards(false, Some("com.apple.Terminal")));
        assert!(shows_terminal_cards(true, Some("com.apple.Terminal")));
        assert!(!shows_terminal_cards(true, None));
    }

    #[test]
    fn the_hooks_in_a_settings_file() {
        assert!(hooks_present(&settings_with("~/.claude/coucou/nb-hook")));
        assert!(hooks_present(&settings_with("/Applications/NotchBuddy.app/nb-hook")));
        assert!(!hooks_present(&settings_with("/usr/local/bin/other-hook")));
        // no hooks at all
        assert!(!hooks_present(&json!({})));
        assert!(!hooks_present(&json!({ "hooks": {} })));
        assert!(!hooks_present(&json!({ "hooks": { "SessionStart": "nope" } })));
        // a group with no hooks
        assert!(!hooks_present(&json!({ "hooks": { "SessionStart": [ { "hooks": [] } ] } })));
        // a hook with no command
        assert!(!hooks_present(&json!({ "hooks": { "SessionStart": [ { "hooks": [ { "type": "command" } ] } ] } })));
        // another event does not count
        let other = json!({ "hooks": { "PreToolUse": [ { "hooks": [ { "command": "coucou" } ] } ] } });
        assert!(!hooks_present(&other));
    }

    #[test]
    fn counting_the_hooks() {
        let two = json!({
            "hooks": {
                "SessionStart": [
                    { "hooks": [ { "command": "coucou start" }, { "command": "other" } ] },
                    { "hooks": [ { "command": "NotchBuddy start" } ] }
                ]
            }
        });
        assert_eq!(hook_count(&two), 2);
        assert_eq!(hook_count(&settings_with("other")), 0);
        assert_eq!(hook_count(&json!({})), 0);
        assert_eq!(hooks_line(&settings_with("coucou")), "1 hook routes here");
        assert_eq!(hooks_line(&two), "2 hooks route here");
        assert_eq!(hooks_line(&json!({})), "No hooks route here");
    }

    #[test]
    fn names_and_bundle_ids() {
        let names = terminal_names();
        assert_eq!(names.len(), TERMINALS.len());
        assert!(names.contains(&"Warp"));
        assert!(names.contains(&"T3 Code"));
        // both Warp channels share a name, so the first one wins
        assert_eq!(bundle_for_name("Warp"), Some("dev.warp.Warp-Stable"));
        assert_eq!(bundle_for_name("Ghostty"), Some("com.mitchellh.ghostty"));
        assert_eq!(bundle_for_name("Nope"), None);
    }

    #[test]
    fn words_and_state() {
        assert_eq!(host_line(None), "VS Code · the editor's own pill");
        assert_eq!(host_line(Some("com.apple.Terminal")), "Terminal · Claude Code");
        assert_eq!(host_line(Some("com.unknown")), "VS Code · Claude Code");
        let settings = settings_with("coucou start");
        let state = state(Some("com.apple.Terminal"), true, &settings);
        assert_eq!(state["name"], "Terminal");
        assert_eq!(state["pill"], "Claude Code");
        assert_eq!(state["terminal"], true);
        assert_eq!(state["cards"], true);
        assert_eq!(state["hooks"], 1);
        assert_eq!(state["hooksPresent"], true);
        assert_eq!(summary(Some("com.apple.Terminal"), true, 1).len(), 4);
        assert_eq!(summary(None, false, 0)[2].1, "off");
    }
}
