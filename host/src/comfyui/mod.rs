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

const DEFAULT_PORT: u16 = 8188;
const READY_TIMEOUT: Duration = Duration::from_secs(180);
const LOG_CAP: usize = 16 * 1024;
const KV_PATH: &str = "comfyui.path";
const KV_PORT: &str = "comfyui.port";
const KV_ENABLED: &str = "comfyui.enabled";
/// The commit a managed update replaced; `comfyRollback` returns to it.
const KV_PREVIOUS: &str = "comfyui.previous";
const MAX_MODELS: usize = 2000;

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

    /// `comfyModels`: the model folders and files under the checkout's `models` folder.
    pub async fn models(&self) -> Result<Value> {
        let path = self.settings.locked().path.clone().context("Choose the ComfyUI install folder first.")?;
        tokio::task::spawn_blocking(move || list_models(&path)).await?
    }

    /// `comfyBackups`: the zips this computer keeps.
    pub fn backups(&self) -> Value {
        backup::list()
    }

    /// `backupComfy`: a backup of the person's data; a running service pauses while it reads.
    pub async fn backup_now(self: &Arc<Self>) -> Result<Value> {
        let _maintenance = self.maintenance.lock().await;
        let path = self.settings.locked().path.clone().context("Choose the ComfyUI install folder first.")?;
        let was_running = matches!(*self.state.locked(), State::Running);
        if was_running {
            self.generation.fetch_add(1, Ordering::SeqCst);
            self.stop_process().await;
            self.set_state(State::Stopped);
        }
        let written = backup::now(&path, "manual");
        if was_running {
            self.start();
        }
        let written = written?;
        let mut answer = backup::list();
        answer["created"] = json!(written.map(|path| path.to_string_lossy().into_owned()));
        Ok(answer)
    }

    /// `comfyUpdate`: the checkout's commit and whether its upstream moved.
    pub async fn update_info(&self) -> Value {
        let Some(path) = self.settings.locked().path.clone() else {
            return json!({"manageable": false, "message": "Choose the ComfyUI install folder first."});
        };
        let mut value = tokio::task::spawn_blocking(move || update_info(&path)).await.unwrap_or_else(
            |error| json!({"manageable": false, "message": format!("Couldn't read the ComfyUI checkout: {error}")}),
        );
        if let Some(previous) = self.previous.locked().clone() {
            value["previous"] = json!(previous);
        }
        value
    }

    /// `comfyUpdateCheck`: fetches the upstream and reports the new commit; changes nothing.
    pub async fn update_check(self: &Arc<Self>) -> Result<Value> {
        let _maintenance = self.maintenance.lock().await;
        let path = self.git_path()?;
        let fetched = tokio::time::timeout(Duration::from_secs(90), git(&path, &["fetch", "--quiet", "origin"])).await;
        match fetched {
            Ok(Ok(())) => {}
            Ok(Err(error)) => bail!("Couldn't check ComfyUI's upstream: {error:#}"),
            Err(_) => bail!("ComfyUI's upstream took too long to answer; try again."),
        }
        Ok(update_info(&path))
    }

    /// `comfyUpdateApply`: backs up the person's data, fast-forwards the checkout and restarts it.
    pub async fn update_apply(self: &Arc<Self>, hub: &Arc<Hub>) -> Result<Value> {
        let _maintenance = self.maintenance.lock().await;
        let path = self.git_path()?;
        let was_running = matches!(*self.state.locked(), State::Running) || self.enabled();
        let before = git_text(&path, &["rev-parse", "HEAD"]).await?;
        if was_running {
            self.generation.fetch_add(1, Ordering::SeqCst);
            self.stop_process().await;
            self.set_state(State::Stopped);
        }
        if let Err(error) = backup::now(&path, "before-update") {
            if was_running {
                self.start();
            }
            return Err(error.context("backing up ComfyUI before its update"));
        }
        let pulled = tokio::time::timeout(Duration::from_mins(10), git(&path, &["pull", "--ff-only"]));
        match pulled {
            Ok(Ok(())) => {}
            Ok(Err(error)) => {
                if was_running {
                    self.start();
                }
                bail!("ComfyUI's update didn't apply: {error:#}. Its folder and your workflows are unchanged.");
            }
            Err(_) => {
                if was_running {
                    self.start();
                }
                bail!("ComfyUI's update took too long and was left unfinished. Its folder is unchanged.");
            }
        }
        hub.store.kv_set(KV_PREVIOUS, before.trim())?;
        *self.previous.locked() = Some(before.trim().to_owned());
        if was_running {
            self.start();
        }
        let mut answer = update_info(&path);
        answer["previous"] = json!(before.trim());
        answer["updated"] = json!(true);
        answer["backup"] = backup::newest().unwrap_or(Value::Null);
        Ok(answer)
    }

    /// `comfyRollback`: returns the checkout to the commit the last update replaced.
    pub async fn rollback(self: &Arc<Self>, hub: &Arc<Hub>) -> Result<Value> {
        let _maintenance = self.maintenance.lock().await;
        let path = self.git_path()?;
        let previous = hub
            .store
            .kv_get(KV_PREVIOUS)
            .filter(|commit| !commit.trim().is_empty())
            .context("There's no previous ComfyUI commit to return to.")?;
        let was_running = self.enabled();
        if was_running {
            self.generation.fetch_add(1, Ordering::SeqCst);
            self.stop_process().await;
            self.set_state(State::Stopped);
        }
        if let Err(error) = backup::now(&path, "before-rollback") {
            if was_running {
                self.start();
            }
            return Err(error.context("backing up ComfyUI before its rollback"));
        }
        if let Err(error) = git(&path, &["reset", "--hard", previous.trim()]).await {
            if was_running {
                self.start();
            }
            return Err(error.context("returning ComfyUI to its previous commit"));
        }
        hub.store.kv_delete(KV_PREVIOUS)?;
        *self.previous.locked() = None;
        if was_running {
            self.start();
        }
        let mut answer = update_info(&path);
        answer["rolledBack"] = json!(true);
        Ok(answer)
    }

    fn git_path(&self) -> Result<PathBuf> {
        let path = self.settings.locked().path.clone().context("Choose the ComfyUI install folder first.")?;
        ensure!(path.join(".git").exists(), "This ComfyUI folder isn't a git checkout, so Codync can't update it.");
        Ok(path)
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
    let candidates: Vec<PathBuf> = if cfg!(windows) {
        vec![
            path.join(".venv/Scripts/python.exe"),
            path.join("venv/Scripts/python.exe"),
            path.join("python_embeded/python.exe"),
        ]
    } else {
        vec![path.join(".venv/bin/python"), path.join("venv/bin/python"), path.join("python/bin/python3")]
    };
    for candidate in candidates {
        if candidate.is_file() {
            return Ok(candidate);
        }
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

fn list_models(install: &Path) -> Result<Value> {
    let root = install.join("models");
    ensure!(root.is_dir(), "This ComfyUI folder has no models folder yet.");
    let mut folders = Vec::new();
    let mut total = 0usize;
    let mut entries: Vec<PathBuf> =
        std::fs::read_dir(&root)?.filter_map(std::result::Result::ok).map(|entry| entry.path()).collect();
    entries.sort();
    for folder in entries {
        if !folder.is_dir() {
            continue;
        }
        let mut models = Vec::new();
        for file in std::fs::read_dir(&folder)?.flatten() {
            let path = file.path();
            if !path.is_file() || !is_model(&path) {
                continue;
            }
            total += 1;
            if total > MAX_MODELS {
                break;
            }
            models.push(json!({
                "name": path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
                "size": std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or_default(),
            }));
        }
        models.sort_by(|a, b| a["name"].as_str().cmp(&b["name"].as_str()));
        let name = folder.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        folders.push(json!({"name": name, "models": models}));
    }
    Ok(json!({"count": total, "folders": folders}))
}

fn is_model(path: &Path) -> bool {
    const EXTENSIONS: [&str; 8] = ["safetensors", "ckpt", "pt", "pth", "bin", "gguf", "sft", "onnx"];
    path.extension()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|extension| EXTENSIONS.iter().any(|known| extension.eq_ignore_ascii_case(known)))
}

/// The checkout's current and upstream commit, read without fetching.
fn update_info(path: &Path) -> Value {
    if !path.join(".git").exists() {
        return json!({"manageable": false, "message": "This ComfyUI folder isn't a git checkout, so Codync can't update it."});
    }
    let head = sync_git(path, &["rev-parse", "--short", "HEAD"]);
    let upstream = sync_git(path, &["rev-parse", "--short", "@{u}"]);
    let branch = sync_git(path, &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"]);
    let (Ok(head), Ok(upstream)) = (head, upstream) else {
        return json!({
            "manageable": false,
            "message": "This ComfyUI checkout has no upstream branch to update from.",
        });
    };
    json!({
        "manageable": true,
        "installed": head.trim(),
        "latest": upstream.trim(),
        "upstream": branch.map(|value| value.trim().to_owned()).unwrap_or_default(),
        "updateAvailable": head.trim() != upstream.trim(),
        "backup": backup::newest(),
    })
}

fn sync_git(path: &Path, args: &[&str]) -> Result<String> {
    let output = std::process::Command::new("git").args(args).current_dir(path).output()?;
    ensure!(output.status.success(), "git {} failed", args.join(" "));
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

async fn git_text(path: &Path, args: &[&str]) -> Result<String> {
    let output = git_output(path, args).await?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

async fn git(path: &Path, args: &[&str]) -> Result<()> {
    git_output(path, args).await.map(|_| ())
}

async fn git_output(path: &Path, args: &[&str]) -> Result<std::process::Output> {
    let output = Command::new("git").args(args).current_dir(path).output().await.context("running git")?;
    ensure!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(output)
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
mod tests {
    use super::*;
    use crate::store::Store;

    fn temp_store() -> Store {
        let dir = std::env::temp_dir().join(format!("comfyui-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        Store::open(&dir.join("codync.db")).unwrap()
    }

    #[test]
    fn settings_default_to_off_and_the_usual_port() {
        let store = temp_store();
        let (events, _) = broadcast::channel(8);
        let comfy = ComfyUI::new(&store, events);
        let state = comfy.state();
        assert_eq!(state["enabled"], false);
        assert_eq!(state["port"], DEFAULT_PORT);
        assert_eq!(state["state"], "stopped");
    }

    #[tokio::test]
    async fn a_port_and_path_survive_a_restart() {
        let store = temp_store();
        let (events, _) = broadcast::channel(8);
        let comfy = Arc::new(ComfyUI::new(&store, events.clone()));
        let dir = std::env::temp_dir().join(format!("comfyui-install-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("comfy")).unwrap();
        std::fs::write(dir.join("main.py"), "").unwrap();
        comfy.set_path(&store, &dir.to_string_lossy()).await.unwrap();
        comfy.set_port(&store, 8199).await.unwrap();
        let reopened = ComfyUI::new(&store, events);
        assert_eq!(reopened.state()["port"], 8199);
        assert_eq!(reopened.state()["path"], dir.to_string_lossy().as_ref());
    }

    #[test]
    fn an_install_must_have_main_and_the_comfy_package() {
        let dir = std::env::temp_dir().join(format!("comfyui-check-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(check_install(&dir).is_err());
        std::fs::write(dir.join("main.py"), "").unwrap();
        assert!(check_install(&dir).is_err());
        std::fs::create_dir_all(dir.join("comfy")).unwrap();
        assert!(check_install(&dir).is_ok());
    }

    #[test]
    fn the_version_file_is_read_without_running_anything() {
        let dir = std::env::temp_dir().join(format!("comfyui-version-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("comfyui_version.py"), "__version__ = \"0.3.64\"\n").unwrap();
        assert_eq!(installed_version(&dir).as_deref(), Some("0.3.64"));
    }

    #[test]
    fn a_queue_reply_is_normalized_for_clients() {
        let running = json!([[1, "prompt-a", {}, {}, []]]);
        let pending = json!([[2, "prompt-b", {}, {}, []]]);
        assert_eq!(queue_item(&running[0], "running")["id"], "prompt-a");
        assert_eq!(queue_item(&pending[0], "pending")["state"], "pending");
    }
}
