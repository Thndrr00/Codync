#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from agentes-chat's `features/agents/import.ts`, `lib/import/shared.ts` and
//! `lib/import/flow.ts` (Apache 2.0): bringing agents from another app on the phone — which picked files are read (text
//! formats under their cap, never a key or login file; all archives means the phone can open none), the preview's rows
//! (agents one by one, the rest by kind, skipped last), each agent's @ (another when the bundle's is taken, none for an
//! id), whether it is free to check, and what it asks. Plus where the person lands once they arrive, the apply's counts,
//! what the Paste button does with the clipboard and where a to-do opens.
//!
//! A plan is used only in the workspace it was planned for, and skipped last: already-here before them. Only
//! `botInsights` uses this.
//!
//! `bdots_markdown` recognises UUID-shaped ids; `bdots_reminders` is untouched here.

use serde_json::{Value, json};

/// The most of one file an import reads.
pub const IMPORT_MAX_BYTES: i64 = 4 * 1024 * 1024;

/// The most of a manifest or of the pasted text: a whole-team export is larger than any other file.
pub const IMPORT_TEXT_MAX_BYTES: i64 = 32 * 1024 * 1024;

/// The text formats the import reads.
pub const TEXT_EXTENSIONS: &[&str] = &["md", "markdown", "json", "json5", "yaml", "yml", "txt"];

/// The archives it unpacks (the phone opens none).
pub const ARCHIVE_EXTENSIONS: &[&str] = &["zip", "tar.gz", "tgz", "tar"];

/// What an import brings, in the order its report lists them.
pub const IMPORT_KINDS: &[&str] = &["agent", "skill", "channel", "routine", "note"];

/// The words a credential store's name holds.
const SECRET_WORDS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "api-key",
    "apikey",
    "credential",
    "senha",
    "access_key",
    "private_key",
];

/// The types a credential store's name carries when it holds credential words.
const DATA_EXTENSIONS: &[&str] = &[
    "json", "txt", "yaml", "yml", "ini", "cfg", "conf", "toml", "csv", "xml", "plist", "db", "sqlite", "sqlite3", "dat",
];

/// The types that are always a key or a login.
const KEY_EXTENSIONS: &[&str] =
    &["pem", "p8", "p12", "pfx", "ppk", "jks", "keystore", "kdbx", "gpg", "asc", "ovpn", "tfvars"];

/// The files whose whole name says what they hold.
const NAMED_FILES: &[&str] = &[
    ".npmrc",
    "npmrc",
    ".netrc",
    "_netrc",
    ".pgpass",
    ".htpasswd",
    ".pypirc",
    ".s3cfg",
    ".boto",
    "kubeconfig",
    "kubeconfig.yaml",
    "kubeconfig.yml",
    "honcho.json",
    "mem0.json",
    "cursor-session.json",
    "mcp-oauth.json",
    "teams_pipeline_store.json",
];

/// The folders that are credential stores.
const CREDENTIAL_DIRS: &[&str] =
    &["credentials", "mcp-tokens", "vault", "secrets", "proxy", ".ssh", ".aws", ".gnupg", ".kube", ".docker", ".azure"];

/// The folders a browser leaves its profile in (any name ending in `-profile` too).
const BROWSER_DIRS: &[&str] = &["chrome-debug", "bot-desktop", "chromium", "playwright"];

/// The browser's own stores, by their name.
const BROWSER_STORES: &[&str] = &["cookies", "login data", "local state", "web data"];

/// A file from the system picker.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PickedAsset {
    pub name: String,
    pub size: Option<i64>,
}

/// Which picked files are read, and whether only archives were picked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picks {
    pub read: Vec<bool>,
    pub archive: bool,
}

/// One item of the plan, with the bundle's agent already merged onto it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub kind: String,
    pub key: String,
    pub label: String,
    pub action: String,
    pub reason: Option<String>,
    pub renamed_to: Option<String>,
    pub target_id: Option<String>,
    pub name: Option<String>,
    pub role: Option<String>,
    pub handle: Option<String>,
    pub approvals: Option<String>,
}

/// An agent's row in the preview.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentRow {
    pub id: String,
    pub name: String,
    pub role: String,
    pub handle: Option<String>,
    pub wanted: Option<String>,
    pub status: String,
    pub reason: Option<String>,
    pub asks: Option<String>,
    pub free: bool,
    pub on: bool,
}

