#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `lib/machines.ts` (Apache 2.0): connected computers.
//!
//! The device code a computer shows to pair (its alphabet has no look-alikes, and it may be shown in halves to compare);
//! where it is, in the server's best-effort words; the commands the site copies (pair a computer installed from the
//! terminal, install one on a server, allow a folder by hand); what a computer allows (its browser and desktop use only
//! on macOS and Windows) and the tool each plan brain runs. A folder's own name; the folders an agent may use; a
//! computer's disk as storage shows it (its size and what is free, what takes it in the bar's order with the data
//! colors, `other` the rest, full from 85 %); whether it is paused now, and until when a pause choice lasts. The download
//! link as given, or on the server's origin when it is a path.
//!
//! A pause's time and a disk's numbers are already read (epoch milliseconds, gigabytes). Only `botInsights` uses this.

use serde_json::{Value, json};

/// The tools one click installs, and the commands' own tool.
pub const MACHINE_TOOLS: &[&str] =
    &["claude", "codex", "cursor", "opencode", "grok", "antigravity", "devin", "commands"];

/// The kinds a computer's disk splits into, in the bar's order; `other` is the rest of what is in use.
pub const COMPUTER_PARTS: &[&str] = &["projects", "apps", "agents", "caches", "system", "other"];

/// A disk this full is filling up.
pub const COMPUTER_DISK_FULL: f64 = 0.85;

/// A pause's length, as the desktop's tray and the apps offer it.
pub const PAUSE_CHOICES: &[&str] = &["1h", "tomorrow", "manual"];

/// The data colors for a whole split into kinds, light and dark.
pub const DATA_SERIES: &[(&str, &str)] = &[
    ("#2a78d6", "#3987e5"),
    ("#eb6834", "#d95926"),
    ("#1baf7a", "#199e70"),
    ("#eda100", "#c98500"),
    ("#e87ba4", "#d55181"),
];

/// What no slot names ("Other").
pub const DATA_OTHER: (&str, &str) = ("#9a9a94", "#6f6f6a");

/// Where a computer is, as the server's best-effort location.
pub const GIT_FOR_WINDOWS_URL: &str = "https://git-scm.com/downloads/win";

/// A computer's pause: its end, who set it and whether it is paused at all.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MachinePause {
    pub until_ms: Option<i64>,
    pub by_id: Option<String>,
    pub paused_flag: Option<bool>,
}

/// A folder granted on a computer, to which agents.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FolderGrant {
    pub path: String,
    pub agents: Vec<String>,
}

/// What a computer allows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MachineAccess {
    pub folders: Vec<FolderGrant>,
}

/// What a disk says takes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiskParts {
    pub projects: f64,
    pub apps: f64,
    pub agents: f64,
    pub caches: f64,
    pub system: f64,
}

/// A computer's disk as its runner tells it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Disk {
    pub size_gb: Option<f64>,
    pub free_gb: f64,
    pub use_ratio: Option<f64>,
    pub parts: Option<DiskParts>,
}

/// One part of the storage bar.
#[derive(Clone, Debug, PartialEq)]
pub struct StoragePart {
    pub key: &'static str,
    pub gb: f64,
    pub light: &'static str,
    pub dark: &'static str,
}

/// A computer's disk as storage shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComputerStorage {
    pub size_gb: f64,
    pub used_gb: f64,
    pub free_gb: f64,
    pub full: bool,
    pub parts: Vec<StoragePart>,
}

const CODE_ALPHABET: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";

/// "k7q–4zp", "K7Q-4ZP " → "K7Q4ZP": what the API takes.
pub fn normalize_user_code(raw: &str) -> String {
    raw.chars().flat_map(char::to_uppercase).filter(|ch| CODE_ALPHABET.contains(*ch)).take(12).collect()
}

/// "K7Q4ZP" → "K7Q–4ZP", shown on both sides only to compare.
pub fn format_user_code(raw: &str) -> String {
    let code = normalize_user_code(raw);
    let length = code.chars().count();
    if length < 4 {
        return code;
    }
    let half = length.div_ceil(2);
    let head: String = code.chars().take(half).collect();
    let tail: String = code.chars().skip(half).collect();
    format!("{head}–{tail}")
}

