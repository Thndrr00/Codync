//! `OpenDesign`: the design studio this computer runs under the host's control. The desktop app
//! opens its own web UI; its data lives next to the host's.
//!
//! The installation is either the bundle that ships beside the host (`resources/opendesign`) or
//! the folder the person chose. The host starts its daemon on a free port with the token from the
//! credential vault, waits for `/api/health`, and stops the whole process tree when the service
//! goes away. The bundled Node.js (`resources/node`) is preferred over the one on PATH.
//!
//! A managed install updates itself from `OpenDesign`'s GitHub releases ([`update`]): the person picks
//! a channel and a minor pin, the host downloads, verifies, unpacks and smoke-tests a build before
//! it switches `current`, and restores the build that was running when anything fails.

pub mod account;
mod backup;
pub(crate) mod update;

use crate::LockExt;
use crate::agent::backends;
use crate::agent::process::Process;
use crate::hub::Hub;
use crate::service;
use crate::store::Store;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::sync::broadcast;

/// The oldest Node.js major that runs the `OpenDesign` daemon (0.27's `engines.node` is `~24`).
const NODE_MAJOR: u32 = 24;
/// The daemon builds its web UI and opens its database on a first start, so the wait is patient.
const READY_TIMEOUT: Duration = Duration::from_secs(120);
const DEFAULT_PORT: u16 = 7456;
const LOG_CAP: usize = 16 * 1024;
/// How long a folder-size measurement stays fresh; Settings reads the state often.
const SPACE_TTL: Duration = Duration::from_secs(30);

const KV_PATH: &str = "opendesign.path";
const KV_PORT: &str = "opendesign.port";
const KV_ENABLED: &str = "opendesign.enabled";
/// Keep the last artifact page in the window while the daemon is down (`studioOffline`).
const KV_OFFLINE: &str = "opendesign.offline";
/// The daemon's bearer token (`OD_API_TOKEN`), kept in the credential vault.
const KV_TOKEN: &str = "opendesign.token";

/// The connector a running studio offers the bots when its daemon speaks MCP over HTTP.
const CONNECTOR_ID: &str = "open-design";
/// Where the pinned local builds live. No download ever happens here: a build is put there by hand
/// (or by a future installer) and `current` is the one the host runs.
const VERSIONS_PATH: &str = ".codync/opendesign/versions";
const CURRENT_PATH: &str = ".codync/opendesign/current";

/// One sentence for a studio whose data folder this computer can't share.
const NO_DATA_FOLDER: &str = "The OpenDesign studio doesn't expose a data folder this computer owns, so its projects can't be shared; use OpenDesign's own export instead.";

/// The documented entry first, then the names an `OpenDesign` build may use.
const ENTRIES: [&str; 4] = ["dist/cli.js", "dist/daemon.js", "dist/server.js", "dist/index.js"];

#[derive(Clone, Debug, PartialEq, Eq)]
enum State {
    Stopped,
    Starting,
    Running,
    /// No `OpenDesign` install is present; the state names where it belongs.
    Missing,
    Error(String),
}

impl State {
    fn name(&self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::Starting => "starting",
            Self::Running => "running",
            Self::Missing => "missing",
            Self::Error(_) => "error",
        }
    }
}

#[derive(Clone)]
struct Settings {
    /// The person's own install; `None` uses the bundle beside the host.
    path: Option<PathBuf>,
    port: u16,
    enabled: bool,
    /// Show the last artifact page in the window when the daemon isn't answering.
    offline: bool,
}

/// The `OpenDesign` service: its settings, the child process, and the state clients display.
pub struct OpenDesign {
    settings: Mutex<Settings>,
    state: Mutex<State>,
    process: tokio::sync::Mutex<Option<Process>>,
    /// The tail of the daemon's output, for the Settings log and error messages.
    log: Mutex<Vec<u8>>,
    /// Bumped by every stop and start, so a stale run task can't overwrite the state
    /// a newer stop or start already set.
    generation: AtomicU64,
    events: broadcast::Sender<Value>,
    /// Where the running daemon answers and the token its requests carry, for the desktop's
    /// window. Loopback only; never part of `state()`.
    live: Mutex<Option<(String, String)>>,
    /// Data-folder bytes and when they were measured.
    space: Mutex<(u64, Instant)>,
    /// The managed-engine updater: the channel and pin the person chose, and what the last check,
    /// download and switch found (`openDesignUpdatePolicy`, `openDesignUpdateCheck`).
    pub(crate) update: Mutex<update::Updater>,
    /// One download-and-switch at a time; a second apply waits instead of unpacking over the first.
    pub(crate) updating: tokio::sync::Mutex<()>,
}