/// Everything else the agents bring, one switch per kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KindGroup {
    pub kind: String,
    pub coming: i64,
    pub total: i64,
    pub free: Vec<String>,
    pub on: bool,
}

/// Where the person lands once the import is done.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Landing {
    pub href: String,
    pub how: String,
}

/// What the apply brought against what was asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReportCounts {
    pub done: i64,
    pub total: i64,
    pub partial: bool,
    pub capped: i64,
}

fn normalised(path: &str) -> String {
    path.replace('\\', "/").to_ascii_lowercase()
}

fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or("")
}

fn extension_of(name: &str) -> &str {
    match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => extension,
        _ => "",
    }
}

fn is_text_path(path: &str) -> bool {
    TEXT_EXTENSIONS.contains(&extension_of(&normalised(path)))
}

fn is_archive_path(path: &str) -> bool {
    let path = normalised(path);
    ARCHIVE_EXTENSIONS.iter().any(|extension| path.ends_with(&format!(".{extension}")))
}

/// A manifest of another app's whole team, which is a text file like any other but larger.
pub fn is_manifest_path(path: &str) -> bool {
    let name = name_of(&normalised(path)).to_owned();
    name == "openbot-import.json"
        || name == "openbot-transfer.json"
        || name == "agentes-chat-export.json"
        || name.ends_with(".openmaus.json")
}

/// A credential store by its name: an import never reads it, only lists it.
pub fn is_secret_path(path: &str) -> bool {
    let path = normalised(path);
    let name = name_of(&path);
    let extension = extension_of(name);
    let segments: Vec<&str> = path.split('/').filter(|segment| !segment.is_empty()).collect();
    let in_dir = |wanted: &str| segments.iter().rev().skip(1).any(|segment| *segment == wanted);
    let in_dir_like = |suffix: &str| segments.iter().rev().skip(1).any(|segment| segment.ends_with(suffix));
    let named = SECRET_WORDS.iter().any(|word| name.contains(word));

    name == ".env"
        || name.ends_with(".env")
        || name.starts_with(".env.")
        || name == ".envrc"
        || (name.starts_with("auth") && name.ends_with(".json"))
        || (named && DATA_EXTENSIONS.contains(&extension))
        || (named && !name.contains('.'))
        || (name.contains("private") && name.contains("key"))
        || KEY_EXTENSIONS.contains(&extension)
        || name.ends_with(".tfvars.json")
        || ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"].iter().any(|prefix| name.starts_with(prefix))
        || NAMED_FILES.contains(&name)
        || CREDENTIAL_DIRS.iter().any(|dir| in_dir(dir))
        || path.contains(".config/gh/")
        || path.contains(".config/gcloud/")
        || BROWSER_DIRS.iter().any(|dir| in_dir(dir))
        || in_dir_like("-profile")
        || BROWSER_STORES.contains(&name)
}

/// The most of that file an import reads.
pub fn import_file_cap(path: &str) -> i64 {
    if normalised(path) == "pasted" || is_manifest_path(path) { IMPORT_TEXT_MAX_BYTES } else { IMPORT_MAX_BYTES }
}

/// Which picked files are read, and whether only archives were picked (the phone opens none).
pub fn phone_picks(assets: &[PickedAsset]) -> Picks {
    let read = assets
        .iter()
        .map(|asset| {
            is_text_path(&asset.name)
                && !is_secret_path(&asset.name)
                && asset.size.unwrap_or(0) <= import_file_cap(&asset.name)
        })
        .collect();
    Picks { read, archive: !assets.is_empty() && assets.iter().all(|asset| is_archive_path(&asset.name)) }
}

/// An item's id in the plan.
pub fn item_id(item: &Item) -> String {
    format!("{}:{}", item.kind, item.key)
}

fn choosable(action: &str) -> bool {
    action == "create" || action == "update"
}

/// How much a new agent asks; nothing for one that isn't new, `dropped` when the bundle doesn't say.
pub fn asks_of(item: &Item) -> Option<String> {
    if item.action != "create" || item.approvals.is_none() {
        return None;
    }
    Some(item.approvals.clone().unwrap_or_else(|| "dropped".to_owned()))
}

fn rank(action: &str) -> u8 {
    match action {
        "create" | "update" => 0,
        "unchanged" => 1,
        _ => 2,
    }
}

