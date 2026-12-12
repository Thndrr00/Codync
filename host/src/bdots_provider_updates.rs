#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/providerUpdates.ts` (Apache 2.0): is a newer version of an
//! agent CLI out, and how it would be installed — where it lives, which command updates it, and
//! where its newest version is published.
//!
//! `bdots_app_update` compares the app's own versions (dotted numbers only); this adds the
//! prerelease order and the install detection an agent CLI needs, and reuses that comparison when
//! neither side carries a prerelease. `bdots_acp_registry` has the registry's own download.

use serde_json::{Value, json};

/// Where npm publishes a package's newest version.
pub const NPM_REGISTRY: &str = "https://registry.npmjs.org";

/// Where Homebrew publishes a cask's and a formula's.
pub const BREW_API: &str = "https://formulae.brew.sh/api";

/// A newest version fetched this recently is used as it is (every hourly check asks once).
pub const FRESH_MS: u64 = 55 * 60_000;

/// How often the check runs.
pub const CHECK_EVERY_MS: u64 = 60 * 60_000;

/// The first check waits for the launch's own refresh.
pub const FIRST_CHECK_MS: u64 = 30_000;

/// How long an update may take before it is stopped.
pub const UPDATE_TIMEOUT_MS: u64 = 10 * 60_000;

/// The most of an update's output kept (its tail).
pub const MAX_OUTPUT: usize = 4_000;

/// How long one version lookup may take.
pub const FETCH_TIMEOUT_MS: u64 = 15_000;

/// The built-ins that ship with their own CLI, their npm package, their Homebrew name and their own updater.
pub const CLI_UPDATES: [(&str, &str, &str, &[&str]); 4] = [
    ("claude", "@anthropic-ai/claude-code", "claude-code", &["update"]),
    ("codex", "@openai/codex", "codex", &[]),
    ("copilot", "@github/copilot", "copilot-cli", &[]),
    ("opencode", "opencode-ai", "", &["upgrade"]),
];

/// The suffixes a platform build's version carries (Codex's `0.172.0-win32-x64` is 0.172.0).
pub const PLATFORM_SUFFIX: [&str; 3] = ["-win32-", "-darwin-", "-linux-"];

/// A version split into its numbers and its prerelease parts.
fn parse_version(text: &str) -> Option<(Vec<u64>, Vec<String>)> {
    // "v2.0.14 (Claude Code)" → 2.0.14; "1.2.3-beta.1" → 1.2.3 + [beta, 1]
    let trimmed = text.trim();
    let start = trimmed.find(|ch: char| ch.is_ascii_digit())?;
    let rest = &trimmed[start..];
    let numbers_end = rest.find(|ch: char| !ch.is_ascii_digit() && ch != '.').unwrap_or(rest.len());
    let numbers: Vec<u64> =
        rest[..numbers_end].split('.').filter(|part| !part.is_empty()).map(|part| part.parse().unwrap_or(0)).collect();
    if numbers.is_empty() {
        return None;
    }
    let after = &rest[numbers_end..];
    let prerelease =
        after.strip_prefix('-').map(|text| text.split('.').map(str::to_owned).collect()).unwrap_or_default();
    Some((numbers, prerelease))
}

/// Where a version ends and its build metadata begins (`+abc`).
pub fn strip_build(text: &str) -> &str {
    text.split('+').next().unwrap_or(text)
}

/// A platform-suffixed build version without its suffix (`0.172.0-win32-x64` → `0.172.0`).
pub fn strip_platform(text: &str) -> String {
    for suffix in PLATFORM_SUFFIX {
        if let Some(at) = text.find(suffix) {
            return text[..at].to_owned();
        }
    }
    text.to_owned()
}