impl OpenDesign {
    pub fn new(store: &Store, events: broadcast::Sender<Value>) -> Self {
        let settings = Settings {
            path: kv(store, KV_PATH).map(PathBuf::from),
            port: kv(store, KV_PORT).and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_PORT),
            enabled: kv(store, KV_ENABLED).as_deref() == Some("1"),
            offline: kv(store, KV_OFFLINE).as_deref() == Some("1"),
        };
        let state = if install_dir(&settings).is_none() { State::Missing } else { State::Stopped };
        Self {
            settings: Mutex::new(settings),
            state: Mutex::new(state),
            process: tokio::sync::Mutex::default(),
            log: Mutex::default(),
            generation: AtomicU64::new(0),
            events,
            live: Mutex::default(),
            space: Mutex::new((0, Instant::now().checked_sub(SPACE_TTL).unwrap())),
            update: Mutex::new(update::Updater::load(store)),
            updating: tokio::sync::Mutex::default(),
        }
    }

    /// What clients show: the settings, the state, where the studio runs, its log and space.
    pub fn state(&self) -> Value {
        let settings = self.settings.locked().clone();
        let state = self.state.locked();
        let url = matches!(*state, State::Running).then(|| format!("http://127.0.0.1:{}", settings.port));
        let path = install_dir(&settings).unwrap_or_else(|| target_dir(&settings));
        let data = data_folder();
        json!({
            "enabled": settings.enabled,
            "offline": settings.offline,
            "state": state.name(),
            "error": match &*state {
                State::Error(e) => Some(e.clone()),
                State::Missing => Some(missing_message(&settings)),
                _ => None,
            },
            "url": url,
            "port": settings.port,
            "path": path.to_string_lossy(),
            "version": package_version(&path),
            "dataPath": data.to_string_lossy(),
            "logTail": self.log_tail(),
            "space": self.space_used(),
            "update": self.update_view(),
        })
    }

    pub fn enabled(&self) -> bool {
        self.settings.locked().enabled
    }

    /// The running daemon's address and token, for the desktop's main process. `None` when
    /// Codync doesn't own a running studio, so the person's own daemon stays in use.
    pub fn studio(&self) -> Option<(String, String)> {
        if *self.state.locked() != State::Running {
            return None;
        }
        self.live.locked().clone()
    }

    /// The data folder Codync hands the studio (`OD_DATA_DIR`). It always names the folder; whether
    /// the daemon actually keeps its projects there is what [`studio_data`](Self::studio_data) checks.
    pub fn data_folder(&self) -> PathBuf {
        data_folder()
    }

    /// The studio's data folder, only when the running daemon exposes one this computer can share
    /// (`<data>/projects` exists). One clear sentence otherwise.
    pub fn studio_data(&self) -> Result<PathBuf> {
        let state = self.state.locked().clone();
        ensure!(
            state == State::Running,
            "The OpenDesign studio isn't running; start it in Settings → OpenDesign first."
        );
        owned_data_folder(&data_folder())
    }

    /// The installed version, every pinned local build and whether a newer one is ready
    /// (`openDesignUpdate`). No network: only the folders in `~/.codync/opendesign/versions`.
    pub fn update_info(&self) -> Value {
        let settings = self.settings.locked().clone();
        update_report(install_dir(&settings).as_deref(), &versions_root())
    }

    /// `openDesignBackups {}`: the zips kept beside the data folder, newest first, with their
    /// sizes. Reading the folder never starts or stops the studio.
    pub fn backups(&self) -> Value {
        backup::list()
    }

    /// `backupOpenDesign {}`: zips the data folder because the person asked. The studio has to be
    /// stopped: its database is written while it runs, and a zip of a half-written database would
    /// restore as a broken studio.
    pub async fn backup_now(self: &Arc<Self>, _hub: &Arc<Hub>) -> Result<Value> {
        ensure!(!self.active(), "Stop OpenDesign before backing up its data; a running studio keeps writing to it.");
        // Zipping a large data folder blocks, so it runs off the async runtime.
        let backed = tokio::task::spawn_blocking(backup::now).await.context("backing up the studio data")?;
        let path = backed.context("The studio has no data folder to back up yet; start it once, then try again.")?;
        let mut answer = backup::list();
        answer["created"] = json!(path.to_string_lossy());
        Ok(answer)
    }

    /// Switches `current` to a pinned local build and restarts the studio from it
    /// (`rollbackOpenDesign`). The switch itself renames over the old link, so a half-written link
    /// is never what the next start reads.
    pub async fn rollback(self: &Arc<Self>, hub: &Arc<Hub>, version: &str) -> Result<Value> {
        let target = version_dir(&versions_root(), version)?;
        ensure!(entry_point(&target).is_some(), "that version isn't an OpenDesign install");
        switch_current(&current_link(), &target)?;
        {
            let mut settings = self.settings.locked();
            settings.path = Some(current_link());
            settings.enabled = true;
        }
        self.persist(&hub.store)?;
        self.stop(&hub.store).await;
        self.start(hub);
        self.broadcast();
        Ok(self.state())
    }

    fn set_state(&self, state: State) {
        if *self.state.locked() == state {
            return;
        }
        *self.state.locked() = state;
        self.broadcast();
    }

    /// The clients' view of the service. The update is repeated at the top level, so a client that
    /// only reads events sees `{installed, latest, available}` without the whole service payload.
    fn broadcast(&self) {
        let state = self.state();
        let update = state["update"].clone();
        let _ = self.events.send(json!({ "type": "opendesign", "opendesign": state, "update": update }));
    }

    fn active(&self) -> bool {
        matches!(*self.state.locked(), State::Starting | State::Running)
    }

    fn persist(&self, store: &Store) -> Result<()> {
        let settings = self.settings.locked();
        match &settings.path {
            Some(path) => store.kv_set(KV_PATH, &path.to_string_lossy())?,
            None => store.kv_delete(KV_PATH)?,
        }
        store.kv_set(KV_PORT, &settings.port.to_string())?;
        store.kv_set(KV_ENABLED, if settings.enabled { "1" } else { "0" })?;
        store.kv_set(KV_OFFLINE, if settings.offline { "1" } else { "0" })?;
        Ok(())
    }

    /// `studioOffline {on}`: keep the last artifact page in the window while the daemon is down. The
    /// desktop's start page reads it from `state()` and serves the cached page it holds.
    pub fn set_offline(&self, store: &Store, on: bool) -> Result<Value> {
        self.settings.locked().offline = on;
        store.kv_set(KV_OFFLINE, if on { "1" } else { "0" })?;
        self.broadcast();
        Ok(json!({"on": on}))
    }

    /// The state with nothing running: `missing` without an install, else `stopped`.
    fn idle(&self) {
        let settings = self.settings.locked().clone();
        let state = if install_dir(&settings).is_none() { State::Missing } else { State::Stopped };
        self.set_state(state);
    }

    /// Kicks off a start when it isn't already under way; the run happens in the background.
    pub fn start(self: &Arc<Self>, hub: &Arc<Hub>) {
        if !self.enabled() || self.active() {
            return;
        }
        let settings = self.settings.locked().clone();
        if install_dir(&settings).is_none() {
            self.set_state(State::Missing);
            return;
        }
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        self.set_state(State::Starting);
        tokio::spawn(self.clone().run(generation, hub.clone()));
    }

    /// Stops the daemon (the service stays on for the next host start) and takes its connector out of
    /// the bots: a stopped studio has no MCP server to reach.
    pub async fn stop(&self, store: &Store) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.stop_process().await;
        *self.live.locked() = None;
        crate::design::capabilities::forget();
        if let Err(e) = crate::market::remove_connector(store, CONNECTOR_ID) {
            tracing::warn!(error = format!("{e:#}"), "removing the OpenDesign connector");
        }
        self.idle();
    }

    /// Applies `setOpenDesignService`: an install folder, a preferred port, the on/off switch,
    /// or `restart` to pick up the files on disk again. A changed setting comes back running
    /// when the service is on.
    pub async fn configure(self: &Arc<Self>, hub: &Arc<Hub>, b: &Value) -> Result<()> {
        let mut changed = false;
        if let Some(path) = b.get("path") {
            match path.as_str().map(str::trim).filter(|p| !p.is_empty()) {
                Some(path) => {
                    let path = PathBuf::from(path);
                    check_install(&path)?;
                    self.settings.locked().path = Some(path);
                }
                None => self.settings.locked().path = None,
            }
            changed = true;
        }
        if let Some(port) = b.get("port") {
            let port = port.as_u64().context("`port` must be a number")?;
            ensure!(port >= 1024, "that port is reserved; pick one of 1024 or higher");
            self.settings.locked().port = u16::try_from(port).context("`port` must be 65535 or lower")?;
            changed = true;
        }
        if let Some(enabled) = b.get("enabled") {
            self.settings.locked().enabled = enabled.as_bool().context("`enabled` must be a boolean")?;
            changed = true;
        }
        if b["restart"].as_bool().unwrap_or(false) {
            // Update: run the files on disk again, even after an app update replaced them.
            self.settings.locked().enabled = true;
            changed = true;
        }
        if changed {
            self.persist(&hub.store)?;
        }
        if changed && self.active() {
            self.stop(&hub.store).await;
        }
        if self.enabled() {
            self.start(hub);
        } else if self.active() {
            self.stop(&hub.store).await;
        }
        if !self.active() {
            self.idle();
        }
        self.broadcast();
        Ok(())
    }

    /// Kills the owned process if there is one.
    async fn stop_process(&self) {
        if let Some(mut process) = self.process.lock().await.take() {
            process.kill().await;
        }
    }

    /// The start's whole life: launch, wait for readiness, then watch for a crash.
    async fn run(self: Arc<Self>, generation: u64, hub: Arc<Hub>) {
        match self.launch(generation, &hub).await {
            Ok(()) if self.generation.load(Ordering::SeqCst) == generation => self.watch_exit(generation, hub.clone()),
            Ok(()) => {}
            Err(e) if self.generation.load(Ordering::SeqCst) == generation => {
                // A failed start must not leave the half-started daemon behind.
                self.stop_process().await;
                *self.live.locked() = None;
                crate::design::capabilities::forget();
                if let Err(e) = crate::market::remove_connector(&hub.store, CONNECTOR_ID) {
                    tracing::warn!(error = format!("{e:#}"), "removing the OpenDesign connector");
                }
                let tail = self.log_hint();
                self.set_state(State::Error(with_tail(format!("{e:#}"), &tail)));
            }
            Err(_) => {}
        }
    }

    async fn launch(self: &Arc<Self>, generation: u64, hub: &Arc<Hub>) -> Result<()> {
        let settings = self.settings.locked().clone();
        let install = install_dir(&settings).ok_or_else(|| anyhow!(missing_message(&settings)))?;
        let entry = entry_point(&install)
            .ok_or_else(|| anyhow!("that folder isn't an OpenDesign install (missing dist/cli.js)"))?;
        let node = tokio::task::spawn_blocking(node_binary).await?.context("Node.js for the OpenDesign daemon")?;

        // The token is the daemon's bearer token; the vault holds it, never the database in clear.
        crate::market::vault::unlock(hub.clone()).await.context("unlocking credential storage for OpenDesign")?;
        let token = token(&hub.store)?;
        let data = data_folder();
        tokio::fs::create_dir_all(&data).await.context("preparing the OpenDesign data folder")?;

        // The preferred port when it's free, else whichever the system hands out.
        let port = free_port(settings.port).await?;
        self.settings.locked().port = port;
        if let Err(e) = self.persist(&hub.store) {
            tracing::warn!(error = format!("{e:#}"), "saving the OpenDesign port");
        }

        let mut command = Command::new(&node);
        command
            .arg(&entry)
            .arg("serve")
            .arg("--port")
            .arg(port.to_string())
            .arg("--host")
            .arg("127.0.0.1")
            .current_dir(&install)
            .env("OD_API_TOKEN", &token)
            .env("OD_PORT", port.to_string())
            .env("PORT", port.to_string())
            .env("OD_HOST", "127.0.0.1")
            .env("OD_DATA_DIR", &data)
            .env("NODE_ENV", "production")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        Process::prepare(&mut command);
        let mut child = command.spawn().with_context(|| format!("starting OpenDesign on port {port}"))?;
        self.pump(child.stdout.take());
        self.pump(child.stderr.take());
        let process = Process::new(child)?;
        *self.process.lock().await = Some(process);

        // Ready when /api/health answers, watching for the daemon dying before that.
        let health_url = format!("http://127.0.0.1:{port}/api/health");
        let deadline = tokio::time::Instant::now() + READY_TIMEOUT;
        loop {
            if self.generation.load(Ordering::SeqCst) != generation {
                return Ok(()); // a stop or new start took over
            }
            if self.exited().await? {
                bail!("OpenDesign stopped before it was ready{}", tail_hint(&self.log_hint()));
            }
            if health(&health_url, &token).await {
                break;
            }
            if tokio::time::Instant::now() > deadline {
                bail!("OpenDesign didn't come up within two minutes{}", tail_hint(&self.log_hint()));
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
        *self.live.locked() = Some((format!("http://127.0.0.1:{port}"), token.clone()));
        self.set_state(State::Running);
        // A new daemon answers with new capabilities; the next adapter probe asks it again.
        crate::design::capabilities::forget();
        // The studio's own agent is separate from the bots. When its daemon speaks MCP over HTTP,
        // register that endpoint so a bot can drive the studio's projects, and read the tools it
        // really lists so its file writers are known: each waits for the owner's approval. 0.27 has
        // no HTTP MCP endpoint; it serves the stdio command at `/api/mcp/install-info`, which is
        // registered the same way (`open-design`, refreshed on every start and removed on stop).
        // Without either, the design source (`designProjects`, `read_design_file`) stays the only
        // way in, and the window is where the person keeps working.
        let base = format!("http://127.0.0.1:{port}");
        let http = crate::mcp::studio::surface(&base, &token).await;
        match &http {
            Ok(Some(surface)) if self.generation.load(Ordering::SeqCst) == generation => {
                let endpoint = format!("{base}{}", surface.path);
                if let Err(e) = connect_http_bots(&hub.store, &endpoint, &token) {
                    tracing::warn!(error = format!("{e:#}"), "registering the OpenDesign connector");
                }
                match crate::mcp::studio::request_writes(&hub.store, surface) {
                    Ok(names) if names.is_empty() => {
                        tracing::info!("OpenDesign lists no write tools; its studio stays read-only over MCP");
                    }
                    Ok(_) => {}
                    Err(e) => {
                        tracing::warn!(error = format!("{e:#}"), "requesting the OpenDesign write tools");
                    }
                }
            }
            Ok(Some(_)) => {}
            Ok(None) => {
                tracing::info!("OpenDesign exposes no HTTP MCP endpoint; asking for its stdio command");
            }
            Err(e) => {
                tracing::info!(error = format!("{e:#}"), "asking OpenDesign for its HTTP MCP endpoint");
            }
        }
        if http.is_err() || matches!(&http, Ok(None)) {
            match crate::mcp::studio::install_info(&base, &token).await {
                Ok(install) if self.generation.load(Ordering::SeqCst) == generation => {
                    match connect_stdio_bots(&hub.store, &install) {
                        Ok(()) => tracing::info!(
                            command = %install.command,
                            "OpenDesign offers a stdio MCP server; registered the open-design connector"
                        ),
                        Err(e) => tracing::warn!(error = format!("{e:#}"), "registering the OpenDesign connector"),
                    }
                }
                Ok(_) => {}
                Err(e) => {
                    tracing::info!(error = format!("{e:#}"), "OpenDesign exposes no MCP server");
                }
            }
        }
        self.broadcast();
        Ok(())
    }

    /// The running daemon's pid, for the computer health panel.
    pub async fn pid(&self) -> Option<u32> {
        self.process.lock().await.as_ref().and_then(Process::pid)
    }

    /// A watchdog: the daemon died on its own, so the state says what it last printed.
    fn watch_exit(self: Arc<Self>, generation: u64, hub: Arc<Hub>) {
        tokio::spawn(async move {
            loop {
                match self.exited().await {
                    Ok(false) => {}
                    Ok(true) | Err(_) => break,
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            // A stop already set the state; only a crash needs a message.
            if self.generation.load(Ordering::SeqCst) == generation && *self.state.locked() == State::Running {
                *self.live.locked() = None;
                crate::design::capabilities::forget();
                if let Err(e) = crate::market::remove_connector(&hub.store, CONNECTOR_ID) {
                    tracing::warn!(error = format!("{e:#}"), "removing the OpenDesign connector");
                }
                self.set_state(State::Error(format!("OpenDesign stopped unexpectedly{}", tail_hint(&self.log_hint()))));
            }
        });
    }

    /// Whether the owned process has exited (and whether there is one).
    async fn exited(&self) -> Result<bool> {
        let guard = self.process.lock().await;
        match &*guard {
            Some(p) => Ok(p.exited()?),
            None => Ok(true),
        }
    }

    /// Keeps the tail of the daemon's output for the Settings log and error messages.
    fn pump(self: &Arc<Self>, stream: Option<impl tokio::io::AsyncRead + Unpin + Send + 'static>) {
        let Some(mut stream) = stream else { return };
        let this = self.clone();
        tokio::spawn(async move {
            let mut buf = [0u8; 8192];
            loop {
                match stream.read(&mut buf).await {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        let mut log = this.log.locked();
                        log.extend_from_slice(&buf[..n]);
                        let overflow = log.len().saturating_sub(LOG_CAP);
                        if overflow > 0 {
                            log.drain(..overflow);
                        }
                    }
                }
            }
        });
    }

    /// The end of the daemon's output, for the Settings log.
    fn log_tail(&self) -> String {
        let log = self.log.locked();
        String::from_utf8_lossy(&log).into_owned()
    }

    /// The last few lines, for an error message.
    fn log_hint(&self) -> String {
        let log = self.log.locked();
        let text = String::from_utf8_lossy(&log);
        let mut lines: Vec<&str> = text.lines().rev().take(3).collect();
        lines.reverse();
        lines.join(" | ")
    }

    /// Bytes under the daemon's data folder, measured at most every [`SPACE_TTL`].
    fn space_used(&self) -> u64 {
        let mut cached = self.space.locked();
        if cached.1.elapsed() < SPACE_TTL {
            return cached.0;
        }
        let bytes = folder_size(&service::data_dir().join("opendesign"));
        *cached = (bytes, Instant::now());
        bytes
    }
}

/// A saved setting.
fn kv(store: &Store, key: &str) -> Option<String> {
    store.kv_get(key)
}

/// The install folder the host runs: the bundle beside the host first, else the person's own folder.
/// A shipped build wins over a chosen one, so an app update always brings the studio it was tested
/// with; the chosen folder is the fallback when no bundle is present. A rollback to `current` is the
/// one chosen folder that wins, because the person asked for that pinned build.
fn install_dir(settings: &Settings) -> Option<PathBuf> {
    if let Some(path) = &settings.path
        && path == &current_link()
        && entry_point(path).is_some()
    {
        return Some(path.clone());
    }
    pick_install(bundled_install(), settings.path.as_deref())
}

/// The bundled install when there is one, else the chosen folder when it is a real install.
fn pick_install(bundled: Option<PathBuf>, chosen: Option<&Path>) -> Option<PathBuf> {
    bundled.or_else(|| chosen.filter(|path| entry_point(path).is_some()).map(Path::to_path_buf))
}

/// Where the studio belongs when there is none: the chosen folder, else the bundled one.
fn target_dir(settings: &Settings) -> PathBuf {
    settings.path.clone().unwrap_or_else(|| {
        bundled_candidates().into_iter().next().unwrap_or_else(|| PathBuf::from("resources/opendesign"))
    })
}

/// The one sentence a missing install shows, with its path.
fn missing_message(settings: &Settings) -> String {
    format!(
        "OpenDesign isn't installed at {}. Put the studio there, then start it again.",
        target_dir(settings).display()
    )
}

/// The data folder every managed studio is given (`OD_DATA_DIR`): its projects, uploads and database
/// live here, next to Codync's own data, and survive an app update.
fn data_folder() -> PathBuf {
    service::data_dir().join("opendesign")
}

/// The data folder only when the daemon actually keeps projects in it. A daemon that ignores
/// `OD_DATA_DIR` leaves no `projects` folder, and sharing with it would write files nobody reads.
fn owned_data_folder(data: &Path) -> Result<PathBuf> {
    ensure!(data.join("projects").is_dir(), NO_DATA_FOLDER);
    Ok(data.to_path_buf())
}

/// `version` from an install's `package.json`, when it has one.
fn package_version(install: &Path) -> Option<String> {
    let text = std::fs::read_to_string(install.join("package.json")).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    Some(value["version"].as_str()?.trim().to_owned()).filter(|version| !version.is_empty())
}

/// `~/.codync/opendesign/versions`: the pinned builds this computer already has.
fn versions_root() -> PathBuf {
    dirs::home_dir().unwrap_or_default().join(VERSIONS_PATH)
}

/// `~/.codync/opendesign/current`: the pinned build the host runs after a rollback.
fn current_link() -> PathBuf {
    dirs::home_dir().unwrap_or_default().join(CURRENT_PATH)
}

/// A pinned build by its version; the name is a plain component, never a path.
fn version_dir(root: &Path, version: &str) -> Result<PathBuf> {
    let version = version.trim();
    ensure!(!version.is_empty(), "`version` is required");
    ensure!(version != "." && version != "..", "that isn't a version name");
    ensure!(
        version.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+')),
        "that isn't a version name"
    );
    Ok(root.join(version))
}

/// The installed version, every local build, and the newest build ahead of what is installed.
/// Only local folders are read: nothing is downloaded or unpacked here.
fn update_report(installed_dir: Option<&Path>, root: &Path) -> Value {
    let installed = installed_dir.and_then(package_version);
    let mut versions: Vec<(String, PathBuf)> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .filter_map(|entry| {
            let path = entry.path();
            entry_point(&path)?;
            Some((package_version(&path)?, path))
        })
        .collect();
    versions.sort_by(|a, b| version_compare(&a.0, &b.0));
    let available = installed.as_deref().and_then(|current| {
        versions
            .iter()
            .filter(|(version, _)| version_compare(version, current) == std::cmp::Ordering::Greater)
            .map(|(version, _)| version.clone())
            .next_back()
    });
    let listed: Vec<Value> = versions
        .iter()
        .map(|(version, path)| {
            json!({
                "version": version,
                "path": path.to_string_lossy(),
                "current": installed.as_deref() == Some(version.as_str()),
            })
        })
        .collect();
    json!({"installed": installed, "available": available, "versions": listed})
}

/// Compares two dotted versions numerically, falling back to text for a suffix (`0.13.0-rc.1`).
fn version_compare(a: &str, b: &str) -> std::cmp::Ordering {
    let parts = |value: &str| -> Vec<String> {
        value.trim_start_matches('v').split(['.', '-', '+']).map(str::to_owned).collect()
    };
    let (a, b) = (parts(a), parts(b));
    for index in 0..a.len().max(b.len()) {
        let left = a.get(index).map_or("0", String::as_str);
        let right = b.get(index).map_or("0", String::as_str);
        let ordering = match (left.parse::<u64>(), right.parse::<u64>()) {
            (Ok(left), Ok(right)) => left.cmp(&right),
            _ => left.cmp(right),
        };
        if ordering != std::cmp::Ordering::Equal {
            return ordering;
        }
    }
    std::cmp::Ordering::Equal
}

/// Points `link` at `target` through a fresh link, then renames it over the old one: a reader sees
/// the old build or the new one, never a half-created link. Windows can't rename over a directory,
/// so there the old link is removed first.
fn switch_current(link: &Path, target: &Path) -> Result<()> {
    let parent = link.parent().context("the current link has no folder")?;
    std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    let staged = parent.join("current.tmp");
    remove_path(&staged)?;
    create_dir_link(target, &staged)
        .with_context(|| format!("linking {} to {}", staged.display(), target.display()))?;
    if let Ok(()) = std::fs::rename(&staged, link) {
        Ok(())
    } else {
        // Windows: the old junction still occupies the name.
        remove_path(link)?;
        std::fs::rename(&staged, link).with_context(|| format!("switching {} to {}", link.display(), target.display()))
    }
}

#[cfg(unix)]
fn create_dir_link(target: &Path, link: &Path) -> Result<()> {
    std::os::unix::fs::symlink(target, link).context("creating the current link")
}

#[cfg(windows)]
fn create_dir_link(target: &Path, link: &Path) -> Result<()> {
    if std::os::windows::fs::symlink_dir(target, link).is_ok() {
        return Ok(());
    }
    // A junction needs no privilege; `mklink /J` is how the shell makes one.
    let status = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .context("creating the current junction")?;
    ensure!(status.status.success(), "couldn't create the current junction");
    Ok(())
}

/// Removes a link or folder if it is there.
fn remove_path(path: &Path) -> Result<()> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => {
            std::fs::remove_file(path).with_context(|| format!("removing {}", path.display()))
        }
        // A folder, a directory link or a junction: `remove_dir` handles the link without touching
        // its target; a real folder with contents falls through to `remove_dir_all`.
        Ok(_) => match std::fs::remove_dir(path) {
            Ok(()) => Ok(()),
            Err(_) => match std::fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(_) => std::fs::remove_dir_all(path).with_context(|| format!("removing {}", path.display())),
            },
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Registers the running studio's HTTP MCP endpoint as the connector `open-design` (once; later
/// starts refresh its address and token).
fn connect_http_bots(store: &Store, url: &str, token: &str) -> Result<()> {
    let mut headers = BTreeMap::new();
    headers.insert("Authorization".to_owned(), format!("Bearer {token}"));
    save_connector(
        store,
        crate::market::Connector {
            id: CONNECTOR_ID.to_owned(),
            name: CONNECTOR_ID.to_owned(),
            description: "The OpenDesign studio on this computer".to_owned(),
            registry_name: None,
            catalog: None,
            command: None,
            args: vec![],
            env: BTreeMap::new(),
            url: Some(url.to_owned()),
            headers,
            oauth: None,
        },
    )
}

/// Registers the running studio's stdio MCP server (`od mcp`, as 0.27's install-info names it) as
/// the connector `open-design`. The connector carries the command's environment, so a packaged
/// studio's Electron runtime works the same way its own install snippet does.
fn connect_stdio_bots(store: &Store, install: &crate::mcp::studio::Install) -> Result<()> {
    save_connector(
        store,
        crate::market::Connector {
            id: CONNECTOR_ID.to_owned(),
            name: CONNECTOR_ID.to_owned(),
            description: "The OpenDesign studio on this computer".to_owned(),
            registry_name: None,
            catalog: None,
            command: Some(install.command.clone()),
            args: install.args.clone(),
            env: install.env.clone(),
            url: None,
            headers: BTreeMap::new(),
            oauth: None,
        },
    )
}

/// Saves `connector` under its id, replacing an earlier registration. Its own agent stays
/// separate: this is the studio's project surface only.
fn save_connector(store: &Store, connector: crate::market::Connector) -> Result<()> {
    crate::market::update_connectors(store, |all| {
        match all.iter_mut().find(|c| c.id == CONNECTOR_ID) {
            Some(existing) => *existing = connector.clone(),
            None => all.push(connector.clone()),
        }
        Ok(())
    })
}

/// The folders a bundle can sit in: beside the host (`Resources/opendesign` once packaged),
/// beside that host's `resources` folder, and the repository's `resources` in development.
fn bundled_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("opendesign"));
        candidates.push(dir.join("resources").join("opendesign"));
    }
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("resources").join("opendesign"));
    candidates
}

