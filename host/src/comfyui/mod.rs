//! ComfyUI: the image and video graph editor this computer runs under the host's control.
//!
//! The person points Codync at their ComfyUI checkout (a folder with `main.py`). The host starts it
//! with that folder's own Python (a `.venv`/`venv` when it has one, else the computer's), on a
//! loopback port, and waits for `/system_stats`. Settings, models and the queue are host state; the
//! desktop keeps the actions, while phones and the terminal read the sanitized overview.
//!
//! A backup keeps `user` (workflows, settings) and `extra_model_paths.yaml`, never models. The
//! managed update is a fast-forward of the checkout's git upstream, with a backup first and the
//! previous commit remembered for a rollback.

use crate::LockExt;
use crate::agent::backends;
use crate::agent::process::Process;
use crate::hub::Hub;
use crate::store::Store;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::sync::broadcast;

mod backup;
mod bootstrap;
mod models;
mod update;

const DEFAULT_PORT: u16 = 8188;
const READY_TIMEOUT: Duration = Duration::from_secs(180);
const LOG_CAP: usize = 16 * 1024;
const KV_PATH: &str = "comfyui.path";
const KV_PORT: &str = "comfyui.port";
const KV_ENABLED: &str = "comfyui.enabled";
/// The commit a managed update replaced; `comfyRollback` returns to it.
const KV_PREVIOUS: &str = "comfyui.previous";

#[derive(Clone, Debug, PartialEq, Eq)]
enum State {
    Stopped,
    Starting,
    Running,
    Error(String),
}

impl State {
    fn name(&self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::Starting => "starting",
            Self::Running => "running",
            Self::Error(_) => "error",
        }
    }
}

#[derive(Clone)]
struct Settings {
    path: Option<PathBuf>,
    port: u16,
    enabled: bool,
}

/// The ComfyUI service: its settings, process and what clients display.
pub struct ComfyUI {
    settings: Mutex<Settings>,
    state: Mutex<State>,
    process: tokio::sync::Mutex<Option<Process>>,
    log: Mutex<Vec<u8>>,
    generation: AtomicU64,
    events: broadcast::Sender<Value>,
    /// The commit the last managed update replaced, when there is one to return to.
    previous: Mutex<Option<String>>,
    /// One update, backup or rollback at a time.
    maintenance: tokio::sync::Mutex<()>,
    /// The first-run install's last phase, error and plan.
    bootstrap: Mutex<bootstrap::Bootstrap>,
}

