#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/providerProfiles.ts`
//! (Apache 2.0): which config folders of Claude Code / Codex become agents of their own — their
//! names, Synara's hex-encoded instance folders, `~/.claude-work` style folders, the paths a shell's
//! startup files set, and the markers that prove an agent ran there. Only `botInsights` uses this.

use serde_json::{Value, json};

/// What Claude Code leaves in a config folder it has run with.
pub const CLAUDE_MARKERS: [&str; 4] = [".claude.json", "settings.json", "projects", ".credentials.json"];

/// What Codex leaves in its config folder.
pub const CODEX_MARKERS: [&str; 3] = ["auth.json", "config.toml", "sessions"];

/// `~/.claude-*` folders other tools keep, which are not config folders.
pub const NOT_PROFILES: [&str; 2] = ["code-router", "squad"];

/// The shell startup files a person sets the variables in.
pub const SHELL_FILES: [&str; 7] =
    [".zshrc", ".zprofile", ".zshenv", ".bashrc", ".bash_profile", ".profile", ".config/fish/config.fish"];

/// The variables that name a config folder, and whose agent each is.
pub const VARS: [(&str, &str); 2] = [("CLAUDE_CONFIG_DIR", "claude-code"), ("CODEX_HOME", "codex")];

/// The prefix Synara gives an instance's folder.
pub const INSTANCE_PREFIX: &str = "instance-";

/// Longest profile name a provider id keeps.
pub const SLUG_MAX: usize = 30;

/// The name a folder with no suffix takes in `~/.config`.
pub const BARE_NAME: &str = "config";

/// The markers an agent leaves, by kind.
pub fn markers_of(of: &str) -> &'static [&'static str] {
    match of {
        "claude-code" => &CLAUDE_MARKERS,
        "codex" => &CODEX_MARKERS,
        _ => &[],
    }
}

/// Whether an agent ran in a folder, given the names it holds.
pub fn has_config(of: &str, names: &[String]) -> bool {
    markers_of(of).iter().any(|marker| names.iter().any(|name| name == marker))
}

/// Whether a `~/.claude-*` folder belongs to another tool.
pub fn is_not_profile(name: &str) -> bool {
    NOT_PROFILES.contains(&name)
}

/// The agent a variable names.
pub fn var_of(var: &str) -> Option<&'static str> {
    VARS.iter().find(|(name, _)| *name == var).map(|(_, of)| *of)
}

