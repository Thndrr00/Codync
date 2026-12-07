//! The user's own web services, each in a window of Codync beside n8n's editor. Each needs its own
//! database or stack, so the host doesn't run it; it keeps the address, how the window signs in,
//! and the last update check of each.

use crate::LockExt;
use crate::store::Store;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Duration;

/// The services with a window, in the rail's order: the id used everywhere, the name, and the
/// repository whose releases are their updates (GitHub, or Codeberg for Forgejo).
pub const SERVICES: &[(&str, &str, &str)] = &[
    ("penpot", "Penpot", "penpot/penpot"),
    ("gitea", "Gitea", "go-gitea/gitea"),
    ("forgejo", "Forgejo", "forgejo/forgejo"),
    ("karakeep", "Karakeep", "karakeep-app/karakeep"),
    ("outline", "Outline", "outline/outline"),
    ("vaultwarden", "Vaultwarden", "dani-garcia/vaultwarden"),
    ("immich", "Immich", "immich-app/immich"),
    ("uptime-kuma", "Uptime Kuma", "louislam/uptime-kuma"),
    ("linkding", "Linkding", "sissbruecker/linkding"),
    ("grafana", "Grafana", "grafana/grafana"),
    ("mealie", "Mealie", "mealie-recipes/mealie"),
    ("umami", "Umami", "umami-software/umami"),
    ("paperless", "Paperless-ngx", "paperless-ngx/paperless-ngx"),
    ("jellyfin", "Jellyfin", "jellyfin/jellyfin"),
    ("linkwarden", "Linkwarden", "linkwarden/linkwarden"),
    ("miniflux", "Miniflux", "miniflux/v2"),
    ("vikunja", "Vikunja", "go-vikunja/vikunja"),
    ("shlink", "Shlink", "shlinkio/shlink"),
    ("memos", "Memos", "usememos/memos"),
    ("docmost", "Docmost", "docmost/docmost"),
    ("navidrome", "Navidrome", "navidrome/navidrome"),
    ("home-assistant", "Home Assistant", "home-assistant/core"),
    ("actual", "Actual Budget", "actualbudget/actual"),
    ("wallabag", "Wallabag", "wallabag/wallabag"),
    ("nextcloud", "Nextcloud", "nextcloud/server"),
    ("adguard-home", "AdGuard Home", "AdguardTeam/AdGuardHome"),
    ("syncthing", "Syncthing", "syncthing/syncthing"),
    ("qbittorrent", "qBittorrent", "qbittorrent/qBittorrent"),
    ("trilium", "TriliumNext", "TriliumNext/Trilium"),
    ("pihole", "Pi-hole", "pi-hole/pi-hole"),
    ("omniroute", "OmniRoute", "diegosouzapw/OmniRoute"),
];

/// How the window signs in: its own session in Codync, or the one the app already has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Auth {
    /// A session of its own, kept for that service: signing in there never touches the app's.
    #[default]
    Own,
    /// The app's session: a service already signed in another window opens signed in here.
    App,
}

impl Auth {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "own" => Some(Self::Own),
            "app" => Some(Self::App),
            _ => None,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Own => "own",
            Self::App => "app",
        }
    }
}

#[derive(Clone, Debug)]
struct Entry {
    url: Option<String>,
    auth: Auth,
    auto_update: bool,
    /** The line this instance's update runs on the computer, typed in Settings. */
    update: Option<String>,
    version: Option<String>,
    latest: Option<String>,
    checked_at: Option<i64>,
    error: Option<String>,
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            url: None,
            auth: Auth::Own,
            // A new entry checks by itself, as `new` and the clients assume.
            auto_update: true,
            update: None,
            version: None,
            latest: None,
            checked_at: None,
            error: None,
        }
    }
}

impl Entry {
    fn update_available(&self) -> bool {
        match (&self.version, &self.latest) {
            (Some(version), Some(latest)) => newer(latest, version),
            _ => false,
        }
    }