fn blocked_reason<'a>(blocked: &'a [(String, String)], id: &str) -> Option<&'a str> {
    blocked.iter().find(|(key, _)| key == id).map(|(_, reason)| reason.as_str())
}

/// The agents of the plan, new ones first and skipped last, each with what happens to it.
pub fn agent_rows(items: &[Item], pick: &[String], blocked: &[(String, String)]) -> Vec<AgentRow> {
    let mut rows: Vec<AgentRow> = items
        .iter()
        .filter(|item| item.kind == "agent")
        .map(|item| {
            let id = item_id(item);
            let free = choosable(&item.action) && blocked_reason(blocked, &id).is_none();
            let own = item.handle.clone().unwrap_or_else(|| item.key.clone());
            let renamed = item.renamed_to.is_some();
            AgentRow {
                id,
                name: item.name.clone().unwrap_or_else(|| item.label.clone()),
                role: item.role.clone().unwrap_or_default(),
                handle: if renamed {
                    item.renamed_to.clone()
                } else if is_id_like(&own) {
                    None
                } else {
                    Some(own.clone())
                },
                wanted: if renamed && !is_id_like(&own) { Some(own) } else { None },
                status: item.action.clone(),
                reason: item.reason.clone().or_else(|| blocked_reason(blocked, &id).map(str::to_owned)),
                asks: asks_of(item),
                free,
                on: item.action == "unchanged" || (free && pick.contains(&id)),
            }
        })
        .collect();
    rows.sort_by_key(|row| rank(&row.status));
    rows
}

/// An id another app gave it, not yet renamed: not an @.
fn is_id_like(text: &str) -> bool {
    if crate::bdots_markdown::is_uuid(text) {
        return true;
    }
    let parts: Vec<&str> = text.split('-').collect();
    parts.len() >= 3
        && [8, 4, 4]
            .iter()
            .zip(&parts)
            .all(|(length, part)| part.len() == *length && part.chars().all(|c| c.is_ascii_hexdigit()))
}

/// Everything else the agents bring (skills, channels, routines, memory), one switch per kind: on while anything of it
/// is picked. A kind with nothing to pick is left out.
pub fn kind_groups(items: &[Item], pick: &[String], blocked: &[(String, String)]) -> Vec<KindGroup> {
    IMPORT_KINDS
        .iter()
        .filter(|kind| **kind != "agent")
        .flat_map(|kind| {
            let rows: Vec<&Item> = items.iter().filter(|item| item.kind == *kind && item.action != "skip").collect();
            if rows.is_empty() {
                return Vec::new();
            }
            let free: Vec<String> = rows
                .iter()
                .filter(|item| {
                    let id = item_id(item);
                    choosable(&item.action) && blocked_reason(blocked, &id).is_none()
                })
                .map(|item| item_id(item))
                .collect();
            let picked = free.iter().filter(|id| pick.contains(id)).count() as i64;
            let here = rows.iter().filter(|item| item.action == "unchanged").count() as i64;
            vec![KindGroup {
                kind: (*kind).to_owned(),
                coming: here + picked,
                total: rows.len() as i64,
                on: picked > 0,
                free,
            }]
        })
        .collect()
}

/// The agents an apply created or changed, by their id here.
pub fn arrived_agents(report: &[Item]) -> Vec<String> {
    report
        .iter()
        .filter(|item| {
            item.kind == "agent" && (item.action == "create" || item.action == "update") && item.target_id.is_some()
        })
        .filter_map(|item| item.target_id.clone())
        .collect()
}

/// Where the person lands: one agent's page, opened once the import's screens are left, or down to the agents tab for
/// several (or none). Nothing once they left mid-apply: moving them would replace wherever they are now.
pub fn landing_of(agent_ids: &[String], left: bool) -> Option<Landing> {
    if left {
        return None;
    }
    Some(match agent_ids {
        [only] => Landing { href: format!("/agent/{only}"), how: "open".to_owned() },
        _ => Landing { href: "/agents".to_owned(), how: "dismissTo".to_owned() },
    })
}

/// What the Paste button does with the clipboard: a link goes in the field to read; anything else is read right away,
/// never shown (an export can run to megabytes, too much for a text field).
pub fn paste_action(text: &str) -> Option<&'static str> {
    let trimmed = text.trim_start();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.to_ascii_lowercase().starts_with("http://") || trimmed.to_ascii_lowercase().starts_with("https://") {
        Some("field")
    } else {
        Some("read")
    }
}