/// Semver-ish order (any number of numeric parts, a prerelease before its release): -1, 0 or 1.
/// Versions without a prerelease go through `bdots_app_update`'s comparison.
pub fn compare_versions(left: &str, right: &str) -> i32 {
    let left = strip_build(left);
    let right = strip_build(right);
    let (Some((x, x_pre)), Some((y, y_pre))) = (parse_version(left), parse_version(right)) else {
        // one side has no number at all: the one that does is newer
        return match (parse_version(left), parse_version(right)) {
            (Some(_), None) => 1,
            (None, Some(_)) => -1,
            _ => 0,
        };
    };
    if x_pre.is_empty() && y_pre.is_empty() {
        // no prereleases: the shared comparison, so both callers agree
        let plain: String = x.iter().map(u64::to_string).collect::<Vec<_>>().join(".");
        let other: String = y.iter().map(u64::to_string).collect::<Vec<_>>().join(".");
        return crate::bdots_app_update::compare_versions(&plain, &other);
    }
    for index in 0..x.len().max(y.len()) {
        let a = x.get(index).copied().unwrap_or(0);
        let b = y.get(index).copied().unwrap_or(0);
        if a != b {
            return if a > b { 1 } else { -1 };
        }
    }
    // a release is newer than any of its prereleases
    match (x_pre.is_empty(), y_pre.is_empty()) {
        (true, true) => 0,
        (true, false) => 1,
        (false, true) => -1,
        (false, false) => {
            for index in 0..x_pre.len().max(y_pre.len()) {
                let (Some(a), Some(b)) = (x_pre.get(index), y_pre.get(index)) else {
                    return if x_pre.len() > y_pre.len() { 1 } else { -1 };
                };
                let (a_num, b_num) = (a.parse::<u64>(), b.parse::<u64>());
                let order = match (a_num, b_num) {
                    (Ok(a), Ok(b)) => a.cmp(&b),
                    (Ok(_), Err(_)) => std::cmp::Ordering::Less,
                    (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
                    (Err(_), Err(_)) => a.as_str().cmp(b.as_str()),
                };
                if order.is_ne() {
                    return if order.is_gt() { 1 } else { -1 };
                }
            }
            0
        }
    }
}

/// Whether `latest` is a newer version than `current` (false when either can't be read).
pub fn is_newer(latest: Option<&str>, current: Option<&str>) -> bool {
    let (Some(latest), Some(current)) = (latest, current) else {
        return false;
    };
    parse_version(latest).is_some() && parse_version(current).is_some() && compare_versions(latest, current) > 0
}

/// How a CLI was installed.
pub fn install_kind(real_path: &str, app_dirs: &[String]) -> &'static str {
    let folded = |text: &str| {
        let normalized = text.replace('\\', "/");
        if normalized.len() > 1 && normalized.as_bytes()[1] == b':' { normalized.to_lowercase() } else { normalized }
    };
    let path = folded(real_path);
    for dir in app_dirs {
        let dir = folded(dir);
        let dir = dir.trim_end_matches('/');
        if !dir.is_empty() && path.starts_with(&format!("{dir}/")) {
            return "app";
        }
    }
    if path.contains("/caskroom/") {
        return "brew-cask";
    }
    if path.contains("/cellar/") {
        return "brew-formula";
    }
    if path.contains("/node_modules/") {
        return "npm";
    }
    "other"
}

/// A built-in's CLI row: its name, npm package and its own updater.
pub fn cli_update(name: &str) -> Option<(&'static str, &'static str, &'static [&'static str])> {
    CLI_UPDATES.iter().find(|(cli, _, _, _)| *cli == name).map(|(cli, pkg, _, own)| (*cli, *pkg, *own))
}

/// A built-in's Homebrew name, when it has one.
pub fn brew_name(name: &str) -> Option<&'static str> {
    CLI_UPDATES.iter().find(|(cli, _, _, _)| *cli == name).map(|(_, _, brew, _)| *brew).filter(|brew| !brew.is_empty())
}

/// The command that updates a CLI: Homebrew for Homebrew installs, else its own updater, else npm.
pub fn update_command(cli: &str, kind: &str, bin: &str) -> Option<Value> {
    let (_, pkg, own) = cli_update(cli)?;
    let brew = brew_name(cli).unwrap_or("");
    if (kind == "brew-cask" || kind == "brew-formula") && !brew.is_empty() {
        let label = format!("brew upgrade {brew}");
        return Some(json!({ "command": "brew", "args": ["upgrade", brew], "label": label }));
    }
    if !own.is_empty() {
        let label = format!("{cli} {}", own.join(" "));
        return Some(json!({ "command": bin, "args": own, "label": label }));
    }
    if kind == "npm" {
        let label = format!("npm i -g {pkg}@latest");
        return Some(json!({ "command": "npm", "args": ["i", "-g", format!("{pkg}@latest")], "label": label }));
    }
    None
}

/// Where the newest version of a CLI installed this way is published, and how to read it.
pub fn latest_source(cli: &str, kind: &str) -> Option<Value> {
    let (_, pkg, _) = cli_update(cli)?;
    let brew = brew_name(cli).unwrap_or("");
    if kind == "brew-cask" && !brew.is_empty() {
        return Some(json!({ "url": format!("{BREW_API}/cask/{brew}.json"), "field": "version" }));
    }
    if kind == "brew-formula" && !brew.is_empty() {
        return Some(json!({ "url": format!("{BREW_API}/formula/{brew}.json"), "field": "versions.stable" }));
    }
    Some(json!({ "url": format!("{NPM_REGISTRY}/{pkg}/latest"), "field": "version" }))
}