    /// What was known of an instance stops applying when its address changes.
    fn forget(&mut self) {
        self.version = None;
        self.latest = None;
        self.checked_at = None;
        self.error = None;
        // The command points at the old deployment; a new address starts without one.
        self.update = None;
    }

    fn wire(&self, id: &str, name: &str, with_update: bool) -> Value {
        let mut entry = json!({
            "name": name,
            "url": self.url,
            "defaultUrl": default_url(id),
            "auth": self.auth.name(),
            "autoUpdate": self.auto_update,
            "version": self.version,
            "latest": self.latest,
            "checkedAt": self.checked_at,
            "error": self.error,
            "updateAvailable": self.update_available(),
        });
        // The command is a shell line: only this computer's own apps see it.
        if with_update {
            entry["update"] = json!(self.update);
        }
        entry
    }
}

#[derive(Default)]
pub struct Services {
    entries: Mutex<BTreeMap<&'static str, Entry>>,
}

impl Services {
    pub fn new(store: &Store) -> Self {
        let mut entries = BTreeMap::new();
        for (id, _, _) in SERVICES {
            let entry = Entry {
                // A gateway known on this computer opens without typing an address, until the person
                // clears it, which is kept so it doesn't come back on the next start.
                url: store.kv_get(&key(id, "url")).or_else(|| {
                    (store.kv_get(&key(id, "cleared")).is_none()).then(|| default_url(id)).flatten().map(str::to_owned)
                }),
                auth: store.kv_get(&key(id, "auth")).as_deref().and_then(Auth::parse).unwrap_or_default(),
                auto_update: store.kv_get(&key(id, "auto")).as_deref() != Some("off"),
                update: store.kv_get(&key(id, "update")),
                version: store.kv_get(&key(id, "version")),
                latest: store.kv_get(&key(id, "latest")),
                checked_at: store.kv_get(&key(id, "checked")).and_then(|value| value.parse().ok()),
                error: None,
            };
            entries.insert(*id, entry);
        }
        Self { entries: Mutex::new(entries) }
    }

    /// What another client shows: each service's address, how it signs in, and its last check.
    /// The update line stays out; [`Self::state_local`] is for this computer's own apps.
    pub fn state(&self) -> Value {
        self.state_with(false)
    }

    /// What this computer's apps show: the same state plus each service's update line.
    pub fn state_local(&self) -> Value {
        self.state_with(true)
    }

    fn state_with(&self, with_update: bool) -> Value {
        let entries = self.entries.locked();
        let services: serde_json::Map<String, Value> =
            entries.iter().map(|(id, entry)| ((*id).to_owned(), entry.wire(id, name_of(*id), with_update))).collect();
        json!({ "services": services })
    }

    pub fn url(&self, service: &str) -> Option<String> {
        self.entries.locked().get(service).and_then(|entry| entry.url.clone())
    }

    pub fn auth(&self, service: &str) -> Auth {
        self.entries.locked().get(service).map_or(Auth::Own, |entry| entry.auth)
    }

    /// Saves one service's address; an empty one clears it and what was known of it.
    pub fn set_url(&self, store: &Store, service: &str, url: &str) -> Result<Value> {
        let id = known(service)?;
        let url = url.trim();
        let previous = self.entries.locked().get(id).and_then(|entry| entry.url.clone());
        if url.is_empty() {
            store.kv_delete(&key(id, "url"))?;
            // A known default doesn't come back after the person clears it.
            if default_url(id).is_some() {
                store.kv_set(&key(id, "cleared"), "1")?;
            }
            forget(store, id)?;
            {
                let mut entries = self.entries.locked();
                let entry = entries.entry(id).or_default();
                entry.url = None;
                entry.forget();
            }
            return Ok(self.state_local());
        }
        let parsed = url::Url::parse(url)
            .with_context(|| format!("`url` must be a full address, like https://{id}.example.com"))?;
        if !matches!(parsed.scheme(), "http" | "https") {
            bail!("`url` must start with http:// or https://");
        }
        // A sign-in in the address would be kept in plain text and shown to every paired phone.
        if !parsed.username().is_empty() || parsed.password().is_some() {
            bail!("Put the address without a user or password; each window signs in on its own page");
        }
        let url = parsed.to_string();
        store.kv_set(&key(id, "url"), &url)?;
        // An address brings a cleared default back into use.
        store.kv_delete(&key(id, "cleared"))?;
        // Another instance: what was known of the old one doesn't apply.
        if previous.as_deref() != Some(url.as_str()) {
            forget(store, id)?;
            self.entries.locked().entry(id).or_default().forget();
        }
        self.entries.locked().entry(id).or_default().url = Some(url);
        Ok(self.state_local())
    }