#[cfg(not(test))]
fn bundled_install() -> Option<PathBuf> {
    bundled_candidates().into_iter().find(|path| entry_point(path).is_some())
}

/// Tests never see a real bundle: a developer's checkout may have one.
#[cfg(test)]
fn bundled_install() -> Option<PathBuf> {
    None
}

/// The file the host runs inside an install.
fn entry_point(path: &Path) -> Option<PathBuf> {
    ENTRIES.iter().map(|rel| path.join(rel)).find(|file| file.is_file())
}

/// Whether the install folder has an entry point the host starts.
fn check_install(path: &Path) -> Result<()> {
    ensure!(
        path.is_dir() && entry_point(path).is_some(),
        "that folder isn't an OpenDesign install (missing dist/cli.js)"
    );
    Ok(())
}

/// Node.js for the daemon: the bundle beside the host first, then the computer's PATH.
fn node_binary() -> Result<PathBuf> {
    let node = bundled_node().or_else(|| backends::which("node")).context("Node.js isn't on this computer's PATH")?;
    let out = std::process::Command::new(&node).arg("--version").output().context("checking Node.js's version")?;
    let version = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    let major: u32 = version.trim_start_matches('v').split('.').next().unwrap_or_default().parse().unwrap_or(0);
    ensure!(major >= NODE_MAJOR, "OpenDesign needs Node.js {NODE_MAJOR} or newer; this computer has {version}");
    Ok(node)
}