/// Synara names an instance's folder after its id, hex-encoded: `work` → "776f726b".
pub fn to_hex(text: &str) -> String {
    text.as_bytes().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// An instance id from its folder's hex, when it decodes to a plain name.
pub fn from_hex(hex: &str) -> Option<String> {
    if hex.is_empty() || hex.len() % 2 != 0 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let bytes: Vec<u8> =
        (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap_or(0)).collect();
    let text = String::from_utf8(bytes).ok()?;
    let plain = !text.is_empty()
        && text.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-'))
        && !text.starts_with('.')
        && text != "..";
    plain.then_some(text)
}

/// An instance's config folder.
pub fn instance_home(homes: &str, id: &str) -> String {
    format!("{homes}/{INSTANCE_PREFIX}{}/.claude", to_hex(id))
}

/// The instance id a folder name carries.
pub fn instance_id(dir: &str) -> Option<String> {
    dir.strip_prefix(INSTANCE_PREFIX).and_then(from_hex)
}

/// A profile's name from its folder: `.claude-work` → "work", `accounts/second` → "second".
pub fn name_of(path: &str) -> String {
    let base = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let without_dot = base.strip_prefix('.').unwrap_or(base);
    let stripped = strip_agent_prefix(without_dot).unwrap_or(without_dot);
    if stripped.is_empty() { without_dot.to_owned() } else { stripped.to_owned() }
}

/// The name without its `claude`/`codex` prefix and separator.
fn strip_agent_prefix(name: &str) -> Option<&str> {
    for agent in ["claude", "codex"] {
        if let Some(rest) = name.strip_prefix(agent) {
            return Some(rest.strip_prefix(['-', '_', '.']).unwrap_or(rest));
        }
    }
    None
}

/// A profile name as a provider id's slug: "Work account" → "work-account".
pub fn profile_slug(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in name.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            last_dash = false;
        } else if !slug.is_empty() && !last_dash {
            slug.push('-');
            last_dash = true;
        }
        if slug.len() >= SLUG_MAX {
            break;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() { "profile".to_owned() } else { slug }
}

/// A folder under the home folder that names a profile: `.claude-work`, `.codex_two`.
pub fn home_folder_profile(folder: &str) -> Option<(&'static str, String)> {
    let rest = folder.strip_prefix('.')?;
    for (agent, of) in [("claude", "claude-code"), ("codex", "codex")] {
        let Some(tail) = rest.strip_prefix(agent) else {
            continue;
        };
        let Some(suffix) = tail.strip_prefix(['-', '_', '.']) else {
            continue;
        };
        if suffix.is_empty() || is_not_profile(suffix) {
            return None;
        }
        return Some((of, suffix.to_owned()));
    }
    None
}

/// A folder under the config folder that names a profile: `claude-work`, `codex`, `claude`.
pub fn config_folder_profile(folder: &str) -> Option<(&'static str, String)> {
    for (agent, of) in [("claude", "claude-code"), ("codex", "codex")] {
        let Some(tail) = folder.strip_prefix(agent) else {
            continue;
        };
        let suffix = match tail.strip_prefix(['-', '_', '.']) {
            Some(suffix) => suffix.to_owned(),
            None if tail.is_empty() => BARE_NAME.to_owned(),
            None => continue,
        };
        if is_not_profile(&suffix) && suffix != BARE_NAME {
            return None;
        }
        return Some((of, suffix));
    }
    None
}

/// A path as a shell line wrote it, with `~` and `$HOME` expanded; none when it uses anything else.
pub fn expand_path(raw: &str, home: &str) -> Option<String> {
    let unquoted = raw.trim().trim_matches(|c| c == '"' || c == '\'').trim();
    let mut path = unquoted.to_owned();
    if path == "~" || path.starts_with("~/") {
        path = format!("{home}{}", &path[1..]);
    }
    path = path.replace("${HOME}", home).replace("$HOME", home);
    while path.ends_with('/') && path.len() > 1 {
        path.pop();
    }
    let absolute = path.starts_with('/')
        || path.bytes().filter(|byte| *byte == b':').count() == 1 && path.as_bytes().get(1) == Some(&b':');
    let plain = !path.is_empty() && !path.contains(['$', '`', '*', '?']);
    (absolute && plain).then_some(path)
}

/// The variable a startup line sets, and the value it sets it to.
pub fn shell_assignment(line: &str) -> Option<(&'static str, String)> {
    for (var, _) in VARS {
        let Some(at) = line.find(var) else {
            continue;
        };
        let before_ok = at == 0 || !line[..at].chars().next_back().is_some_and(|c| c.is_alphanumeric() || c == '_');
        if !before_ok {
            continue;
        }
        let mut rest = &line[at + var.len()..];
        rest = rest.trim_start_matches(|c: char| c == ' ' || c == '\t');
        rest = rest.strip_prefix('=').unwrap_or(rest);
        rest = rest.trim_start_matches(|c: char| c == ' ' || c == '\t');
        let value = match rest.chars().next() {
            Some(quote @ ('"' | '\'')) => {
                let inner = &rest[1..];
                inner.find(quote).map(|end| inner[..end].to_owned())?
            }
            _ => rest
                .split(|c: char| c.is_whitespace() || matches!(c, ';' | '&' | '|' | ')' | '\'' | '"'))
                .next()
                .unwrap_or("")
                .to_owned(),
        };
        if value.is_empty() {
            continue;
        }
        return Some((var, value));
    }
    None
}

/// Whether a folder is one of the default agents' own (never a profile).
pub fn is_own_folder(path: &str, home: &str, env_paths: &[&str]) -> bool {
    let candidates = [format!("{home}/.claude"), format!("{home}/.codex")];
    candidates.iter().any(|candidate| candidate == path) || env_paths.iter().any(|env| !env.is_empty() && *env == path)
}

/// Profiles with the same folder kept once, in the order given.
pub fn dedupe(profiles: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for profile in profiles {
        let home = profile["home"].as_str().unwrap_or("").to_owned();
        if home.is_empty() || seen.contains(&home) {
            continue;
        }
        seen.push(home);
        out.push(profile.clone());
    }
    out
}

/// A profile row.
pub fn profile_row(of: &str, name: &str, home: &str, source: &str) -> Value {
    json!({
        "of": of,
        "name": name,
        "slug": profile_slug(name),
        "home": home,
        "source": source,
        "known": !markers_of(of).is_empty(),
    })
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(profiles: usize, claude: usize, codex: usize) -> Vec<(&'static str, String)> {
    vec![
        ("profiles", count_label(profiles)),
        ("claude", count_label(claude)),
        ("codex", count_label(codex)),
        ("files", count_label(SHELL_FILES.len())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers() {
        assert_eq!(CLAUDE_MARKERS.len(), 4);
        assert_eq!(CODEX_MARKERS.len(), 3);
        assert_eq!(NOT_PROFILES.len(), 2);
        assert_eq!(SHELL_FILES.len(), 7);
        assert_eq!(VARS.len(), 2);
        assert_eq!(SLUG_MAX, 30);
        assert_eq!(BARE_NAME, "config");
        assert_eq!(INSTANCE_PREFIX, "instance-");
        assert!(markers_of("codex").contains(&"auth.json"));
        assert!(markers_of("other").is_empty());
        let names = vec!["auth.json".to_owned(), "other".to_owned()];
        assert!(has_config("codex", &names));
        assert!(!has_config("claude-code", &names));
        assert!(is_not_profile("squad"));
        assert!(!is_not_profile("work"));
        assert_eq!(var_of("CODEX_HOME"), Some("codex"));
        assert_eq!(var_of("OTHER"), None);
    }

    #[test]
    fn hex() {
        assert_eq!(to_hex("work"), "776f726b");
        assert_eq!(from_hex("776f726b").as_deref(), Some("work"));
        assert_eq!(from_hex("zz"), None);
        assert_eq!(from_hex("7"), None);
        assert_eq!(from_hex(""), None);
        assert_eq!(from_hex("2e2e"), None);
        assert_eq!(
            instance_home("/s/provider-homes/claude", "work"),
            "/s/provider-homes/claude/instance-776f726b/.claude"
        );
        assert_eq!(instance_id("instance-776f726b").as_deref(), Some("work"));
        assert_eq!(instance_id("other"), None);
    }

    #[test]
    fn names() {
        assert_eq!(name_of("/h/.claude-work"), "work");
        assert_eq!(name_of("/h/.codex_two"), "two");
        assert_eq!(name_of("/h/.claude"), "claude");
        assert_eq!(name_of("/h/accounts/second"), "second");
        assert_eq!(profile_slug("Work account"), "work-account");
        assert_eq!(profile_slug("  "), "profile");
        assert_eq!(profile_slug("!!!"), "profile");
        assert_eq!(profile_slug(&"a".repeat(80)).len(), SLUG_MAX);
        assert_eq!(profile_slug("UPPER_case"), "upper-case");
    }

    #[test]
    fn folders() {
        assert_eq!(home_folder_profile(".claude-work"), Some(("claude-code", "work".to_owned())));
        assert_eq!(home_folder_profile(".codex_two"), Some(("codex", "two".to_owned())));
        assert_eq!(home_folder_profile(".claude"), None);
        assert_eq!(home_folder_profile(".claude-squad"), None);
        assert_eq!(home_folder_profile("plain"), None);
        assert_eq!(config_folder_profile("claude"), Some(("claude-code", "config".to_owned())));
        assert_eq!(config_folder_profile("codex-work"), Some(("codex", "work".to_owned())));
        assert_eq!(config_folder_profile("other"), None);
    }

    #[test]
    fn paths() {
        assert_eq!(expand_path("~/.claude-work", "/home/ada").as_deref(), Some("/home/ada/.claude-work"));
        assert_eq!(expand_path("\"~/.claude w\"", "/h").as_deref(), Some("/h/.claude w"));
        assert_eq!(expand_path("$HOME/.codex", "/h").as_deref(), Some("/h/.codex"));
        assert_eq!(expand_path("${HOME}/x/", "/h").as_deref(), Some("/h/x"));
        assert_eq!(expand_path("/abs/path", "/h").as_deref(), Some("/abs/path"));
        assert_eq!(expand_path("relative/path", "/h"), None);
        assert_eq!(expand_path("~/$(whoami)", "/h"), None);
        assert_eq!(expand_path("~/a*", "/h"), None);
        assert_eq!(
            shell_assignment("export CLAUDE_CONFIG_DIR=~/.claude-work").map(|(v, _)| v),
            Some("CLAUDE_CONFIG_DIR")
        );
        assert_eq!(
            shell_assignment("export CLAUDE_CONFIG_DIR=~/.claude-work").map(|(_, v)| v).as_deref(),
            Some("~/.claude-work")
        );
        assert_eq!(shell_assignment("CODEX_HOME '/x/y'").map(|(_, v)| v).as_deref(), Some("/x/y"));
        assert_eq!(shell_assignment("MYCLAUDE_CONFIG_DIR=1"), None);
        assert_eq!(shell_assignment("nothing here"), None);
        assert!(is_own_folder("/h/.claude", "/h", &[]));
        assert!(is_own_folder("/e", "/h", &["/e"]));
        assert!(!is_own_folder("/h/.claude-work", "/h", &[""]));
    }

    #[test]
    fn rows() {
        let rows = vec![
            profile_row("claude-code", "Work", "/h/.claude-work", "folder"),
            profile_row("codex", "Work", "/h/.claude-work", "folder"),
            profile_row("codex", "Other", "/h/.codex-other", "folder"),
        ];
        let deduped = dedupe(&rows);
        assert_eq!(deduped.len(), 2);
        assert_eq!(deduped[0]["slug"], "work");
        assert_eq!(deduped[0]["known"], true);
        assert!(dedupe(&[]).is_empty());
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1, 1).len(), 4);
    }
}
