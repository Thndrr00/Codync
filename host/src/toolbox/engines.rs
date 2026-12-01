//! Starting an engine the catalog knows how to run: a process with a port, its data in the host's
//! folder, a log of its own and a stop that ends it. The catalog says how (its `run` arguments and
//! `port`); this module does the rest.

use super::catalog::{Mode, Tool};
use super::detect;
use crate::LockExt;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::process::Child;
use tokio::sync::Mutex as AsyncMutex;

/// How long an engine gets to open its port: the first start may create its database.
const READY: Duration = Duration::from_secs(45);
/// How often the port is tried while it starts.
const POLL: Duration = Duration::from_millis(250);
/// Log lines an error carries.
const TAIL_LINES: usize = 20;

#[derive(Default)]
pub struct Engines {
    running: Mutex<BTreeMap<String, Running>>,
    /// Engines whose start was asked and hasn't opened their port yet: the UI says "starting".
    starting: Mutex<std::collections::BTreeSet<String>>,
    /// One start at a time per engine: two bots asking at once must not launch two processes on one port.
    starts: Mutex<BTreeMap<String, Arc<AsyncMutex<()>>>>,
}

struct Running {
    child: Arc<AsyncMutex<Child>>,
    port: u16,
    since: i64,
}

/// Removes its engine from `starting` when the start ends, however it ends.
struct Starting<'a> {
    set: &'a Mutex<std::collections::BTreeSet<String>>,
    id: String,
}

impl Drop for Starting<'_> {
    fn drop(&mut self) {
        self.set.locked().remove(&self.id);
    }
}

impl Engines {
    /// Whether it is running here, with the address it answers on.
    pub fn state(&self, tool: &Tool) -> Value {
        let running = self.running.locked().get(&tool.id).map(|running| (running.port, running.since));
        let starting = running.is_none() && self.starting.locked().contains(&tool.id);
        json!({
            "tool": tool.id,
            "running": running.is_some(),
            "starting": starting,
            "port": running.map(|(port, _)| port),
            "url": running.map(|(port, _)| format!("http://127.0.0.1:{port}")),
            "since": running.map(|(_, since)| since),
            "startable": tool.startable(),
            "health": tool.health,
        })
    }

    /// Starts it on its port, in its own data folder, and waits until the port answers.
    pub async fn start(&self, tool: &'static Tool) -> Result<Value> {
        if tool.mode != Mode::Engine {
            bail!("{} is a {}, not an engine", tool.name, tool.mode.label());
        }
        let Some(port) = tool.port else {
            bail!("{} can't be started by this host yet: its catalog entry has no port. {}", tool.name, tool.note);
        };
        // One start at a time per engine: the second caller waits and then finds the first one's child up.
        let gate = self.gate(&tool.id);
        let _start = gate.lock().await;
        let existing = {
            let running = self.running.locked();
            running.get(&tool.id).map(|running| running.child.clone())
        };
        if let Some(child) = existing {
            // Still up: nothing to do. Gone by itself: start it again.
            if child.lock().await.try_wait().ok().flatten().is_none() {
                return Ok(self.state(tool));
            }
            self.running.locked().remove(&tool.id);
        }
        let program = detect::locate_tool(tool).await.with_context(|| {
            format!("{} isn't installed on this computer (no {} on PATH)", tool.name, tool.commands.join(" or "))
        })?;
        // While it opens its port, the state says it is starting (a client shows that, not "stopped").
        let _starting = Starting { set: &self.starting, id: tool.id.clone() };
        self.starting.locked().insert(tool.id.clone());
        let folder = folder(tool);
        tokio::fs::create_dir_all(&folder).await?;
        let log = log_path(tool);
        let mut command = tokio::process::Command::new(&program);
        command
            .args(&tool.run)
            .current_dir(&folder)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true);
        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        // Its output goes to a file, so a failed start can say why.
        let file = std::fs::File::create(&log).with_context(|| format!("writing {}", log.display()))?;
        command.stdout(file.try_clone()?);
        command.stderr(file);
        let child =
            Arc::new(AsyncMutex::new(command.spawn().with_context(|| format!("starting {}", program.display()))?));
        let deadline = Instant::now() + READY;
        loop {
            if tokio::net::TcpStream::connect(("127.0.0.1", port)).await.is_ok() {
                break;
            }
            if child.lock().await.try_wait().ok().flatten().is_some() {
                let why = tail(&log).await;
                bail!("{} ended before opening port {port}.{}", tool.name, why);
            }
            if Instant::now() >= deadline {
                let mut child = child.lock().await;
                let _ = child.kill().await;
                bail!("{} didn't open port {port} in {} s.{}", tool.name, READY.as_secs(), tail(&log).await);
            }
            tokio::time::sleep(POLL).await;
        }
        self.running.locked().insert(tool.id.clone(), Running { child, port, since: crate::store::now_ms() });
        Ok(self.state(tool))
    }

    /// Stops it.
    pub async fn stop(&self, tool: &Tool) -> Result<Value> {
        let running = self.running.locked().remove(&tool.id);
        if let Some(running) = running {
            let mut child = running.child.lock().await;
            let _ = child.kill().await;
            let _ = child.wait().await;
        }
        Ok(self.state(tool))
    }

    /// The lock that serializes `id`'s starts, shared by everyone who asks for it.
    fn gate(&self, id: &str) -> Arc<AsyncMutex<()>> {
        self.starts.locked().entry(id.to_owned()).or_insert_with(|| Arc::new(AsyncMutex::new(()))).clone()
    }

    /// Ends every engine this host started: on the way out, nothing is left holding a port.
    pub async fn stop_all(&self) {
        let all: Vec<Running> = {
            let mut running = self.running.locked();
            std::mem::take(&mut *running).into_values().collect()
        };
        for running in all {
            let mut child = running.child.lock().await;
            let _ = child.kill().await;
            let _ = child.wait().await;
        }
    }
}