/// "Curitiba, PR, Brasil" from the server's best-effort location; none when there is nothing to say.
pub fn location_text(location: Option<&Value>) -> Option<String> {
    let location = location?;
    if let Some(text) = location.as_str() {
        let text = text.trim();
        return if text.is_empty() { None } else { Some(text.to_owned()) };
    }
    let object = location.as_object()?;
    let parts: Vec<String> = ["city", "region", "country"]
        .iter()
        .filter_map(|key| object.get(*key).and_then(Value::as_str))
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect();
    if parts.is_empty() { None } else { Some(parts.join(", ")) }
}

/// Quotes a path for a POSIX shell only when it needs it.
pub fn shell_quote(value: &str) -> String {
    let safe = !value.is_empty() && value.chars().all(|ch| ch.is_ascii_alphanumeric() || "_@%+=:,./~-".contains(ch));
    if safe { value.to_owned() } else { format!("'{}'", value.replace('\'', "'\\''")) }
}

/// Connects a computer installed from the Terminal to this server again.
pub fn pair_command(origin: &str) -> String {
    format!("agentes-runner pair --server {}", origin.trim_end_matches('/'))
}

/// The terminal installer (servers, Linux).
pub fn install_command(origin: &str) -> String {
    format!("curl -fsSL {}/api/machines/install.sh | sh", origin.trim_end_matches('/'))
}

/// Granting a folder happens on the machine: the fallback command for people without the app.
pub fn allow_folder_command(path: &str, handle: Option<&str>) -> String {
    match handle.filter(|handle| !handle.is_empty()) {
        Some(handle) => format!("agentes-runner folders allow {} --agent {handle}", shell_quote(path)),
        None => format!("agentes-runner folders allow {}", shell_quote(path)),
    }
}

/// A computer's browser and desktop use run in the app only on macOS and Windows.
pub fn allows_in_app(os: Option<&str>) -> bool {
    matches!(os, Some("darwin") | Some("windows"))
}

/// The tool each plan brain runs.
pub fn brain_tool(kind: &str) -> String {
    if kind == "claude_code" { "claude".to_owned() } else { kind.to_owned() }
}

/// A folder's own name.
pub fn folder_name(path: &str) -> String {
    let trimmed = path.trim_end_matches(['\\', '/']);
    let name = trimmed.rsplit(['\\', '/']).next().unwrap_or("");
    if name.is_empty() { path.to_owned() } else { name.to_owned() }
}