    /// Saves how it signs in and whether it looks for updates by itself.
    pub fn set_options(
        &self,
        store: &Store,
        service: &str,
        auth: Option<Auth>,
        auto_update: Option<bool>,
    ) -> Result<Value> {
        let id = known(service)?;
        if let Some(auth) = auth {
            store.kv_set(&key(id, "auth"), auth.name())?;
            self.entries.locked().entry(id).or_default().auth = auth;
        }
        if let Some(auto) = auto_update {
            if auto {
                store.kv_set(&key(id, "auto"), "on")?;
            } else {
                store.kv_set(&key(id, "auto"), "off")?;
            }
            self.entries.locked().entry(id).or_default().auto_update = auto;
        }
        Ok(self.state_local())
    }

    /// Saves the line this instance's update runs; an empty one takes it away.
    pub fn set_update(&self, store: &Store, service: &str, command: &str) -> Result<Value> {
        let id = known(service)?;
        let command = command.trim();
        {
            let mut entries = self.entries.locked();
            let entry = entries.entry(id).or_default();
            entry.update = (!command.is_empty()).then(|| command.to_owned());
        }
        if command.is_empty() {
            store.kv_delete(&key(id, "update"))?;
        } else {
            store.kv_set(&key(id, "update"), command)?;
        }
        Ok(self.state_local())
    }

    /// Runs the update line on this computer, then asks the instance its version again.
    pub async fn update(&self, store: &Store, service: &str) -> Result<Value> {
        let id = known(service)?;
        let command = self
            .entries
            .locked()
            .get(id)
            .and_then(|entry| entry.update.clone())
            .with_context(|| format!("{service} has no update command yet: set one in Settings → Services"))?;
        let shell = crate::shell::line(&command);
        let mut process = shell.tokio();
        process
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .kill_on_drop(true);
        // A line that starts a daemon leaves it in the shell's group: its own group tells the
        // timeout which processes to end, instead of only killing the shell that ran it.
        #[cfg(unix)]
        {
            process.process_group(0);
        }
        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
            process.creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP);
        }
        let started = std::time::Instant::now();
        let child = process.spawn().with_context(|| format!("running `{command}`"))?;
        // Read first: waiting gives the child up, and a timeout still needs the group it leads.
        let pid = child.id();
        let wait = child.wait_with_output();
        // Pinned, so the wait still holds the child while the timeout ends the tree it leads.
        tokio::pin!(wait);
        let output = tokio::time::timeout(std::time::Duration::from_secs(600), &mut wait).await;
        let (code, stdout, stderr, timed_out) = match output {
            Err(_) => {
                if let Some(pid) = pid {
                    end_tree(pid).await;
                }
                (None, String::new(), String::new(), true)
            }
            Ok(Err(error)) => return Err(error).with_context(|| format!("running `{command}`")),
            Ok(Ok(output)) => (output.status.code(), cut(&output.stdout), cut(&output.stderr), false),
        };
        // What the instance says now matters even when the command failed.
        let state = match self.check(store, id).await {
            Ok(state) => state,
            Err(_) => self.state_local(),
        };
        Ok(json!({
            "code": code,
            "stdout": stdout,
            "stderr": stderr,
            "timedOut": timed_out,
            "ms": u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            "services": state,
        }))
    }

    /// Asks the instance its version, and the project its latest release.
    pub async fn check(&self, store: &Store, service: &str) -> Result<Value> {
        let id = known(service)?;
        let url = self.url(id).with_context(|| format!("{service} has no address yet"))?;
        let outcome = check(&url, id).await;
        {
            let mut entries = self.entries.locked();
            let entry = entries.entry(id).or_default();
            match outcome {
                Ok((version, latest)) => {
                    entry.version = version;
                    entry.latest = latest;
                    entry.error = None;
                    match &entry.version {
                        Some(version) => store.kv_set(&key(id, "version"), version)?,
                        None => store.kv_delete(&key(id, "version"))?,
                    }
                    match &entry.latest {
                        Some(latest) => store.kv_set(&key(id, "latest"), latest)?,
                        None => store.kv_delete(&key(id, "latest"))?,
                    }
                    // Only a check that worked counts as done: a failed one is tried again next time.
                    let checked = crate::store::now_ms();
                    entry.checked_at = Some(checked);
                    store.kv_set(&key(id, "checked"), &checked.to_string())?;
                }
                Err(error) => {
                    let reason = format!("{error:#}");
                    // A service on this computer that isn't up isn't a network fault to read through.
                    entry.error = Some(if loopback(&url) && reason.contains(&format!("asking {url}")) {
                        format!("Nothing answers at {url}. Is {} running?", name_of(id))
                    } else {
                        reason
                    });
                    // A failed check doesn't count as one: try again the next time the page opens.
                    entry.checked_at = None;
                    store.kv_delete(&key(id, "checked"))?;
                }
            }
        }
        Ok(self.state_local())
    }
}