/// Where an engine keeps its data, beside the host's own.
fn folder(tool: &Tool) -> PathBuf {
    crate::service::data_dir().join("tools").join(&tool.id)
}

fn log_path(tool: &Tool) -> PathBuf {
    crate::service::data_dir().join("tools").join(format!("{}.log", tool.id))
}

/// The end of its log, as an error carries it.
async fn tail(path: &std::path::Path) -> String {
    let Ok(text) = tokio::fs::read_to_string(path).await else { return String::new() };
    let lines: Vec<&str> = text.lines().filter(|line| !line.trim().is_empty()).collect();
    if lines.is_empty() {
        return String::new();
    }
    let start = lines.len().saturating_sub(TAIL_LINES);
    format!("\n{}", lines[start..].join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toolbox::catalog;

    #[test]
    fn only_engines_with_a_port_are_startable() {
        let qdrant = catalog::find("qdrant").expect("qdrant");
        assert!(qdrant.startable(), "qdrant names its port");
        let llama = catalog::find("llama-cpp").expect("llama.cpp");
        assert!(!llama.startable(), "llama.cpp needs a model and a port chosen by hand");
        let ripgrep = catalog::find("ripgrep").expect("ripgrep");
        assert!(!ripgrep.startable(), "a binary isn't an engine");
    }

    #[test]
    fn an_engine_that_is_stopped_says_so_with_its_address() {
        let qdrant = catalog::find("qdrant").expect("qdrant");
        let engines = Engines::default();
        let state = engines.state(qdrant);
        assert_eq!(state["running"], false);
        assert_eq!(state["starting"], false);
        assert_eq!(state["port"], Value::Null);
        assert_eq!(state["startable"], true);
        assert_eq!(state["health"], "/healthz");
    }

    #[test]
    fn one_engine_never_starts_twice_at_once() {
        let engines = Engines::default();
        assert!(Arc::ptr_eq(&engines.gate("omniroute"), &engines.gate("omniroute")), "one start at a time");
        assert!(!Arc::ptr_eq(&engines.gate("omniroute"), &engines.gate("qdrant")), "engines start in parallel");
    }

    #[test]
    fn an_engine_that_is_opening_its_port_says_it_is_starting() {
        let qdrant = catalog::find("qdrant").expect("qdrant");
        let engines = Engines::default();
        engines.starting.locked().insert("qdrant".to_owned());
        let state = engines.state(qdrant);
        assert_eq!(state["running"], false);
        assert_eq!(state["starting"], true, "a client shows 'starting' instead of 'stopped'");
        {
            let _starting = Starting { set: &engines.starting, id: "qdrant".to_owned() };
        }
        assert_eq!(engines.state(qdrant)["starting"], false, "the guard clears it however the start ends");
    }
}