/// The folders of a machine an agent may use.
pub fn folders_of_agent(access: Option<&MachineAccess>, agent_id: &str) -> Vec<String> {
    access
        .map(|access| {
            access
                .folders
                .iter()
                .filter(|folder| folder.agents.iter().any(|agent| agent == agent_id))
                .map(|folder| folder.path.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// A computer's disk as storage shows it; none when its runner doesn't say how big the disk is.
pub fn computer_storage(disk: Option<&Disk>) -> Option<ComputerStorage> {
    let disk = disk?;
    let size_gb = disk.size_gb.or_else(|| {
        disk.use_ratio.filter(|ratio| *ratio < 1.0 && *ratio >= 0.0).map(|ratio| disk.free_gb / (1.0 - ratio))
    })?;
    if size_gb <= 0.0 {
        return None;
    }
    let used_gb = (size_gb - disk.free_gb).max(0.0);
    let parts = match &disk.parts {
        Some(known) => {
            let named = known.projects + known.apps + known.agents + known.caches + known.system;
            let other = (used_gb - named).max(0.0);
            let values = [known.projects, known.apps, known.agents, known.caches, known.system, other];
            COMPUTER_PARTS
                .iter()
                .zip(values)
                .enumerate()
                .filter(|(_, (_, gb))| *gb >= 0.05)
                .map(|(index, (key, gb))| {
                    let (light, dark) = DATA_SERIES.get(index).copied().unwrap_or(DATA_OTHER);
                    StoragePart { key: *key, gb, light, dark }
                })
                .collect()
        }
        None => Vec::new(),
    };
    Some(ComputerStorage {
        size_gb,
        used_gb,
        free_gb: disk.free_gb,
        full: used_gb / size_gb >= COMPUTER_DISK_FULL,
        parts,
    })
}

/// Paused now: its end absent or still ahead.
pub fn is_paused(pause: Option<&MachinePause>, now: i64) -> bool {
    let Some(pause) = pause else { return false };
    if pause.paused_flag == Some(false) {
        return false;
    }
    match pause.until_ms {
        None => true,
        Some(until) => until > now,
    }
}

/// The end of a pause choice: an hour from now, tomorrow at 9:00 (UTC; the host applies the reader's offset), or none.
pub fn pause_until(choice: &str, now: i64) -> Option<i64> {
    match choice {
        "manual" => None,
        "1h" => Some(now + 3_600_000),
        "tomorrow" => Some((now.div_euclid(86_400_000) + 1) * 86_400_000 + 9 * 3_600_000),
        _ => None,
    }
}

fn storage_json(storage: &ComputerStorage) -> Value {
    json!({
        "sizeGb": storage.size_gb,
        "usedGb": storage.used_gb,
        "freeGb": storage.free_gb,
        "full": storage.full,
        "parts": storage.parts.iter().map(|part| json!({
            "key": part.key, "gb": part.gb, "light": part.light, "dark": part.dark,
        })).collect::<Vec<_>>(),
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let access = MachineAccess {
        folders: vec![
            FolderGrant { path: "/Users/ana/Projetos".to_owned(), agents: vec!["a1".to_owned()] },
            FolderGrant { path: "/Users/ana/Equipe".to_owned(), agents: vec!["a1".to_owned(), "a2".to_owned()] },
            FolderGrant { path: "/Volumes/Dados".to_owned(), agents: vec!["*".to_owned()] },
        ],
    };
    let disk = Disk {
        size_gb: Some(500.0),
        free_gb: 100.0,
        use_ratio: Some(0.8),
        parts: Some(DiskParts { projects: 120.0, apps: 80.0, agents: 60.0, caches: 90.0, system: 40.0 }),
    };
    let storage = computer_storage(Some(&disk));
    let paused = MachinePause { until_ms: Some(2_000_000), by_id: Some("u1".to_owned()), paused_flag: None };
    json!({
        "headline": format!("{} tools · {} parts", MACHINE_TOOLS.len(), storage.as_ref().map_or(0, |storage| storage.parts.len())),
        "tone": "accent",
        "icon": "desktopcomputer",
        "codes": {
            "normalized": normalize_user_code(" k7q–4zp "),
            "formatted": format_user_code("K7Q4ZP"),
            "shortCode": format_user_code("K7Q"),
        },
        "location": {
            "object": location_text(Some(&json!({ "city": "Curitiba", "region": "PR", "country": "Brasil" }))),
            "text": location_text(Some(&json!(" São Paulo "))),
            "none": location_text(Some(&json!({}))),
            "absent": location_text(None),
        },
        "commands": {
            "pair": pair_command("https://acme.codync.dev/"),
            "install": install_command("https://acme.codync.dev/"),
            "allow": allow_folder_command("/Users/ana/Meus Projetos", Some("infra")),
            "allowPlain": allow_folder_command("/srv/data", None),
            "quoted": shell_quote("two words"),
            "plain": shell_quote("/srv/data"),
        },
        "limits": {
            "mac": allows_in_app(Some("darwin")),
            "windows": allows_in_app(Some("windows")),
            "linux": allows_in_app(Some("linux")),
            "tools": MACHINE_TOOLS,
            "brain": brain_tool("claude_code"),
            "codex": brain_tool("codex"),
        },
        "folders": {
            "name": folder_name("/Users/ana/Meus Projetos/"),
            "root": folder_name("/"),
            "ofAgent": folders_of_agent(Some(&access), "a1"),
            "other": folders_of_agent(Some(&access), "a9"),
        },
        "storage": storage.as_ref().map(storage_json),
        "noStorage": computer_storage(None),
        "paused": {
            "now": is_paused(Some(&paused), 1_000_000),
            "later": is_paused(Some(&paused), 3_000_000),
            "manual": is_paused(Some(&MachinePause::default()), 1_000_000),
            "off": is_paused(Some(&MachinePause { paused_flag: Some(false), ..MachinePause::default() }), 1_000_000),
            "none": is_paused(None, 1_000_000),
        },
        "until": {
            "hour": pause_until("1h", 1_000_000),
            "tomorrow": pause_until("tomorrow", 1_000_000),
            "manual": pause_until("manual", 1_000_000),
        },
        "line": format!("{} · {}", PAUSE_CHOICES.len(), storage.as_ref().map_or(0, |storage| storage.parts.len())),
        "summary": [
            { "key": "tools", "value": MACHINE_TOOLS.len().to_string() },
            { "key": "parts", "value": COMPUTER_PARTS.len().to_string() },
            { "key": "full", "value": storage.as_ref().map_or(false, |storage| storage.full).to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_codes_and_the_commands() {
        // the alphabet has no look-alikes, and the code may be shown in halves
        assert_eq!(normalize_user_code(" k7q–4zp "), "K7Q4ZP");
        assert_eq!(normalize_user_code("abc0-o1i"), "ABC");
        assert_eq!(normalize_user_code(&"K7Q4ZP".repeat(4)), "K7Q4ZPK7Q4ZP");
        assert_eq!(normalize_user_code(""), "");
        assert_eq!(format_user_code("K7Q4ZP"), "K7Q–4ZP");
        assert_eq!(format_user_code("K7Q"), "K7Q");
        assert_eq!(format_user_code("k7q4zp"), "K7Q–4ZP");
        // where it is
        assert_eq!(
            location_text(Some(&json!({ "city": "Curitiba", "region": "", "country": "Brasil" }))).as_deref(),
            Some("Curitiba, Brasil")
        );
        assert_eq!(location_text(Some(&json!(" São Paulo "))).as_deref(), Some("São Paulo"));
        assert_eq!(location_text(Some(&json!({}))), None);
        assert_eq!(location_text(None), None);
        // the commands
        assert_eq!(pair_command("https://acme.dev/"), "agentes-runner pair --server https://acme.dev");
        assert_eq!(install_command("https://acme.dev/"), "curl -fsSL https://acme.dev/api/machines/install.sh | sh");
        assert_eq!(shell_quote("/srv/data"), "/srv/data");
        assert_eq!(shell_quote("two words"), "'two words'");
        assert_eq!(shell_quote("it's"), "'it'\\''s'");
        assert_eq!(allow_folder_command("/srv/data", None), "agentes-runner folders allow /srv/data");
        assert_eq!(
            allow_folder_command("/srv/my data", Some("infra")),
            "agentes-runner folders allow '/srv/my data' --agent infra"
        );
        // what a computer allows, and the tool its brain runs
        assert!(allows_in_app(Some("darwin")));
        assert!(allows_in_app(Some("windows")));
        assert!(!allows_in_app(Some("linux")));
        assert!(!allows_in_app(None));
        assert_eq!(brain_tool("claude_code"), "claude");
        assert_eq!(brain_tool("codex"), "codex");
        assert_eq!(MACHINE_TOOLS.len(), 8);
    }

    #[test]
    fn the_folders_and_the_disk() {
        // a folder's own name
        assert_eq!(folder_name("/Users/ana/Meus Projetos/"), "Meus Projetos");
        assert_eq!(folder_name("C:\\Data\\report"), "report");
        assert_eq!(folder_name("/"), "/");
        // the folders an agent may use
        let access = MachineAccess {
            folders: vec![
                FolderGrant { path: "/a".to_owned(), agents: vec!["a1".to_owned()] },
                FolderGrant { path: "/b".to_owned(), agents: vec!["a1".to_owned(), "a2".to_owned()] },
                FolderGrant { path: "/shared".to_owned(), agents: vec!["*".to_owned()] },
            ],
        };
        assert_eq!(folders_of_agent(Some(&access), "a1"), ["/a", "/b"]);
        assert!(folders_of_agent(Some(&access), "a9").is_empty());
        assert!(folders_of_agent(None, "a1").is_empty());
        // a disk as storage shows it
        let disk = Disk {
            size_gb: Some(500.0),
            free_gb: 100.0,
            use_ratio: None,
            parts: Some(DiskParts { projects: 120.0, apps: 80.0, agents: 60.0, caches: 90.0, system: 40.0 }),
        };
        let storage = computer_storage(Some(&disk)).unwrap_or_default();
        assert_eq!(storage.size_gb, 500.0);
        assert_eq!(storage.used_gb, 400.0);
        assert_eq!(storage.free_gb, 100.0);
        assert!(!storage.full);
        assert_eq!(storage.parts.len(), 6);
        assert_eq!(storage.parts[0].key, "projects");
        assert_eq!(storage.parts[5].key, "other");
        assert_eq!(storage.parts[5].gb, 10.0);
        assert_eq!(storage.parts[0].light, "#2a78d6");
        assert_eq!(storage.parts[5].dark, "#6f6f6a");
        // the size from the used share when the disk doesn't say
        let ratio = Disk { size_gb: None, free_gb: 100.0, use_ratio: Some(0.8), parts: None };
        assert_eq!(computer_storage(Some(&ratio)).map(|storage| storage.size_gb), Some(500.0));
        assert!(computer_storage(Some(&Disk { free_gb: 100.0, ..Disk::default() })).is_none());
        assert!(computer_storage(None).is_none());
        // a small part is left out of the bar
        let tiny = Disk {
            size_gb: Some(10.0),
            free_gb: 0.0,
            use_ratio: None,
            parts: Some(DiskParts { projects: 9.9, ..DiskParts::default() }),
        };
        let parts = computer_storage(Some(&tiny)).unwrap_or_default().parts;
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[1].key, "other");
        // full from 85%
        let full = Disk { size_gb: Some(100.0), free_gb: 10.0, use_ratio: None, parts: None };
        assert!(computer_storage(Some(&full)).unwrap_or_default().full);
    }

    #[test]
    fn the_pauses() {
        // its end absent or still ahead
        let paused = MachinePause { until_ms: Some(2_000_000), ..MachinePause::default() };
        assert!(is_paused(Some(&paused), 1_000_000));
        assert!(!is_paused(Some(&paused), 3_000_000));
        assert!(is_paused(Some(&MachinePause::default()), 1_000_000));
        assert!(!is_paused(Some(&MachinePause { paused_flag: Some(false), ..MachinePause::default() }), 1_000_000));
        assert!(!is_paused(None, 1_000_000));
        // a choice's end
        assert_eq!(pause_until("1h", 1_000_000), Some(4_600_000));
        assert_eq!(pause_until("manual", 1_000_000), None);
        assert_eq!(pause_until("later", 1_000_000), None);
        let tomorrow = pause_until("tomorrow", 1_789_000_000_000).unwrap_or_default();
        assert_eq!(tomorrow % 86_400_000, 9 * 3_600_000);
        assert!(tomorrow > 1_789_000_000_000);
        assert_eq!(PAUSE_CHOICES.len(), 3);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["codes"]["normalized"], "K7Q4ZP");
        assert_eq!(state["codes"]["formatted"], "K7Q–4ZP");
        assert_eq!(state["location"]["object"], "Curitiba, PR, Brasil");
        assert_eq!(state["location"]["none"], null);
        assert_eq!(state["commands"]["pair"], "agentes-runner pair --server https://acme.codync.dev");
        assert_eq!(state["commands"]["allow"], "agentes-runner folders allow '/Users/ana/Meus Projetos' --agent infra");
        assert_eq!(state["limits"]["mac"], true);
        assert_eq!(state["limits"]["linux"], false);
        assert_eq!(state["limits"]["brain"], "claude");
        assert_eq!(state["folders"]["name"], "Meus Projetos");
        assert_eq!(state["folders"]["ofAgent"], json!(["/Users/ana/Projetos", "/Users/ana/Equipe"]));
        assert_eq!(state["storage"]["usedGb"], 400.0);
        assert_eq!(state["storage"]["parts"].as_array().unwrap().len(), 6);
        assert_eq!(state["noStorage"], null);
        assert_eq!(state["paused"]["now"], true);
        assert_eq!(state["paused"]["later"], false);
        assert_eq!(state["paused"]["off"], false);
        assert_eq!(state["until"]["hour"], 4_600_000);
        assert_eq!(state["until"]["manual"], null);
        assert_eq!(state["summary"][2]["key"], "full");
    }
}
