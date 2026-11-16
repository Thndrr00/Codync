//! OpenDesign: the design studio this computer runs under the host's control. The desktop app
//! opens its own web UI; its data lives next to the host's.
//!
//! The installation is either the bundle that ships beside the host (`resources/opendesign`) or
//! the folder the person chose. The host starts its daemon on a free port with the token from the
//! credential vault, waits for `/api/health`, and stops the whole process tree when the service
//! goes away. The bundled Node.js (`resources/node`) is preferred over the one on PATH.

use crate::LockExt;
use crate::agent::backends;
use crate::agent::process::Process;
use crate::hub::Hub;
use crate::service;
use crate::store::Store;
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::sync::broadcast;

/// The oldest Node.js major that runs the OpenDesign daemon.
const NODE_MAJOR: u32 = 22;
/// The daemon builds its web UI and opens its database on a first start, so the wait is patient.
const READY_TIMEOUT: Duration = Duration::from_secs(120);
const DEFAULT_PORT: u16 = 7456;
const LOG_CAP: usize = 16 * 1024;
/// How long a folder-size measurement stays fresh; Settings reads the state often.
const SPACE_TTL: Duration = Duration::from_secs(30);

const KV_PATH: &str = "opendesign.path";
const KV_PORT: &str = "opendesign.port";
const KV_ENABLED: &str = "opendesign.enabled";
/// The daemon's bearer token (`OD_API_TOKEN`), kept in the credential vault.
const KV_TOKEN: &str = "opendesign.token";

/// The documented entry first, then the names an OpenDesign build may use.
const ENTRIES: [&str; 4] = ["dist/cli.js", "dist/daemon.js", "dist/server.js", "dist/index.js"];

#[derive(Clone, Debug, PartialEq, Eq)]
enum State {
    Stopped,
    Starting,
    Running,
    /// No OpenDesign install is present; the state names where it belongs.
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
}

/// The OpenDesign service: its settings, the child process, and the state clients display.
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
}

impl OpenDesign {
    pub fn new(store: &Store, events: broadcast::Sender<Value>) -> Self {
        let settings = Settings {
            path: kv(store, KV_PATH).map(PathBuf::from),
            port: kv(store, KV_PORT).and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_PORT),
            enabled: kv(store, KV_ENABLED).as_deref() == Some("1"),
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
            space: Mutex::new((0, Instant::now() - SPACE_TTL)),
        }
    }

    /// What clients show: the settings, the state, where the studio runs, its log and space.
    pub fn state(&self) -> Value {
        let settings = self.settings.locked().clone();
        let state = self.state.locked();
        let url = matches!(*state, State::Running).then(|| format!("http://127.0.0.1:{}", settings.port));
        let path = install_dir(&settings).unwrap_or_else(|| target_dir(&settings));
        json!({
            "enabled": settings.enabled,
            "state": state.name(),
            "error": match &*state {
                State::Error(e) => Some(e.clone()),
                State::Missing => Some(missing_message(&settings)),
                _ => None,
            },
            "url": url,
            "port": settings.port,
            "path": path.to_string_lossy(),
            "logTail": self.log_tail(),
            "space": self.space_used(),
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

    fn set_state(&self, state: State) {
        if *self.state.locked() == state {
            return;
        }
        *self.state.locked() = state;
        self.broadcast();
    }

    /// The clients' view of the service.
    fn broadcast(&self) {
        let _ = self.events.send(json!({ "type": "opendesign", "opendesign": self.state() }));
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
        Ok(())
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

    /// Stops the daemon (the service stays on for the next host start).
    pub async fn stop(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.stop_process().await;
        *self.live.locked() = None;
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
            self.stop().await;
        }
        if self.enabled() {
            self.start(hub);
        } else if self.active() {
            self.stop().await;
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
            Ok(()) if self.generation.load(Ordering::SeqCst) == generation => self.watch_exit(generation),
            Ok(()) => {}
            Err(e) if self.generation.load(Ordering::SeqCst) == generation => {
                // A failed start must not leave the half-started daemon behind.
                self.stop_process().await;
                *self.live.locked() = None;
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
        let data = service::data_dir().join("opendesign");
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
        *self.live.locked() = Some((format!("http://127.0.0.1:{port}"), token));
        self.set_state(State::Running);
        self.broadcast();
        Ok(())
    }

    /// A watchdog: the daemon died on its own, so the state says what it last printed.
    fn watch_exit(self: Arc<Self>, generation: u64) {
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

/// The install folder the host runs: the person's own when chosen, else the bundle beside it.
fn install_dir(settings: &Settings) -> Option<PathBuf> {
    if let Some(path) = &settings.path {
        return entry_point(path).map(|_| path.clone());
    }
    bundled_install()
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
            Ok(_) => entry.metadata().map(|m| m.len()).unwrap_or(0),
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
        let settings = Settings { path: Some(path.clone()), port: DEFAULT_PORT, enabled: false };
        let message = missing_message(&settings);
        assert!(message.starts_with("OpenDesign isn't installed at "));
        assert!(message.contains(&path.to_string_lossy().to_string()));
        assert!(message.ends_with('.'));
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
