#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/acpRegistry.ts`
//! (Apache 2.0): the ACP registry's platform names, install choice, package specs, bin names,
//! runner hints, icon checks and cache window. Only `botInsights` calls this.

use serde_json::{Value, json};

/// The public ACP registry.
pub const REGISTRY_URL: &str = "https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json";

/// A cached registry this young is used as is.
pub const FRESH_MS: u64 = 6 * 60 * 60_000;

/// Largest icon kept.
pub const MAX_ICON_BYTES: usize = 16 * 1024;

/// Largest agent download.
pub const MAX_DOWNLOAD_BYTES: u64 = 1024 * 1024 * 1024;

/// A package install's time limit.
pub const PACKAGE_INSTALL_MS: u64 = 20 * 60_000;

/// A whole download's time limit.
pub const DOWNLOAD_MS: u64 = 30 * 60_000;

/// A package install that finished.
pub const INSTALLED_MARK: &str = ".installed";

/// Longest registry id (its first character plus 40).
pub const ID_MAX: usize = 41;

/// Registry entries that are built-in agents.
pub const BUILTINS: [(&str, &str); 6] = [
    ("claude-acp", "claude-code"),
    ("codex-acp", "codex"),
    ("cursor", "cursor"),
    ("github-copilot-cli", "copilot"),
    ("grok-build", "grok"),
    ("opencode", "opencode"),
];

/// The registry's name for a machine's platform (`darwin-aarch64`, …).
pub fn platform_target(platform: &str, arch: &str) -> String {
    let os = if platform == "win32" { "windows" } else { platform };
    let arch = match arch {
        "arm64" => "aarch64",
        "x64" => "x86_64",
        other => other,
    };
    format!("{os}-{arch}")
}

/// The built-in provider a registry id stands for, if any.
pub fn builtin_for(id: &str) -> Option<&'static str> {
    BUILTINS.iter().find(|(registry, _)| *registry == id).map(|(_, provider)| *provider)
}

/// Whether a registry id fits its schema.
pub fn entry_id_ok(id: &str) -> bool {
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_alphanumeric()
        && id.chars().count() <= ID_MAX
        && id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// Whether a registry version is acceptable.
pub fn version_ok(version: &str) -> bool {
    !version.is_empty() && version.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '+' | '-'))
}

/// Whether a string is a sha256 in hex.
pub fn sha256_ok(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// How an entry runs here: its build for this platform, else npx, else uvx.
pub fn choose_install(distribution: &Value, target: &str) -> Option<Value> {
    if let Some(binary) = distribution["binary"].get(target).filter(|binary| binary.is_object()) {
        return Some(json!({"kind": "binary", "cmd": binary["cmd"].as_str().unwrap_or("")}));
    }
    for kind in ["npx", "uvx"] {
        if let Some(package) = distribution.get(kind).filter(|package| package.is_object()) {
            return Some(json!({"kind": kind, "package": package["package"].as_str().unwrap_or("")}));
        }
    }
    None
}

/// Whether a download URL names an archive (its path, without query or fragment).
pub fn is_archive(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or(url).to_lowercase();
    [".zip", ".tar", ".tgz", ".tar.gz", ".tbz", ".tbz2", ".tar.bz2", ".txz", ".tar.xz"]
        .iter()
        .any(|ext| path.ends_with(ext))
}

/// A pinned package spec's name: `@scope/pkg@1.2.3` → `@scope/pkg`, `pkg==1.2` → `pkg`.
pub fn package_name(spec: &str) -> String {
    let at = spec.get(1..).and_then(|rest| rest.find('@')).map(|at| at + 1);
    let name = at.map_or(spec, |at| &spec[..at]);
    name.split(|c: char| matches!(c, '=' | '<' | '>' | '!' | '~' | '[' | ';') || c.is_whitespace())
        .next()
        .unwrap_or(name)
        .to_owned()
}

/// `uv tool install` takes `pkg==1.2.3`, not uvx's `pkg@1.2.3`.
pub fn uv_spec(spec: &str) -> String {
    if spec.starts_with('@') || spec.contains("==") { spec.to_owned() } else { spec.replacen('@', "==", 1) }
}

/// A package's short name, without its npm scope.
pub fn npm_short_name(name: &str) -> String {
    match name.strip_prefix('@').and_then(|rest| rest.find('/').map(|slash| &rest[slash + 1..])) {
        Some(short) => short.to_owned(),
        None => name.to_owned(),
    }
}

/// The bin key an npm package provides: its only one, else the one named like the package or the agent.
pub fn npm_bin_name(name: &str, id: &str, keys: &[String]) -> Option<String> {
    let short = npm_short_name(name);
    if keys.len() == 1 {
        return keys.first().cloned();
    }
    for candidate in [short.as_str(), id, short.trim_end_matches("-acp")] {
        if keys.iter().any(|key| key.as_str() == candidate) {
            return Some(candidate.to_owned());
        }
    }
    keys.first().cloned()
}

/// The command an npm bin lands at, under an install prefix.
pub fn npm_bin_path(prefix: &str, pick: &str, windows: bool) -> String {
    if windows { format!("{prefix}\\{pick}.cmd") } else { format!("{prefix}/bin/{pick}") }
}

/// The bin a uv tool install provides: named like the package (or the agent), else the only file.
pub fn uv_bin_name(name: &str, id: &str, files: &[String], windows: bool) -> Option<String> {
    let ext = if windows { ".exe" } else { "" };
    let candidates = [name.to_owned(), name.trim_end_matches("-acp").to_owned(), id.to_owned()];
    for candidate in candidates {
        let file = format!("{candidate}{ext}");
        if files.iter().any(|existing| *existing == file) {
            return Some(file);
        }
    }
    if files.len() == 1 {
        return files.first().cloned();
    }
    None
}

/// How to get `npx` or `uvx` on this platform.
pub fn runner_install_hint(runner: &str, platform: &str) -> Option<&'static str> {
    match (platform, runner) {
        ("darwin", "npx") => Some("brew install node"),
        ("darwin", "uvx") => Some("brew install uv"),
        ("win32", "npx") => Some("winget install -e --id OpenJS.NodeJS.LTS"),
        ("win32", "uvx") => Some("winget install -e --id astral-sh.uv"),
        ("linux", "uvx") => Some("curl -LsSf https://astral.sh/uv/install.sh | sh"),
        _ => None,
    }
}