/// The Node.js packaged in `resources/node`, in either the archive or the installed layout.
fn bundled_node() -> Option<PathBuf> {
    let dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    ["node/bin/node", "node/node", "node/node.exe", "node.exe", "node"]
        .into_iter()
        .map(|rel| dir.join(rel))
        .find(|path| path.is_file())
}

/// The preferred port when it's free; otherwise any free one.
async fn free_port(preferred: u16) -> Result<u16> {
    if let Ok(listener) = tokio::net::TcpListener::bind(("127.0.0.1", preferred)).await {
        return Ok(listener.local_addr().context("reading the OpenDesign port")?.port());
    }
    let listener =
        tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.context("finding a free port for OpenDesign")?;
    Ok(listener.local_addr().context("reading the OpenDesign port")?.port())
}

/// The daemon's bearer token: from the vault, created on a first start and kept.
fn token(store: &Store) -> Result<String> {
    if let Some(token) = crate::market::vault::read(store, KV_TOKEN)? {
        return Ok(token);
    }
    let token = format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());
    crate::market::vault::write(store, KV_TOKEN, &token)?;
    Ok(token)
}

/// One readiness probe; connection errors mean "not up yet".
async fn health(url: &str, token: &str) -> bool {
    matches!(
        crate::http().get(url).bearer_auth(token).timeout(Duration::from_secs(2)).send().await.ok(),
        Some(r) if r.status().is_success()
    )
}