/// A fetched body's version at `field` ("versions.stable" reads two levels down).
pub fn version_in(body: &Value, field: &str) -> Option<String> {
    let mut value = body;
    for part in field.split('.') {
        value = &value[part];
    }
    value.as_str().filter(|text| !text.is_empty()).map(str::to_owned)
}

/// Whether a cache entry is still fresh.
pub fn is_fresh(fetched_at: u64, now: u64) -> bool {
    now.saturating_sub(fetched_at) < FRESH_MS
}

/// The tail of an update's output, where the error lives.
pub fn output_tail(output: &str) -> String {
    let trimmed = output.trim();
    if trimmed.chars().count() <= MAX_OUTPUT {
        return trimmed.to_owned();
    }
    let kept: String = trimmed.chars().skip(trimmed.chars().count() - MAX_OUTPUT).collect();
    format!("…{kept}")
}

/// The last non-empty line of an update's output, cut short.
pub fn last_line(output: &str) -> String {
    output
        .lines()
        .filter(|line| !line.trim().is_empty())
        .next_back()
        .map_or_else(String::new, |line| crate::bdots_agent_input::clip(line.trim(), 300))
}

/// How a check ended, in words for the card.
pub fn check_line(available: bool, current: Option<&str>, latest: Option<&str>) -> String {
    match (current, latest) {
        (_, Some(latest)) if available => format!("{} → {latest}", current.unwrap_or("?")),
        (_, Some(latest)) => format!("Up to date ({latest})"),
        _ => "Not checked yet".to_owned(),
    }
}