/// A monochrome SVG as the registry requires; anything else is dropped.
pub fn clean_svg(text: &str) -> Option<String> {
    let text = text.trim();
    if text.len() > MAX_ICON_BYTES {
        return None;
    }
    let lower = text.to_ascii_lowercase();
    if !lower.ends_with("</svg>") {
        return None;
    }
    let rest = if lower.starts_with("<?xml") {
        lower.find("?>").map_or(text, |end| text[end + 2..].trim_start())
    } else {
        text
    };
    let rest_lower = rest.to_ascii_lowercase();
    let tail = rest_lower.strip_prefix("<svg")?;
    let next = tail.chars().next()?;
    if next.is_whitespace() || next == '>' { Some(text.to_owned()) } else { None }
}

/// Whether an icon URL is fetched at all.
pub fn icon_url_ok(url: &str) -> bool {
    url.starts_with("https://")
}

/// Whether a cached registry is still fresh.
pub fn cache_fresh(fetched_at: u64, now: u64) -> bool {
    now.saturating_sub(fetched_at) < FRESH_MS
}

/// Whether a download stays within the limit.
pub fn download_size_ok(size: u64) -> bool {
    size <= MAX_DOWNLOAD_BYTES
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(agents: usize, installable: usize) -> Vec<(&'static str, String)> {
    vec![
        ("agents", count_label(agents)),
        ("installable", count_label(installable)),
        ("fresh", count_label((FRESH_MS / 3_600_000) as usize)),
        ("builtins", count_label(BUILTINS.len())),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distribution() -> Value {
        json!({
            "binary": {"darwin-aarch64": {"archive": "https://x/a.tar.gz", "cmd": "bin/agent"}},
            "npx": {"package": "@scope/agent@1.2.3"}
        })
    }

    #[test]
    fn platforms() {
        assert_eq!(REGISTRY_URL, "https://cdn.agentclientprotocol.com/registry/v1/latest/registry.json");
        assert_eq!(FRESH_MS, 21_600_000);
        assert_eq!(MAX_ICON_BYTES, 16_384);
        assert_eq!(MAX_DOWNLOAD_BYTES, 1_073_741_824);
        assert_eq!(PACKAGE_INSTALL_MS, 1_200_000);
        assert_eq!(DOWNLOAD_MS, 1_800_000);
        assert_eq!(INSTALLED_MARK, ".installed");
        assert_eq!(ID_MAX, 41);
        assert_eq!(BUILTINS.len(), 6);
        assert_eq!(platform_target("darwin", "arm64"), "darwin-aarch64");
        assert_eq!(platform_target("win32", "x64"), "windows-x86_64");
        assert_eq!(platform_target("linux", "riscv64"), "linux-riscv64");
        assert_eq!(builtin_for("claude-acp"), Some("claude-code"));
        assert_eq!(builtin_for("codex-acp"), Some("codex"));
        assert_eq!(builtin_for("other"), None);
    }

    #[test]
    fn entries() {
        assert!(entry_id_ok("agent"));
        assert!(entry_id_ok("a.b_c-d"));
        assert!(!entry_id_ok(""));
        assert!(!entry_id_ok("-agent"));
        assert!(!entry_id_ok(&"a".repeat(42)));
        assert!(version_ok("1.2.3+build-1"));
        assert!(!version_ok(""));
        assert!(!version_ok("1 2"));
        assert!(sha256_ok(&"a".repeat(64)));
        assert!(!sha256_ok(&"a".repeat(63)));
        assert!(!sha256_ok(&"g".repeat(64)));
        let how = choose_install(&distribution(), "darwin-aarch64").unwrap();
        assert_eq!(how["kind"], "binary");
        assert_eq!(how["cmd"], "bin/agent");
        let how = choose_install(&distribution(), "linux-x86_64").unwrap();
        assert_eq!(how["kind"], "npx");
        assert_eq!(how["package"], "@scope/agent@1.2.3");
        assert!(choose_install(&json!({}), "linux-x86_64").is_none());
        let uv = choose_install(&json!({"uvx": {"package": "pkg"}}), "linux-x86_64").unwrap();
        assert_eq!(uv["kind"], "uvx");
    }

    #[test]
    fn packages() {
        assert!(is_archive("https://x/a.tar.gz?download=1"));
        assert!(is_archive("https://x/a.ZIP"));
        assert!(is_archive("https://x/a.tbz2"));
        assert!(!is_archive("https://x/a.dmg"));
        assert_eq!(package_name("@scope/pkg@1.2.3"), "@scope/pkg");
        assert_eq!(package_name("pkg==1.2"), "pkg");
        assert_eq!(package_name("pkg@1.2"), "pkg");
        assert_eq!(package_name("pkg>=1"), "pkg");
        assert_eq!(package_name("pkg"), "pkg");
        assert_eq!(uv_spec("pkg@1.2.3"), "pkg==1.2.3");
        assert_eq!(uv_spec("pkg==1.2.3"), "pkg==1.2.3");
        assert_eq!(uv_spec("@scope/pkg@1.2.3"), "@scope/pkg@1.2.3");
        assert_eq!(npm_short_name("@scope/pkg"), "pkg");
        assert_eq!(npm_short_name("pkg"), "pkg");
        let keys = vec!["other".to_owned(), "pkg".to_owned()];
        assert_eq!(npm_bin_name("@scope/pkg", "id", &keys).as_deref(), Some("pkg"));
        let one = vec!["only".to_owned()];
        assert_eq!(npm_bin_name("@scope/pkg", "id", &one).as_deref(), Some("only"));
        assert_eq!(npm_bin_name("pkg", "id", &[]), None);
        assert_eq!(npm_bin_path("/p", "pkg", false), "/p/bin/pkg");
        assert_eq!(npm_bin_path("C:\\p", "pkg", true), "C:\\p\\pkg.cmd");
        let files = vec!["agent.exe".to_owned(), "extra".to_owned()];
        assert_eq!(uv_bin_name("agent", "id", &files, true).as_deref(), Some("agent.exe"));
        let only = vec!["other".to_owned()];
        assert_eq!(uv_bin_name("agent", "id", &only, false).as_deref(), Some("other"));
        assert!(uv_bin_name("agent", "id", &files, false).is_none());
    }

    #[test]
    fn hints_and_icons() {
        assert_eq!(runner_install_hint("npx", "darwin"), Some("brew install node"));
        assert_eq!(runner_install_hint("uvx", "win32"), Some("winget install -e --id astral-sh.uv"));
        assert!(runner_install_hint("npx", "linux").is_none());
        assert!(runner_install_hint("uvx", "linux").is_some());
        let svg = "<?xml version=\"1.0\"?>\n<svg viewBox=\"0 0 1 1\"></svg>";
        assert_eq!(clean_svg(svg).as_deref(), Some(svg));
        assert_eq!(clean_svg("<svg></svg>").as_deref(), Some("<svg></svg>"));
        assert!(clean_svg("<html></html>").is_none());
        assert!(clean_svg("<svg>").is_none());
        assert!(clean_svg(&format!("<svg>{}</svg>", "x".repeat(MAX_ICON_BYTES))).is_none());
        assert!(icon_url_ok("https://x/icon.svg"));
        assert!(!icon_url_ok("http://x/icon.svg"));
        assert!(cache_fresh(1_000, 2_000));
        assert!(!cache_fresh(0, FRESH_MS));
        assert!(download_size_ok(MAX_DOWNLOAD_BYTES));
        assert!(!download_size_ok(MAX_DOWNLOAD_BYTES + 1));
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(2, 1).len(), 4);
    }
}