/// What the apply brought against what was asked: everything arrived, or how much did.
pub fn report_counts(report: &[Item], asked: i64) -> ReportCounts {
    let made: Vec<&Item> = report.iter().filter(|item| item.action == "create" || item.action == "update").collect();
    let capped = made.iter().filter(|item| item.reason.as_deref() == Some("too_many_routines")).count() as i64;
    ReportCounts { done: made.len() as i64, total: asked, partial: (made.len() as i64) < asked, capped }
}

/// Where a to-do's action opens: Conectores (pushed), the Drive (its tab) or the computers. A key is asked in the chat; a
/// model has no page.
pub fn todo_href(kind: &str) -> Option<&'static str> {
    match kind {
        "connection" | "app" => Some("/connectors"),
        "file" | "path" => Some("/drive"),
        "computer" => Some("/settings/computers"),
        _ => None,
    }
}

/// A row for the card.
fn row_json(row: &AgentRow) -> Value {
    json!({
        "id": row.id,
        "name": row.name,
        "role": row.role,
        "handle": row.handle,
        "wanted": row.wanted,
        "status": row.status,
        "reason": row.reason,
        "asks": row.asks,
        "free": row.free,
        "on": row.on,
    })
}

/// The state the card reads.
pub fn view() -> Value {
    let items = vec![
        Item {
            kind: "agent".to_owned(),
            key: "a1".to_owned(),
            label: "Ada".to_owned(),
            action: "create".to_owned(),
            renamed_to: Some("ada-2".to_owned()),
            target_id: Some("id-1".to_owned()),
            name: Some("Ada".to_owned()),
            role: Some("Reviews".to_owned()),
            handle: Some("ada".to_owned()),
            approvals: Some("always".to_owned()),
            ..Item::default()
        },
        Item {
            kind: "agent".to_owned(),
            key: "a2".to_owned(),
            label: "Theo".to_owned(),
            action: "unchanged".to_owned(),
            name: Some("Theo".to_owned()),
            handle: Some("theo".to_owned()),
            approvals: Some("never".to_owned()),
            ..Item::default()
        },
        Item {
            kind: "agent".to_owned(),
            key: "3f2504e0-4f89-11d3".to_owned(),
            label: "Old".to_owned(),
            action: "skip".to_owned(),
            reason: Some("exists".to_owned()),
            handle: None,
            ..Item::default()
        },
        Item {
            kind: "skill".to_owned(),
            key: "s1".to_owned(),
            label: "Review".to_owned(),
            action: "create".to_owned(),
            ..Item::default()
        },
        Item {
            kind: "channel".to_owned(),
            key: "c1".to_owned(),
            label: "#team".to_owned(),
            action: "unchanged".to_owned(),
            ..Item::default()
        },
        Item {
            kind: "routine".to_owned(),
            key: "r1".to_owned(),
            label: "Morning".to_owned(),
            action: "skip".to_owned(),
            reason: Some("schedule_in_past".to_owned()),
            ..Item::default()
        },
    ];
    let pick = vec!["agent:a1".to_owned(), "skill:s1".to_owned()];
    let blocked = vec![("agent:a1".to_owned(), "model_not_in_catalog".to_owned())];
    let agents = agent_rows(&items, &pick, &blocked);
    let groups = kind_groups(&items, &pick, &blocked);
    let report = vec![
        Item {
            kind: "agent".to_owned(),
            action: "create".to_owned(),
            target_id: Some("id-1".to_owned()),
            ..Item::default()
        },
        Item {
            kind: "agent".to_owned(),
            action: "update".to_owned(),
            target_id: Some("id-2".to_owned()),
            ..Item::default()
        },
        Item {
            kind: "skill".to_owned(),
            action: "create".to_owned(),
            reason: Some("too_many_routines".to_owned()),
            target_id: Some("id-3".to_owned()),
            ..Item::default()
        },
        Item { kind: "note".to_owned(), action: "skip".to_owned(), ..Item::default() },
    ];
    let assets = vec![
        PickedAsset { name: "notes.md".to_owned(), size: Some(120) },
        PickedAsset { name: ".env".to_owned(), size: Some(40) },
        PickedAsset { name: "agentes-chat-export.json".to_owned(), size: Some(5_000_000) },
        PickedAsset { name: "team.zip".to_owned(), size: Some(10) },
    ];
    let picks = phone_picks(&assets);
    let archives = phone_picks(&[
        PickedAsset { name: "team.zip".to_owned(), size: Some(10) },
        PickedAsset { name: "pack.tgz".to_owned(), size: Some(10) },
    ]);
    let counts = report_counts(&report, 4);
    let single = landing_of(&["id-1".to_owned()], false);
    let many = landing_of(&["id-1".to_owned(), "id-2".to_owned()], false);
    let left = landing_of(&["id-1".to_owned()], true);
    json!({
        "headline": format!("{} agents · {} kinds", agents.len(), groups.len()),
        "tone": "accent",
        "icon": "square.and.arrow.down",
        "kinds": IMPORT_KINDS,
        "consts": { "maxBytes": IMPORT_MAX_BYTES, "textMaxBytes": IMPORT_TEXT_MAX_BYTES },
        "picks": { "read": picks.read, "archive": picks.archive, "archives": archives.archive },
        "agents": agents.iter().map(row_json).collect::<Vec<_>>(),
        "groups": groups.iter().map(|group| json!({
            "kind": group.kind,
            "coming": group.coming,
            "total": group.total,
            "free": group.free,
            "on": group.on,
        })).collect::<Vec<_>>(),
        "caps": {
            "pasted": import_file_cap("pasted"),
            "manifest": import_file_cap("agentes-chat-export.json"),
            "plain": import_file_cap("notes.md"),
        },
        "secrets": {
            "env": is_secret_path(".env"),
            "ssh": is_secret_path(".ssh/id_ed25519"),
            "key": is_secret_path("certs/server.pem"),
            "note": is_secret_path("notes.md"),
        },
        "arrived": arrived_agents(&report),
        "landing": {
            "single": single.as_ref().map(|landing| json!({ "href": landing.href, "how": landing.how })),
            "many": many.as_ref().map(|landing| json!({ "href": landing.href, "how": landing.how })),
            "left": left.as_ref().map(|landing| json!({ "href": landing.href, "how": landing.how })),
        },
        "counts": { "done": counts.done, "total": counts.total, "partial": counts.partial, "capped": counts.capped },
        "paste": { "link": paste_action("https://example.com/export"), "text": paste_action("{\"agents\":[]}"), "blank": paste_action("   ") },
        "hrefs": {
            "connection": todo_href("connection"),
            "file": todo_href("file"),
            "model": todo_href("model"),
        },
        "line": format!("{} agents · {} kinds", agents.len(), groups.len()),
        "summary": [
            { "key": "agents", "value": agents.len().to_string() },
            { "key": "kinds", "value": groups.len().to_string() },
            { "key": "arrived", "value": arrived_agents(&report).len().to_string() },
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(kind: &str, key: &str, action: &str) -> Item {
        Item {
            kind: kind.to_owned(),
            key: key.to_owned(),
            label: key.to_owned(),
            action: action.to_owned(),
            ..Item::default()
        }
    }

    #[test]
    fn the_files() {
        assert!(is_text_path("notes.md"));
        assert!(is_text_path("C:\\team\\export.JSON"));
        assert!(!is_text_path("photo.png"));
        assert!(is_archive_path("team.zip"));
        assert!(is_archive_path("pack.tar.gz"));
        assert!(!is_archive_path("notes.md"));
        assert!(is_manifest_path("agentes-chat-export.json"));
        assert!(is_manifest_path("bot.openmaus.json"));
        assert!(!is_manifest_path("notes.json"));
        // a manifest and the pasted text are read further than any other file
        assert_eq!(import_file_cap("pasted"), IMPORT_TEXT_MAX_BYTES);
        assert_eq!(import_file_cap("agentes-chat-export.json"), IMPORT_TEXT_MAX_BYTES);
        assert_eq!(import_file_cap("notes.md"), IMPORT_MAX_BYTES);
        // keys and logins
        assert!(is_secret_path(".env"));
        assert!(is_secret_path("prod.env"));
        assert!(is_secret_path(".env.local"));
        assert!(is_secret_path(".envrc"));
        assert!(is_secret_path("auth0.json"));
        assert!(is_secret_path("client_secret.json"));
        assert!(is_secret_path("mytoken.txt"));
        assert!(is_secret_path("credentials"));
        assert!(is_secret_path("secrets/db.yaml"));
        assert!(is_secret_path(".ssh/id_ed25519"));
        assert!(is_secret_path("certs/server.pem"));
        assert!(is_secret_path("keys/private-key"));
        assert!(is_secret_path("service.p8"));
        assert!(is_secret_path("id_rsa"));
        assert!(is_secret_path(".npmrc"));
        assert!(is_secret_path("kubeconfig.yaml"));
        assert!(is_secret_path(".config/gh/hosts.yml"));
        assert!(is_secret_path("browser-profiles/one"));
        assert!(is_secret_path("chrome-debug/Cookies"));
        assert!(is_secret_path("Cookies"));
        // a document that names a secret is not one
        assert!(!is_secret_path("notes.md"));
        assert!(!is_secret_path("password-policy.pdf"));
        assert!(!is_secret_path("author.md"));
        assert!(!is_secret_path("team.json"));
    }

    #[test]
    fn the_picks() {
        let assets = vec![
            PickedAsset { name: "notes.md".to_owned(), size: Some(120) },
            PickedAsset { name: ".env".to_owned(), size: Some(40) },
            PickedAsset { name: "agentes-chat-export.json".to_owned(), size: Some(5_000_000) },
            PickedAsset { name: "big.md".to_owned(), size: Some(5_000_000) },
            PickedAsset { name: "team.zip".to_owned(), size: Some(10) },
            PickedAsset { name: "no-size.txt".to_owned(), size: None },
        ];
        let picks = phone_picks(&assets);
        assert_eq!(picks.read, [true, false, true, false, false, true]);
        assert!(!picks.archive);
        // only archives: the phone opens none
        let archives = phone_picks(&[
            PickedAsset { name: "team.zip".to_owned(), size: Some(10) },
            PickedAsset { name: "pack.tgz".to_owned(), size: Some(10) },
        ]);
        assert!(archives.archive);
        assert_eq!(archives.read, [false, false]);
        assert!(!phone_picks(&[]).archive);
    }

    #[test]
    fn the_plan() {
        let mut ada = item("agent", "a1", "create");
        ada.name = Some("Ada".to_owned());
        ada.role = Some("Reviews".to_owned());
        ada.handle = Some("ada".to_owned());
        ada.renamed_to = Some("ada-2".to_owned());
        ada.approvals = Some("always".to_owned());
        let theo = item("agent", "a2", "unchanged");
        let mut old = item("agent", "3f2504e0-4f89-11d3", "skip");
        old.reason = Some("exists".to_owned());
        let items =
            vec![old.clone(), item("skill", "s1", "create"), theo.clone(), ada.clone(), item("routine", "r1", "skip")];
        let pick = vec!["agent:a1".to_owned(), "skill:s1".to_owned()];
        let blocked = vec![("agent:a1".to_owned(), "model_not_in_catalog".to_owned())];
        // new first, already here next, skipped last
        let rows = agent_rows(&items, &pick, &blocked);
        assert_eq!(
            rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(),
            ["agent:a1", "agent:a2", old.id.as_str()]
        );
        // a taken @ gets another
        assert_eq!(rows[0].handle.as_deref(), Some("ada-2"));
        assert_eq!(rows[0].wanted.as_deref(), Some("ada"));
        // blocked: not free, its note kept
        assert!(!rows[0].free);
        assert!(!rows[0].on);
        assert_eq!(rows[0].reason.as_deref(), Some("model_not_in_catalog"));
        assert_eq!(rows[0].asks.as_deref(), Some("always"));
        // already here: on, not free
        assert!(rows[1].on);
        assert!(!rows[1].free);
        assert_eq!(rows[1].asks, None);
        // an id is not an @
        assert_eq!(rows[2].handle, None);
        assert_eq!(rows[2].reason.as_deref(), Some("exists"));
        // item ids and asks
        assert_eq!(item_id(&ada), "agent:a1");
        assert_eq!(asks_of(&ada).as_deref(), Some("always"));
        assert_eq!(asks_of(&item("agent", "a3", "update")), None);
        let mut silent = ada.clone();
        silent.action = "create".to_owned();
        silent.approvals = None;
        assert_eq!(asks_of(&silent), None);
        // the other kinds: routines that are all skipped are left out
        let groups = kind_groups(&items, &pick, &blocked);
        assert_eq!(groups.iter().map(|group| group.kind.as_str()).collect::<Vec<_>>(), ["skill"]);
        assert_eq!(groups[0].free, ["skill:s1"]);
        assert!(groups[0].on);
        assert_eq!(groups[0].coming, 1);
        // an already-here kind comes with nothing to pick
        let with_channel = kind_groups(&[item("channel", "c1", "unchanged")], &pick, &blocked);
        assert_eq!(with_channel[0].coming, 1);
        assert!(with_channel[0].free.is_empty());
        assert!(!with_channel[0].on);
    }

    #[test]
    fn the_report() {
        let mut created = item("agent", "a1", "create");
        created.target_id = Some("id-1".to_owned());
        let mut updated = item("agent", "a2", "update");
        updated.target_id = Some("id-2".to_owned());
        let mut capped = item("skill", "s1", "create");
        capped.target_id = Some("id-3".to_owned());
        capped.reason = Some("too_many_routines".to_owned());
        let mut no_target = item("agent", "a3", "create");
        no_target.target_id = None;
        let report = vec![created, updated, capped, no_target, item("agent", "a4", "skip")];
        assert_eq!(arrived_agents(&report), ["id-1", "id-2"]);
        let counts = report_counts(&report, 4);
        assert_eq!(counts.done, 3);
        assert_eq!(counts.total, 4);
        assert!(counts.partial);
        assert_eq!(counts.capped, 1);
        assert!(!report_counts(&report[..2], 2).partial);
        // where the person lands
        let one = landing_of(&["id-1".to_owned()], false).unwrap_or_default();
        assert_eq!(one.href, "/agent/id-1");
        assert_eq!(one.how, "open");
        let many = landing_of(&["id-1".to_owned(), "id-2".to_owned()], false).unwrap_or_default();
        assert_eq!(many.href, "/agents");
        assert_eq!(many.how, "dismissTo");
        assert_eq!(landing_of(&[], false).map(|landing| landing.href), Some("/agents".to_owned()));
        assert_eq!(landing_of(&["id-1".to_owned()], true), None);
        // the clipboard and the to-dos
        assert_eq!(paste_action("https://example.com/x"), Some("field"));
        assert_eq!(paste_action("  HTTPS://example.com/x"), Some("field"));
        assert_eq!(paste_action("{\"agents\":[]}"), Some("read"));
        assert_eq!(paste_action("   "), None);
        assert_eq!(todo_href("connection"), Some("/connectors"));
        assert_eq!(todo_href("app"), Some("/connectors"));
        assert_eq!(todo_href("path"), Some("/drive"));
        assert_eq!(todo_href("computer"), Some("/settings/computers"));
        assert_eq!(todo_href("model"), None);
    }

    #[test]
    fn the_state() {
        let state = view();
        assert_eq!(state["picks"]["read"], json!([true, false, true, false]));
        assert_eq!(state["picks"]["archives"], true);
        assert_eq!(state["agents"].as_array().unwrap().len(), 3);
        assert_eq!(state["agents"][0]["handle"], "ada-2");
        assert_eq!(state["agents"][0]["reason"], "model_not_in_catalog");
        assert_eq!(state["agents"][2]["handle"], null);
        assert_eq!(state["groups"][0]["kind"], "skill");
        assert_eq!(state["groups"][0]["on"], true);
        assert_eq!(state["groups"][1]["kind"], "channel");
        assert_eq!(state["groups"][1]["on"], false);
        assert_eq!(state["caps"]["manifest"], IMPORT_TEXT_MAX_BYTES);
        assert_eq!(state["secrets"]["env"], true);
        assert_eq!(state["secrets"]["note"], false);
        assert_eq!(state["arrived"], json!(["id-1", "id-2"]));
        assert_eq!(state["landing"]["single"]["href"], "/agent/id-1");
        assert_eq!(state["landing"]["left"], null);
        assert_eq!(state["counts"]["capped"], 1);
        assert_eq!(state["paste"]["link"], "field");
        assert_eq!(state["paste"]["blank"], null);
        assert_eq!(state["hrefs"]["model"], null);
        assert_eq!(state["summary"][1]["key"], "kinds");
    }
}