/// Summary rows for the card.
pub fn summary(agents: usize, available: usize, via: &str) -> Vec<(&'static str, String)> {
    vec![
        ("agents", crate::bdots_desk::compact_count(agents as u64)),
        ("available", crate::bdots_desk::compact_count(available as u64)),
        ("via", if via.is_empty() { "-".to_owned() } else { via.to_owned() }),
        ("every", format!("{} min", CHECK_EVERY_MS / 60_000)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(CLI_UPDATES.len(), 4);
        assert_eq!(FRESH_MS, 3_300_000);
        assert_eq!(CHECK_EVERY_MS, 3_600_000);
        assert_eq!(MAX_OUTPUT, 4_000);
        assert_eq!(PLATFORM_SUFFIX.len(), 3);
        assert!(NPM_REGISTRY.starts_with("https://"));
        assert!(BREW_API.starts_with("https://"));
    }

    #[test]
    fn versions() {
        assert_eq!(compare_versions("1.2.3", "1.2.4"), -1);
        assert_eq!(compare_versions("1.2.4", "1.2.3"), 1);
        assert_eq!(compare_versions("1.2.3", "1.2.3"), 0);
        assert_eq!(compare_versions("v2.0.14 (Claude Code)", "2.0.13"), 1);
        assert_eq!(compare_versions("1.2", "1.2.0"), 0);
        // a prerelease comes before its release
        assert_eq!(compare_versions("2.0.0-beta.1", "2.0.0"), -1);
        assert_eq!(compare_versions("2.0.0", "2.0.0-beta.1"), 1);
        assert_eq!(compare_versions("2.0.0-beta.1", "2.0.0-beta.2"), -1);
        assert_eq!(compare_versions("2.0.0-beta", "2.0.0-alpha"), 1);
        // numeric parts sort below words
        assert_eq!(compare_versions("1.0.0-1", "1.0.0-alpha"), -1);
        // build metadata is ignored
        assert_eq!(compare_versions("1.0.0+build", "1.0.0"), 0);
        assert_eq!(strip_build("1.0.0+abc"), "1.0.0");
        assert_eq!(strip_platform("0.172.0-win32-x64"), "0.172.0");
        assert_eq!(strip_platform("1.0.0"), "1.0.0");
    }

    #[test]
    fn newer() {
        assert!(is_newer(Some("1.2.4"), Some("1.2.3")));
        assert!(!is_newer(Some("1.2.3"), Some("1.2.3")));
        assert!(!is_newer(Some("1.2.3"), Some("1.2.4")));
        assert!(!is_newer(None, Some("1.0.0")));
        assert!(!is_newer(Some("1.0.0"), None));
        assert!(!is_newer(Some("nonsense"), Some("1.0.0")));
        assert!(is_newer(Some("2.0.0"), Some("2.0.0-beta")));
    }

    #[test]
    fn installs() {
        assert_eq!(
            install_kind("/Users/x/.appubot/agents/codex/bin/codex", &["/Users/x/.appubot/agents".to_owned()]),
            "app"
        );
        assert_eq!(install_kind("/opt/homebrew/Caskroom/claude-code/1.0/claude", &[]), "brew-cask");
        assert_eq!(install_kind("/opt/homebrew/Cellar/codex/1.0/bin/codex", &[]), "brew-formula");
        assert_eq!(install_kind("/usr/local/lib/node_modules/@openai/codex/bin/codex", &[]), "npm");
        assert_eq!(install_kind("/usr/local/bin/codex", &[]), "other");
        // Windows paths fold case and slashes
        assert_eq!(
            install_kind("C:\\Users\\X\\AppData\\Roaming\\npm\\codex.cmd", &["c:/users/x/appdata/roaming".to_owned()]),
            "app"
        );
        assert_eq!(install_kind("C:\\Program Files\\Codex\\codex.exe", &[]), "other");
    }

    #[test]
    fn commands() {
        let brew = update_command("claude", "brew-cask", "/opt/homebrew/bin/claude").unwrap();
        assert_eq!(brew["command"], "brew");
        assert_eq!(brew["label"], "brew upgrade claude-code");
        let own = update_command("claude", "other", "/usr/local/bin/claude").unwrap();
        assert_eq!(own["label"], "claude update");
        let opencode = update_command("opencode", "npm", "/usr/local/bin/opencode").unwrap();
        assert_eq!(opencode["label"], "opencode upgrade");
        let npm = update_command("codex", "npm", "/usr/local/bin/codex").unwrap();
        assert_eq!(npm["command"], "npm");
        assert_eq!(npm["args"][2], "@openai/codex@latest");
        assert!(update_command("codex", "other", "/usr/local/bin/codex").is_none());
        assert!(update_command("unknown", "npm", "/x").is_none());
        assert!(cli_update("claude").is_some());
        assert!(cli_update("nope").is_none());
    }

    #[test]
    fn sources() {
        let cask = latest_source("claude", "brew-cask").unwrap();
        assert_eq!(cask["url"], "https://formulae.brew.sh/api/cask/claude-code.json");
        assert_eq!(cask["field"], "version");
        let formula = latest_source("opencode", "brew-formula").unwrap();
        assert_eq!(formula["field"], "versions.stable");
        let npm = latest_source("codex", "npm").unwrap();
        assert_eq!(npm["url"], "https://registry.npmjs.org/@openai/codex/latest");
        // without a Homebrew name the check falls back to npm
        let no_brew = latest_source("opencode", "brew-cask").unwrap();
        assert_eq!(no_brew["url"], "https://registry.npmjs.org/opencode-ai/latest");
        assert!(latest_source("unknown", "npm").is_none());
        assert_eq!(version_in(&json!({"version": "1.2.3"}), "version").as_deref(), Some("1.2.3"));
        assert_eq!(version_in(&json!({"versions": {"stable": "4.5"}}), "versions.stable").as_deref(), Some("4.5"));
        assert!(version_in(&json!({"version": ""}), "version").is_none());
        assert!(version_in(&json!({}), "version").is_none());
    }

    #[test]
    fn cache_and_output() {
        assert!(is_fresh(1_000, 1_000 + FRESH_MS - 1));
        assert!(!is_fresh(1_000, 1_000 + FRESH_MS));
        assert_eq!(output_tail("  done  "), "done");
        let long = "x".repeat(MAX_OUTPUT + 10);
        let tail = output_tail(&long);
        assert!(tail.starts_with('…'));
        assert_eq!(tail.chars().count(), MAX_OUTPUT + 1);
        assert_eq!(last_line("a\nb\n\n"), "b");
        assert_eq!(last_line(""), "");
        assert_eq!(check_line(true, Some("1.0"), Some("1.1")), "1.0 → 1.1");
        assert_eq!(check_line(false, Some("1.1"), Some("1.1")), "Up to date (1.1)");
        assert_eq!(check_line(false, None, None), "Not checked yet");
        assert_eq!(summary(4, 2, "brew").len(), 4);
        assert_eq!(summary(0, 0, "")[2].1, "-");
    }
}