fn key(service: &str, field: &str) -> String {
    format!("service.{service}.{field}")
}

/// The name shown for a service, from the one table.
fn name_of(id: &'static str) -> &'static str {
    SERVICES.iter().find(|(service, _, _)| *service == id).map(|(_, name, _)| *name).unwrap_or(id)
}

/// The address a service has on this computer when the person hasn't typed one: only the gateway,
/// whose dashboard is always on the same loopback port.
fn default_url(id: &str) -> Option<&'static str> {
    (id == "omniroute").then_some("http://127.0.0.1:20128/")
}

/// Ends the whole process tree an update command started: the group its shell leads on Unix, the
/// tree `taskkill` walks on Windows. A tree that already went is not an error.
#[cfg(unix)]
async fn end_tree(pid: u32) {
    let Ok(group) = libc::pid_t::try_from(pid) else { return };
    // SAFETY: the shell is the leader of a group of its own, so a negative PID signals that group
    // and nothing this host owns. No pointer or shared memory is involved.
    if unsafe { libc::kill(-group, libc::SIGKILL) } == -1 {
        let error = std::io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::ESRCH) {
            tracing::warn!(%error, "couldn't end a service update's process group");
        }
    }
}

#[cfg(windows)]
async fn end_tree(pid: u32) {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let (program, args) = kill_line(pid);
    // Awaited, so its own console never flashes and the tree is gone before the version is asked.
    let ended = tokio::process::Command::new(program)
        .args(&args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .await;
    if let Err(error) = ended {
        tracing::warn!(%error, "couldn't run taskkill to end a service update's process tree");
    }
}

/// The command that ends a whole process tree. Unix signals the group in place, so this is what
/// Windows runs and what each platform's test checks the arguments of.
#[cfg(any(windows, test))]
fn kill_line(pid: u32) -> (&'static str, Vec<String>) {
    if cfg!(windows) {
        ("taskkill", vec!["/PID".to_owned(), pid.to_string(), "/T".to_owned(), "/F".to_owned()])
    } else {
        ("kill", vec!["-KILL".to_owned(), format!("-{pid}")])
    }
}

/// A command's output, at most 64 KiB and cut on a character boundary.
fn cut(bytes: &[u8]) -> String {
    const MAX: usize = 64 * 1024;
    let text = String::from_utf8_lossy(bytes);
    if text.len() <= MAX {
        return text.into_owned();
    }
    format!("{}\n[output cut]", &text[..text.floor_char_boundary(MAX)])
}

/// Drops what was known of an instance from the store.
fn forget(store: &Store, id: &'static str) -> Result<()> {
    for field in ["version", "latest", "checked", "update"] {
        store.kv_delete(&key(id, field))?;
    }
    Ok(())
}

fn known(service: &str) -> Result<&'static str> {
    SERVICES.iter().find(|(id, _, _)| *id == service).map(|(id, _, _)| *id).ok_or_else(|| {
        let names: Vec<&str> = SERVICES.iter().map(|(id, _, _)| *id).collect();
        anyhow::anyhow!("`{service}` isn't one of the services: {}", names.join(", "))
    })
}