/// Everything under `dir`, without following links.
fn folder_size(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    entries
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => folder_size(&entry.path()),
            Ok(_) => entry.metadata().map_or(0, |m| m.len()),
            Err(_) => 0,
        })
        .sum()
}

/// `message — what the daemon last printed`, when there is a print to cite.
fn with_tail(message: String, tail: &str) -> String {
    if tail.is_empty() { message } else { format!("{message} — {tail}") }
}

/// `: what the daemon last printed`, for messages that end on the tail.
fn tail_hint(tail: &str) -> String {
    if tail.is_empty() { ".".into() } else { format!(": {tail}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    fn temp_store() -> Store {
        let dir = std::env::temp_dir().join(format!("opendesign-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        Store::open(&dir.join("codync.db")).unwrap()
    }

    fn fake_install(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("opendesign-{name}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("dist")).unwrap();
        std::fs::write(dir.join("dist/cli.js"), "").unwrap();
        dir
    }

    #[test]
    fn settings_default_to_off_and_the_studio_missing() {
        let store = temp_store();
        let (events, _) = broadcast::channel(8);
        let a = OpenDesign::new(&store, events);
        let s = a.state();
        assert_eq!(s["enabled"], false);
        assert_eq!(s["offline"], false);
        assert_eq!(s["state"], "missing");
        assert_eq!(s["port"], DEFAULT_PORT);
        assert!(s["url"].is_null());
        assert!(s["path"].as_str().is_some_and(|p| p.ends_with("opendesign")));
        assert!(s["logTail"].as_str().is_some_and(str::is_empty));
        assert!(s["space"].as_u64().is_some());
    }

    #[test]
    fn a_missing_install_names_its_path_in_one_sentence() {
        let path = std::env::temp_dir().join(format!("opendesign-nowhere-{}", uuid::Uuid::new_v4()));
        let settings = Settings { path: Some(path.clone()), port: DEFAULT_PORT, enabled: false, offline: false };
        let message = missing_message(&settings);
        assert!(message.starts_with("OpenDesign isn't installed at "));
        assert!(message.contains(&path.to_string_lossy().to_string()));
        assert!(message.ends_with('.'));
    }

    #[test]
    fn a_studio_that_is_not_running_says_so_in_one_sentence() {
        let store = temp_store();
        let (events, _) = broadcast::channel(8);
        let a = OpenDesign::new(&store, events);
        let message = a.studio_data().unwrap_err().to_string();
        assert_eq!(message, "The OpenDesign studio isn't running; start it in Settings → OpenDesign first.");
        assert_eq!(message.matches('.').count(), 1, "one sentence");
    }

    #[test]
    fn a_studio_without_a_data_folder_says_so_in_one_sentence() {
        let data = std::env::temp_dir().join(format!("opendesign-data-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&data).unwrap();
        let refused = owned_data_folder(&data).unwrap_err().to_string();
        assert_eq!(refused, NO_DATA_FOLDER);
        assert_eq!(refused.matches('.').count(), 1, "one sentence");
        // A daemon that keeps its projects there is one this computer can share with.
        std::fs::create_dir_all(data.join("projects")).unwrap();
        assert_eq!(owned_data_folder(&data).unwrap(), data);
        let _ = std::fs::remove_dir_all(&data);
    }

    /// A pinned build: an install folder with its `package.json` version and an entry point.
    fn version_install(root: &Path, version: &str) -> PathBuf {
        let dir = root.join(version);
        std::fs::create_dir_all(dir.join("dist")).unwrap();
        std::fs::write(dir.join("dist/cli.js"), "").unwrap();
        std::fs::write(dir.join("package.json"), json!({"version": version}).to_string()).unwrap();
        dir
    }

    #[test]
    fn the_version_listing_finds_a_newer_pinned_build() {
        let root = std::env::temp_dir().join(format!("opendesign-versions-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        let older = version_install(&root, "0.12.0");
        version_install(&root, "0.13.0");
        // A folder without an entry point isn't a build the host could run.
        std::fs::create_dir_all(root.join("0.14.0")).unwrap();
        std::fs::write(root.join("0.14.0/package.json"), json!({"version": "0.14.0"}).to_string()).unwrap();
        let update = update_report(Some(&older), &root);
        assert_eq!(update["installed"], "0.12.0");
        assert_eq!(update["available"], "0.13.0", "the newest build ahead of the installed one");
        assert_eq!(update["versions"].as_array().unwrap().len(), 2);
        // Already on the newest: nothing to update to.
        let newest = root.join("0.13.0");
        assert!(update_report(Some(&newest), &root)["available"].is_null());
        // No install at all: the listing still names the builds.
        let none = update_report(None, &root);
        assert!(none["installed"].is_null());
        assert!(none["available"].is_null());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_rollback_switches_current_to_the_chosen_build() {
        let root = std::env::temp_dir().join(format!("opendesign-current-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        let first = version_install(&root, "0.12.0");
        let second = version_install(&root, "0.13.0");
        let link = root.join("current");
        switch_current(&link, &first).unwrap();
        assert_eq!(std::fs::canonicalize(&link).unwrap(), std::fs::canonicalize(&first).unwrap());
        switch_current(&link, &second).unwrap();
        assert_eq!(std::fs::canonicalize(&link).unwrap(), std::fs::canonicalize(&second).unwrap());
        // The switch replaces the link, not the builds.
        assert!(entry_point(&first).is_some() && entry_point(&second).is_some());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_version_name_can_not_leave_the_versions_folder() {
        let root = std::env::temp_dir();
        assert!(version_dir(&root, "0.13.0").is_ok());
        assert!(version_dir(&root, "../elsewhere").is_err());
        assert!(version_dir(&root, "a/b").is_err());
        assert!(version_dir(&root, "").is_err());
    }

    #[test]
    fn a_bundled_build_wins_over_a_chosen_folder() {
        let bundled = fake_install("bundled");
        let chosen = fake_install("chosen");
        assert_eq!(pick_install(Some(bundled.clone()), Some(&chosen)).unwrap(), bundled);
        assert_eq!(pick_install(None, Some(&chosen)).unwrap(), chosen);
        // A chosen folder that isn't an install never wins.
        assert!(pick_install(None, Some(Path::new("/nowhere/opendesign"))).is_none());
        let _ = std::fs::remove_dir_all(&bundled);
        let _ = std::fs::remove_dir_all(&chosen);
    }

    #[test]
    fn the_path_must_be_an_install() {
        let dir = std::env::temp_dir().join(format!("opendesign-hub-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("codync.db")).unwrap();
        *store.secret_key.locked() = Some(zeroize::Zeroizing::new(vec![0; 32]));
        let (events, _) = broadcast::channel(8);
        let a = Arc::new(OpenDesign::new(&store, events));
        let hub = Hub::new(
            store,
            "opendesign-path".into(),
            crate::remote::identity::Identity::load_or_create(&dir).unwrap(),
            "test".into(),
            0,
        );
        let rt = tokio::runtime::Runtime::new().unwrap();
        let bad = std::env::temp_dir().join(format!("opendesign-not-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&bad).unwrap();
        rt.block_on(a.configure(&hub, &json!({"path": bad.to_string_lossy()}))).unwrap_err();
        let good = fake_install("path");
        rt.block_on(a.configure(&hub, &json!({"path": good.to_string_lossy()}))).unwrap();
        assert_eq!(a.state()["state"], "stopped");
        assert_eq!(a.state()["path"], good.to_string_lossy().to_string());
        assert!(a.state()["url"].is_null());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&bad);
        let _ = std::fs::remove_dir_all(&good);
    }

    #[test]
    fn the_port_stays_in_the_user_range() {
        let dir = std::env::temp_dir().join(format!("opendesign-port-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("codync.db")).unwrap();
        let (events, _) = broadcast::channel(8);
        let a = Arc::new(OpenDesign::new(&store, events));
        let hub = Hub::new(
            store,
            "opendesign-port".into(),
            crate::remote::identity::Identity::load_or_create(&dir).unwrap(),
            "test".into(),
            0,
        );
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(a.configure(&hub, &json!({"port": 80}))).unwrap_err();
        rt.block_on(a.configure(&hub, &json!({"port": 7457}))).unwrap();
        assert_eq!(a.state()["port"], 7457);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_settings_change_reaches_the_clients() {
        let dir = std::env::temp_dir().join(format!("opendesign-sync-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("codync.db")).unwrap();
        let (events, mut rx) = broadcast::channel(16);
        let a = Arc::new(OpenDesign::new(&store, events));
        let hub = Hub::new(
            store,
            "opendesign-sync".into(),
            crate::remote::identity::Identity::load_or_create(&dir).unwrap(),
            "test".into(),
            0,
        );
        let good = fake_install("sync");
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            a.configure(&hub, &json!({"path": good.to_string_lossy()})).await.unwrap();
            // The path change broadcasts twice (the state and the settings snapshot); either carries it.
            let mut saw_path = false;
            while !saw_path {
                let ev = rx.recv().await.unwrap();
                assert_eq!(ev["type"], "opendesign");
                saw_path = ev["opendesign"]["path"] == good.to_string_lossy().to_string();
            }
            a.configure(&hub, &json!({"port": 7457})).await.unwrap();
            let mut saw_port = false;
            while !saw_port {
                let ev = rx.recv().await.unwrap();
                saw_port = ev["opendesign"]["port"] == 7457;
            }
        });
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&good);
    }

    #[test]
    fn enabling_persists_and_reflects() {
        let dir = std::env::temp_dir().join(format!("opendesign-enable-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("codync.db")).unwrap();
        let (events, _) = broadcast::channel(8);
        let a = Arc::new(OpenDesign::new(&store, events));
        let hub = Hub::new(
            store,
            "opendesign-enable".into(),
            crate::remote::identity::Identity::load_or_create(&dir).unwrap(),
            "test".into(),
            0,
        );
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            // No install in tests, so turning it on records the switch and reports `missing`
            // without spawning anything.
            a.configure(&hub, &json!({"enabled": true})).await.unwrap();
            assert_eq!(hub.store.kv_get(KV_ENABLED).as_deref(), Some("1"));
            assert_eq!(a.state()["enabled"], true);
            assert_eq!(a.state()["state"], "missing");
            a.configure(&hub, &json!({"enabled": false})).await.unwrap();
            assert_eq!(hub.store.kv_get(KV_ENABLED).as_deref(), Some("0"));
            assert_eq!(a.state()["enabled"], false);
        });
        let _ = std::fs::remove_dir_all(&dir);
    }
}