impl ComfyUI {
    pub fn new(store: &Store, events: broadcast::Sender<Value>) -> Self {
        let settings = Settings {
            path: initial_path(store),
            port: kv(store, KV_PORT).and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_PORT),
            enabled: kv(store, KV_ENABLED).as_deref() == Some("1"),
        };
        Self {
            settings: Mutex::new(settings),
            state: Mutex::new(State::Stopped),
            process: tokio::sync::Mutex::default(),
            log: Mutex::default(),
            generation: AtomicU64::new(0),
            events,
            previous: Mutex::new(store.kv_get(KV_PREVIOUS).filter(|commit| !commit.trim().is_empty())),
            maintenance: tokio::sync::Mutex::default(),
            bootstrap: Mutex::default(),
        }
    }

    /// What clients show: settings, state, address and the last backup; no model or queue detail.
    pub fn state(&self) -> Value {
        let settings = self.settings.locked().clone();
        let state = self.state.locked().clone();
        json!({
            "enabled": settings.enabled,
            "state": state.name(),
            "error": match &state { State::Error(e) => Some(e.clone()), _ => None },
            "url": settings.path.is_some().then(|| format!("http://127.0.0.1:{}", settings.port)),
            "port": settings.port,
            "path": settings.path.as_ref().map(|p| p.to_string_lossy().into_owned()),
            "version": settings.path.as_deref().and_then(installed_version),
            "backup": backup::newest(),
            "bootstrap": self.bootstrap_summary(),
        })
    }

    /// The first-run install as the services card shows it: whether a checkout is present and the
    /// last install's phase, without the whole plan.
    fn bootstrap_summary(&self) -> Value {
        let state = self.bootstrap.locked();
        json!({
            "phase": state.phase.name(),
            "error": state.error,
            "needed": self.settings.locked().path.is_none(),
        })
    }

    /// `comfyStatus`: the state with the live queue and model folder count.
    pub async fn status(&self) -> Value {
        let mut view = self.state();
        let queue =
            self.queue().await.unwrap_or_else(|_| json!({"available": false, "running": 0, "pending": 0, "items": []}));
        view["queue"] = queue;
        view
    }

    pub fn enabled(&self) -> bool {
        self.settings.locked().enabled
    }

    fn active(&self) -> bool {
        matches!(*self.state.locked(), State::Starting | State::Running)
    }

    fn persist(&self, store: &Store) -> Result<()> {
        let s = self.settings.locked();
        if let Some(path) = &s.path {
            store.kv_set(KV_PATH, &path.to_string_lossy())?;
        }
        store.kv_set(KV_PORT, &s.port.to_string())?;
        store.kv_set(KV_ENABLED, if s.enabled { "1" } else { "0" })?;
        Ok(())
    }

    fn set_state(&self, state: State) {
        if *self.state.locked() == state {
            return;
        }
        *self.state.locked() = state;
        self.broadcast();
    }

    fn broadcast(&self) {
        let _ = self.events.send(json!({ "type": "comfyui", "comfyui": self.state() }));
    }

    /// Starts the checkout in the background when the service is on and not already running.
    pub fn start(self: &Arc<Self>) {
        if !self.enabled() || self.active() {
            return;
        }
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        self.set_state(State::Starting);
        tokio::spawn(self.clone().run(generation));
    }

    /// Turns the service on and starts it now.
    pub fn enable(self: &Arc<Self>, hub: &Arc<Hub>) -> Result<()> {
        self.settings.locked().enabled = true;
        self.persist(&hub.store)?;
        self.start();
        Ok(())
    }

    pub async fn stop(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.stop_process().await;
        self.set_state(State::Stopped);
    }

    pub async fn disable(self: &Arc<Self>, store: &Store) -> Result<()> {
        self.settings.locked().enabled = false;
        self.persist(store)?;
        self.stop().await;
        self.broadcast();
        Ok(())
    }

    pub async fn set_path(self: &Arc<Self>, store: &Store, path: &str) -> Result<()> {
        let path = PathBuf::from(path.trim());
        check_install(&path)?;
        self.settings.locked().path = Some(path);
        self.persist(store)?;
        self.after_settings_change().await;
        Ok(())
    }

    pub async fn set_port(self: &Arc<Self>, store: &Store, port: u16) -> Result<()> {
        ensure!(port >= 1024, "that port is reserved; pick one of 1024 or higher");
        self.settings.locked().port = port;
        self.persist(store)?;
        self.after_settings_change().await;
        Ok(())
    }

    async fn after_settings_change(&self) {
        if self.active() {
            self.stop().await;
        } else if matches!(*self.state.locked(), State::Error(_)) {
            self.set_state(State::Stopped);
        }
        self.broadcast();
    }

    async fn stop_process(&self) {
        if let Some(mut process) = self.process.lock().await.take() {
            process.kill().await;
        }
    }

    async fn run(self: Arc<Self>, generation: u64) {
        match self.launch(generation).await {
            Ok(()) => self.watch_exit(generation),
            Err(e) if self.generation.load(Ordering::SeqCst) == generation => {
                let tail = self.log_tail();
                self.set_state(State::Error(with_tail(format!("{e:#}"), &tail)));
            }
            Err(_) => {}
        }
    }

    async fn launch(self: &Arc<Self>, generation: u64) -> Result<()> {
        let (path, port) = {
            let settings = self.settings.locked();
            let path = settings.path.clone().context(
                "ComfyUI doesn't know its install folder yet. Choose the folder that holds main.py in Settings → ComfyUI.",
            )?;
            (path, settings.port)
        };
        check_install(&path)?;
        let python_path = path.clone();
        let python = tokio::task::spawn_blocking(move || python_for(&python_path)).await??;
        let mut command = Command::new(python);
        let port_arg = port.to_string();
        command
            .arg("main.py")
            .args(["--listen", "127.0.0.1", "--port", port_arg.as_str(), "--disable-auto-launch"])
            .current_dir(&path)
            .env("PYTHONUNBUFFERED", "1")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        Process::prepare(&mut command);
        let mut child = command.spawn().with_context(|| format!("starting ComfyUI on port {port}"))?;
        self.pump(child.stdout.take());
        self.pump(child.stderr.take());
        let process = Process::new(child)?;
        *self.process.lock().await = Some(process);

        let url = format!("http://127.0.0.1:{port}/system_stats");
        let deadline = tokio::time::Instant::now() + READY_TIMEOUT;
        loop {
            if self.generation.load(Ordering::SeqCst) != generation {
                return Ok(());
            }
            if self.exited().await? {
                bail!("ComfyUI stopped before it was ready{}", tail_hint(&self.log_tail()));
            }
            if health(&url).await {
                break;
            }
            if tokio::time::Instant::now() > deadline {
                bail!("ComfyUI didn't come up within three minutes{}", tail_hint(&self.log_tail()));
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
        self.set_state(State::Running);
        Ok(())
    }

    /// The queue the service reports, normalized for every client.
    pub async fn queue(&self) -> Result<Value> {
        let port = self.settings.locked().port;
        if !matches!(*self.state.locked(), State::Running) {
            return Ok(json!({"available": false, "running": 0, "pending": 0, "items": []}));
        }
        let url = format!("http://127.0.0.1:{port}/queue");
        let value: Value = crate::http()
            .get(&url)
            .timeout(Duration::from_secs(5))
            .send()
            .await
            .context("reading ComfyUI's queue")?
            .error_for_status()
            .context("reading ComfyUI's queue")?
            .json()
            .await
            .context("reading ComfyUI's queue")?;
        let running = value["queue_running"].as_array().cloned().unwrap_or_default();
        let pending = value["queue_pending"].as_array().cloned().unwrap_or_default();
        let items = running
            .iter()
            .map(|item| queue_item(item, "running"))
            .chain(pending.iter().map(|item| queue_item(item, "pending")))
            .collect::<Vec<_>>();
        Ok(json!({
            "available": true,
            "running": running.len(),
            "pending": pending.len(),
            "items": items,
        }))
    }

    /// `comfyBackups`: the zips this computer keeps.
    pub fn backups(&self) -> Value {
        backup::list()
    }

    fn watch_exit(self: Arc<Self>, generation: u64) {
        tokio::spawn(async move {
            loop {
                match self.exited().await {
                    Ok(false) => {}
                    Ok(true) | Err(_) => break,
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
            if self.generation.load(Ordering::SeqCst) == generation && *self.state.locked() == State::Running {
                self.set_state(State::Error(format!("ComfyUI stopped unexpectedly{}", tail_hint(&self.log_tail()))));
            }
        });
    }

    async fn exited(&self) -> Result<bool> {
        let guard = self.process.lock().await;
        match &*guard {
            Some(process) => Ok(process.exited()?),
            None => Ok(true),
        }
    }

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

    fn log_tail(&self) -> String {
        let log = self.log.locked();
        let text = String::from_utf8_lossy(&log);
        let mut lines: Vec<&str> = text.lines().rev().take(3).collect();
        lines.reverse();
        lines.join(" | ")
    }
}

fn kv(store: &Store, key: &str) -> Option<String> {
    store.kv_get(key)
}

/// The install folder saved for this computer, or one found in the usual place on a first run.
fn initial_path(store: &Store) -> Option<PathBuf> {
    let saved = kv(store, KV_PATH).map(PathBuf::from);
    #[cfg(not(test))]
    {
        if saved.is_none()
            && let Some(found) = discover_install()
        {
            let _ = store.kv_set(KV_PATH, &found.to_string_lossy());
            tracing::info!(path = %found.display(), "found the ComfyUI install");
            return Some(found);
        }
    }
    saved
}

#[cfg(not(test))]
fn discover_install() -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    ["ComfyUI", "Documents/ComfyUI", "Apps/ComfyUI", "Applications/ComfyUI"]
        .into_iter()
        .map(|name| home.join(name))
        .find(|path| check_install(path).is_ok())
}

fn check_install(path: &Path) -> Result<()> {
    ensure!(path.join("main.py").is_file(), "that folder isn't a ComfyUI install (missing main.py)");
    ensure!(path.join("comfy").is_dir(), "that folder isn't a ComfyUI install (missing the comfy package)");
    Ok(())
}

/// The Python that runs this checkout: its own virtualenv first, then the computer's.
fn python_for(path: &Path) -> Result<PathBuf> {
    if let Some(python) = existing_venv_python(path) {
        return Ok(python);
    }
    for name in ["python3", "python"] {
        if let Some(found) = backends::which(name) {
            return Ok(found);
        }
    }
    if cfg!(windows)
        && let Some(found) = backends::which("py")
    {
        return Ok(found);
    }
    bail!("ComfyUI needs Python, and Codync couldn't find it. Install Python or create a .venv in the ComfyUI folder.")
}

/// An existing Python among a checkout's virtualenvs.
fn existing_venv_python(path: &Path) -> Option<PathBuf> {
    venv_candidates(path).into_iter().find(|candidate| candidate.is_file())
}

/// Where a checkout's `.venv` keeps its Python once `install_dependencies` made it.
fn venv_python(path: &Path) -> PathBuf {
    if cfg!(windows) { path.join(".venv/Scripts/python.exe") } else { path.join(".venv/bin/python") }
}

/// The Pythons a checkout may already have: `.venv`, `venv`, a portable embedded build.
fn venv_candidates(path: &Path) -> [PathBuf; 3] {
    if cfg!(windows) {
        [
            path.join(".venv/Scripts/python.exe"),
            path.join("venv/Scripts/python.exe"),
            path.join("python_embeded/python.exe"),
        ]
    } else {
        [path.join(".venv/bin/python"), path.join("venv/bin/python"), path.join("python/bin/python3")]
    }
}

/// The computer's Python, as the first-run wizard names it: installed or missing.
fn python_name() -> Option<String> {
    ["python3", "python"].into_iter().find_map(backends::which).map(|python| python.to_string_lossy().into_owned())
}

fn installed_version(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path.join("comfyui_version.py")).ok()?;
    let line = text.lines().find(|line| line.trim_start().starts_with("__version__"))?;
    let value = line.split_once('=')?.1.trim().trim_matches(['"', '\'']);
    (!value.is_empty()).then(|| value.to_owned())
}

fn queue_item(item: &Value, state: &str) -> Value {
    let id = item.get(1).and_then(Value::as_str).unwrap_or_default();
    let number = item.first().and_then(Value::as_u64);
    json!({"id": id, "number": number, "state": state})
}

async fn health(url: &str) -> bool {
    matches!(crate::http().get(url).timeout(Duration::from_secs(2)).send().await.ok(), Some(r) if r.status().is_success())
}

fn with_tail(message: String, tail: &str) -> String {
    let tail = tail.trim();
    if tail.is_empty() { message } else { format!("{message} ({tail})") }
}

fn tail_hint(tail: &str) -> String {
    let tail = tail.trim();
    if tail.is_empty() { String::new() } else { format!(": {tail}") }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