/// The instance's version (when it tells one) and the project's latest release.
async fn check(url: &str, service: &str) -> Result<(Option<String>, Option<String>)> {
    let version = match service {
        "gitea" | "forgejo" => {
            get_json(&format!("{}/api/v1/version", url.trim_end_matches('/'))).await.map(|v| text(&v["version"]))
        }
        "immich" => get_json(&format!("{}/api/server-info/version", url.trim_end_matches('/'))).await.map(|v| {
            text(&v["major"]).zip(text(&v["minor"])).zip(text(&v["patch"])).map(|((a, b), c)| format!("{a}.{b}.{c}"))
        }),
        "grafana" => get_json(&format!("{}/api/health", url.trim_end_matches('/'))).await.map(|v| text(&v["version"])),
        "mealie" => {
            get_json(&format!("{}/api/app/about", url.trim_end_matches('/'))).await.map(|v| text(&v["version"]))
        }
        "paperless" => {
            get_json(&format!("{}/api/status/", url.trim_end_matches('/'))).await.map(|v| text(&v["pngx_version"]))
        }
        "jellyfin" => {
            get_json(&format!("{}/System/Info/Public", url.trim_end_matches('/'))).await.map(|v| text(&v["Version"]))
        }
        "vikunja" => get_json(&format!("{}/api/v1/info", url.trim_end_matches('/'))).await.map(|v| text(&v["version"])),
        "nextcloud" => {
            get_json(&format!("{}/status.php", url.trim_end_matches('/'))).await.map(|v| text(&v["versionstring"]))
        }
        "wallabag" => get_json(&format!("{}/api/info", url.trim_end_matches('/'))).await.map(|v| text(&v["version"])),
        "shlink" => get_json(&format!("{}/rest/health", url.trim_end_matches('/'))).await.map(|v| text(&v["version"])),
        "memos" => {
            get_json(&format!("{}/api/instance/profile", url.trim_end_matches('/'))).await.map(|v| text(&v["version"]))
        }
        "actual" => {
            get_json(&format!("{}/info", url.trim_end_matches('/'))).await.map(|v| text(&v["build"]["version"]))
        }
        "linkwarden" => get_json(&format!("{}/api/v1/config", url.trim_end_matches('/')))
            .await
            .map(|v| text(&v["response"]["INSTANCE_VERSION"]).or_else(|| text(&v["INSTANCE_VERSION"]))),
        "navidrome" => {
            get_json(&format!("{}/api/v1/server", url.trim_end_matches('/'))).await.map(|v| text(&v["serverVersion"]))
        }
        // The rest don't say their version without signing in: the check still proves it answers.
        _ => {
            crate::http()
                .get(url)
                .timeout(Duration::from_secs(8))
                .send()
                .await
                .with_context(|| format!("asking {url}"))?;
            Ok(None)
        }
    }?;
    let latest = if service == "forgejo" {
        // Forgejo lives on Codeberg; its API lists releases the same way.
        let releases = get_json("https://codeberg.org/api/v1/repos/forgejo/forgejo/releases?limit=1").await?;
        releases.as_array().and_then(|releases| releases.first()).and_then(|release| text(&release["tag_name"]))
    } else {
        let repo = SERVICES.iter().find(|(id, _, _)| *id == service).map(|(_, _, repo)| *repo).unwrap_or_default();
        let release = get_json(&format!("https://api.github.com/repos/{repo}/releases/latest")).await?;
        text(&release["tag_name"])
    }
    .map(|tag| tag_version(&tag));
    Ok((version, latest))
}

/// Whether a service's address is this computer itself, where "not answering" means "not running".
fn loopback(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|url| {
        url.host_str().is_some_and(|host| {
            // A trailing dot is the same name (`localhost.`), and an IPv4-mapped IPv6 loopback is
            // still this computer (`::ffff:127.0.0.1`).
            let host = host.trim_end_matches('.');
            matches!(host, "127.0.0.1" | "localhost" | "::1" | "[::1]" | "::ffff:127.0.0.1" | "[::ffff:127.0.0.1]")
        })
    })
}

/// A release tag as a version: `v1.2.3`, `release-1.2.3`, `release-v1.2.3`, `version-1.2.3` and
/// `@1.2.3` all become `1.2.3`. A scoped tag (`@scope/1.2.3`) keeps its scope out of the version.
fn tag_version(tag: &str) -> String {
    let tag = tag.trim();
    let tag = tag.rsplit('/').next().unwrap_or(tag).trim_start_matches('@');
    let tag = tag.strip_prefix("release-").or_else(|| tag.strip_prefix("version-")).unwrap_or(tag);
    tag.trim_start_matches('v').to_owned()
}

async fn get_json(url: &str) -> Result<Value> {
    let response = crate::http()
        .get(url)
        .header("user-agent", "codync")
        .timeout(Duration::from_secs(8))
        .send()
        .await
        .with_context(|| format!("asking {url}"))?;
    if !response.status().is_success() {
        bail!("{url} answered {}", response.status());
    }
    response.json().await.with_context(|| format!("reading {url}"))
}

fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// Whether `latest` is a later version than `version`, comparing the numbers in order. A part that
/// is missing on one side counts as zero, so `1.22` and `1.22.0` are the same release.
fn newer(latest: &str, version: &str) -> bool {
    let numbers = |text: &str| -> Vec<u64> {
        text.split(|c: char| !c.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse().ok())
            .collect()
    };
    let (mut a, mut b) = (numbers(latest), numbers(version));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let width = a.len().max(b.len());
    a.resize(width, 0);
    b.resize(width, 0);
    a > b
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_service_names_itself_once_and_its_repository() {
        let mut seen = HashSet::new();
        for (id, name, repo) in SERVICES {
            assert!(!id.is_empty() && !name.is_empty(), "a service has no name");
            assert!(repo.split_once('/').is_some_and(|(owner, project)| !owner.is_empty() && !project.is_empty()));
            assert!(seen.insert(*id), "{id} appears twice");
        }
    }

    #[test]
    fn a_service_on_this_computer_is_told_apart_from_one_on_the_network() {
        assert!(loopback("http://127.0.0.1:20128/"));
        assert!(loopback("http://localhost:8384"));
        assert!(loopback("http://localhost.:8384"));
        assert!(loopback("http://[::1]:8080/"));
        assert!(loopback("http://[::ffff:127.0.0.1]:8080/"));
        assert!(!loopback("http://192.168.1.10:8080/"));
        assert!(!loopback("https://git.example.com"));
    }

    #[test]
    fn the_gateway_on_this_computer_has_its_dashboard_without_typing_it() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("a store in memory");
        let services = Services::new(&store);
        assert_eq!(services.state_local()["services"]["omniroute"]["url"], "http://127.0.0.1:20128/");
        // The default is offered even after clearing it, so the person can put it back in one click.
        assert_eq!(services.state_local()["services"]["omniroute"]["defaultUrl"], "http://127.0.0.1:20128/");
        assert_eq!(services.state_local()["services"]["penpot"]["defaultUrl"], Value::Null);
        // A saved address still wins: the default is only where its dashboard usually is.
        services.set_url(&store, "omniroute", "https://gateway.example.com").expect("a real address");
        assert_eq!(services.state_local()["services"]["omniroute"]["url"], "https://gateway.example.com/");
        // Clearing it keeps it cleared, rather than showing the default again on the next start.
        services.set_url(&store, "omniroute", "").expect("clearing it");
        assert_eq!(services.state_local()["services"]["omniroute"]["url"], Value::Null);
        assert_eq!(services.state_local()["services"]["omniroute"]["defaultUrl"], "http://127.0.0.1:20128/");
        let restarted = Services::new(&store);
        assert_eq!(restarted.state_local()["services"]["omniroute"]["url"], Value::Null);
        // Only a service with a default leaves a cleared mark.
        services.set_url(&store, "penpot", "").expect("clearing an empty address");
        assert_eq!(store.kv_get(&key("penpot", "cleared")), None);
    }

    #[test]
    fn each_service_keeps_its_own_address_and_options() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("a store in memory");
        let services = Services::new(&store);
        assert!(services.set_url(&store, "not-a-service", "https://x.test").is_err(), "unknown services are refused");
        assert!(services.set_url(&store, "gitea", "gitea.example.com").is_err(), "a bare host isn't an address");
        assert!(
            services.set_url(&store, "gitea", "https://me:secret@git.example.com").is_err(),
            "a sign-in in the address would be stored in plain text and shown to every phone"
        );
        assert!(services.set_url(&store, "gitea", "file:///etc/passwd").is_err(), "only http and https");
        services.set_url(&store, "gitea", " https://git.example.com/ ").expect("a real address");
        services.set_url(&store, "penpot", "https://design.example.com").expect("a real address");
        services.set_options(&store, "gitea", Some(Auth::App), Some(false)).expect("options");
        let state = services.state();
        assert_eq!(state["services"]["gitea"]["name"], "Gitea");
        assert_eq!(state["services"]["gitea"]["url"], "https://git.example.com/");
        assert_eq!(state["services"]["gitea"]["auth"], "app");
        assert_eq!(state["services"]["gitea"]["autoUpdate"], false);
        assert_eq!(state["services"]["penpot"]["auth"], "own");
        assert_eq!(services.state()["services"]["outline"]["url"], Value::Null);
        services.set_url(&store, "gitea", "").expect("clearing it");
        assert_eq!(services.state()["services"]["gitea"]["url"], Value::Null);
        assert_eq!(store.kv_get(&key("gitea", "url")), None);
    }

    #[test]
    fn a_new_address_forgets_what_was_known_of_the_old_one() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("a store in memory");
        store.kv_set(&key("gitea", "url"), "https://git.example.com/").expect("a stored address");
        store.kv_set(&key("gitea", "version"), "1.22.0").expect("a stored version");
        store.kv_set(&key("gitea", "latest"), "1.23.0").expect("a stored release");
        store.kv_set(&key("gitea", "checked"), "1234").expect("a stored check");
        store.kv_set(&key("gitea", "update"), "cd /srv/gitea && docker compose up -d").expect("a stored update");
        let services = Services::new(&store);
        assert_eq!(services.state_local()["services"]["gitea"]["updateAvailable"], true);

        // The same address, however written, is the same instance: nothing is forgotten.
        services.set_url(&store, "gitea", "https://git.example.com").expect("the same address");
        assert_eq!(services.state_local()["services"]["gitea"]["version"], "1.22.0");

        services.set_url(&store, "gitea", "https://other.example.com").expect("another address");
        let state = services.state_local();
        assert_eq!(state["services"]["gitea"]["version"], Value::Null);
        assert_eq!(state["services"]["gitea"]["latest"], Value::Null);
        assert_eq!(state["services"]["gitea"]["checkedAt"], Value::Null);
        assert_eq!(state["services"]["gitea"]["update"], Value::Null);
        assert_eq!(state["services"]["gitea"]["updateAvailable"], false);
        assert_eq!(store.kv_get(&key("gitea", "version")), None);
        assert_eq!(store.kv_get(&key("gitea", "latest")), None);
        assert_eq!(store.kv_get(&key("gitea", "checked")), None);
        assert_eq!(store.kv_get(&key("gitea", "update")), None);
    }

    #[test]
    fn an_update_command_is_kept_and_can_be_cleared() {
        let store = Store::open(std::path::Path::new(":memory:")).expect("a store in memory");
        let services = Services::new(&store);
        services.set_update(&store, "gitea", "  docker compose pull && docker compose up -d  ").expect("a command");
        assert_eq!(
            services.state_local()["services"]["gitea"]["update"],
            "docker compose pull && docker compose up -d"
        );
        assert_eq!(services.state()["services"]["gitea"]["update"], Value::Null, "a phone never sees the command");
        assert_eq!(
            store.kv_get(&key("gitea", "update")),
            Some("docker compose pull && docker compose up -d".to_owned())
        );
        services.set_update(&store, "gitea", " ").expect("clearing it");
        assert_eq!(services.state_local()["services"]["gitea"]["update"], Value::Null);
        assert_eq!(store.kv_get(&key("gitea", "update")), None);
    }

    #[test]
    fn release_tags_lose_their_prefix() {
        assert_eq!(tag_version("v1.23.0"), "1.23.0");
        assert_eq!(tag_version("release-5.3.1"), "5.3.1");
        assert_eq!(tag_version("release-v5.3.1"), "5.3.1");
        assert_eq!(tag_version("version-2.1.0"), "2.1.0");
        assert_eq!(tag_version("@4.2.0"), "4.2.0");
        assert_eq!(tag_version("@scope/4.2.0"), "4.2.0");
        assert_eq!(tag_version("  v9.9.9  "), "9.9.9");
        assert_eq!(tag_version("29.0.0+dev-160"), "29.0.0+dev-160");
    }

    #[test]
    fn a_later_version_is_newer() {
        assert!(newer("1.23.0", "1.22.1"));
        assert!(newer("2.0", "1.99.99"));
        assert!(!newer("1.22.0", "1.22.0"));
        // A missing trailing part is a zero, not a different build.
        assert!(!newer("1.22", "1.22.0"));
        assert!(!newer("1.22.0", "1.22"));
        assert!(newer("1.22.1", "1.22"));
        assert!(!newer("1.21.9", "1.22.0"));
        assert!(!newer("", "1.0"));
    }

    #[test]
    fn an_answer_longer_than_the_cap_is_cut_on_a_character_boundary() {
        assert_eq!(cut(b"hello"), "hello");
        // A three-byte character straddling the 64 KiB limit must not leave half of it behind.
        let mut bytes = vec![b'a'; 64 * 1024 - 1];
        bytes.extend_from_slice("€".as_bytes());
        let text = cut(&bytes);
        assert!(text.ends_with("[output cut]"));
        let kept = text.trim_end_matches("\n[output cut]");
        assert_eq!(kept.len(), 64 * 1024 - 1);
        // Everything kept is the text that was there, and it is valid on its own.
        assert!(kept.bytes().all(|byte| byte == b'a'));
    }

    #[cfg(unix)]
    #[test]
    fn a_timeout_ends_the_group_the_shell_leads() {
        // The negative PID is the shell's own group, so the daemon it started goes with it.
        assert_eq!(kill_line(4321), ("kill", vec!["-KILL".to_owned(), "-4321".to_owned()]));
    }

    #[cfg(windows)]
    #[test]
    fn a_timeout_ends_the_tree_the_shell_leads() {
        assert_eq!(
            kill_line(4321),
            ("taskkill", vec!["/PID".to_owned(), "4321".to_owned(), "/T".to_owned(), "/F".to_owned()])
        );
    }
}
