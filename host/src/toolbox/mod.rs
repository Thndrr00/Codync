//! The open toolbox: every program the document "Qué cabe dentro de Codync" puts in reach, found on
//! this computer and runnable by a bot with arguments. Design: docs/features/toolbox.md.
//!
//! A tool enters as a **binary**: the host launches it and reads what it prints, with no shell, no
//! port and no daemon. That covers most of the catalog; the rest are `Librería` (linked into the
//! host), `Motor` (needs a port and its own runner) or `Solo URL` (the user's own service), and are
//! listed with their verdict but not runnable here.
//!
//! Only a program the catalog names can run, resolved to a path by [`detect`]; a bot can't ask for an
//! arbitrary command.

pub mod catalog;
mod detect;
mod engines;
mod run;
#[cfg(test)]
mod tests;

pub use engines::Engines;

use crate::LockExt;
use crate::hub::Hub;
use crate::store::BotConfig;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub use catalog::{Area, Tool, find};
use detect::Found;
pub use run::MAX_TIMEOUT;

/// Methods clients call (`POST /api/<method>`).
pub const METHODS: &[&str] = &["toolboxList", "toolboxScan", "toolboxRun", "toolboxStart", "toolboxStop"];

/// The bot's tools, on the `chat` helper.
pub const LIST: &str = "list_tools";
pub const RUN: &str = "run_tool";
pub const START: &str = "start_tool";
pub const STOP: &str = "stop_tool";
/// Where an engine's dashboard answers once it is running.
pub const DASHBOARD: &str = "dashboard_url";
pub const TOOLS: [&str; 4] = [LIST, RUN, START, STOP];

/// What every bot's instructions say about them.
pub const BRIEF: &str = "Local tools: the user's computer has programs from Codync's open catalog (ffmpeg, ripgrep, jq, Tesseract, whisper.cpp and many more). list_tools shows what is installed and what it does; run_tool runs one with arguments and reads its output; start_tool and stop_tool run the engines that name a port, and dashboard_url says where a running one answers (the person opens it in Settings, Tools). Prefer them to writing the same thing by hand, and check list_tools before saying a format, a media file or a document can't be handled.";

/// Most tools one listing returns.
const MAX_LISTED: usize = 200;
/// What one run gives the model, per stream.
const MODEL_BYTES: usize = 64 * 1024;
/// Longest approval detail a card shows.
const MAX_CARD_DETAIL: usize = 2_000;

/// What this computer has, as last looked up.
#[derive(Default)]
pub struct Toolbox {
    /// Tool id -> what was found; `None` once looked for and not there. Absent: never looked.
    found: Mutex<BTreeMap<String, Option<Found>>>,
    /// Every entry that names a program has been looked for at least once.
    scanned: std::sync::atomic::AtomicBool,
    /// The tools whose version was already asked, so a listing does not ask again.
    asked: Mutex<std::collections::HashSet<String>>,
    /// The engines this host started, with their ports.
    pub engines: Engines,
}

impl Toolbox {
    /// Looks for every tool that names a program again (a user may have installed one since).
    pub async fn scan(&self) {
        let paths = detect::Paths::build().await;
        for tool in catalog::tools().filter(|tool| tool.detectable()) {
            self.look(&paths, tool);
        }
        self.scanned.store(true, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether every entry that names a program has been looked for.
    pub fn scanned(&self) -> bool {
        self.scanned.load(std::sync::atomic::Ordering::Relaxed)
    }

    fn look(&self, paths: &detect::Paths, tool: &Tool) {
        let previous = self.found(&tool.id);
        let found = tool.commands.iter().find_map(|command| paths.find(command)).map(|path| {
            // The version it already said stays, as long as it is the same program.
            let version = previous.filter(|found| found.path == path).and_then(|found| found.version);
            Found { path, version }
        });
        self.remember(&tool.id, found);
    }

    /// Asks the version of what is installed, a few at a time. Only a call that asks for versions waits here.
    pub async fn versions(&self) {
        let installed: Vec<Tool> = catalog::tools()
            .filter(|tool| tool.detectable() && self.known(&tool.id) == Some(true) && !self.version_asked(&tool.id))
            .cloned()
            .collect();
        for chunk in installed.chunks(8) {
            futures::future::join_all(chunk.iter().map(|tool| self.ask_version(tool))).await;
        }
    }

    async fn ask_version(&self, tool: &Tool) {
        let Some(found) = self.found(&tool.id) else { return };
        let version = detect::version_of(&found.path).await;
        self.asked.locked().insert(tool.id.clone());
        self.remember(&tool.id, Some(Found { path: found.path, version }));
    }

    /// Whether its version was asked (it may have answered none).
    pub fn version_asked(&self, id: &str) -> bool {
        self.asked.locked().contains(id)
    }

    /// Finds one tool and asks its version.
    pub async fn probe(&self, tool: &'static Tool) -> Option<Found> {
        let found = detect::probe(tool).await;
        self.remember(&tool.id, found.clone());
        found
    }

    /// Whether the tool is installed: `true` or `false` once it was looked for, `None` before that.
    pub fn known(&self, id: &str) -> Option<bool> {
        self.found.locked().get(id).cloned().map(|found| found.is_some())
    }

    /// Where it was found and its version, when it is installed.
    pub fn found(&self, id: &str) -> Option<Found> {
        self.found.locked().get(id).cloned().flatten()
    }

    fn remember(&self, id: &str, found: Option<Found>) {
        self.found.locked().insert(id.to_owned(), found);
    }
}

/// The whole catalog, with what is known of each tool here.
pub fn snapshot(hub: &Hub) -> Value {
    let mut installed = 0;
    let mut runnable = 0;
    let areas: Vec<Value> = catalog::areas()
        .iter()
        .map(|area| {
            let tools: Vec<Value> = area
                .tools
                .iter()
                .map(|tool| {
                    if tool.runnable() {
                        runnable += 1;
                    }
                    let state = if tool.detectable() { hub.toolbox.known(&tool.id) } else { None };
                    if state == Some(true) {
                        installed += 1;
                    }
                    tool_json(tool, area, state, hub.toolbox.found(&tool.id))
                })
                .collect();
            json!({"id": area.id, "number": area.number, "title": area.title, "note": area.note, "tools": tools})
        })
        .collect();
    let versions = catalog::tools()
        .filter(|tool| hub.toolbox.known(&tool.id) == Some(true))
        .all(|tool| hub.toolbox.version_asked(&tool.id));
    json!({"areas": areas, "installed": installed, "runnable": runnable, "probed": hub.toolbox.scanned(), "versions": versions})
}

fn tool_json(tool: &Tool, area: &Area, installed: Option<bool>, found: Option<Found>) -> Value {
    json!({
        "id": tool.id,
        "name": tool.name,
        "area": area.id,
        "license": tool.license,
        "mode": tool.mode.label(),
        "stance": tool.stance,
        "note": tool.note,
        "runnable": tool.runnable(),
        "rank": catalog::rank(&tool.id),
        "installed": installed,
        "path": found.as_ref().map(|found| found.path.display().to_string()),
        "version": found.and_then(|found| found.version),
    })
}

/// The area's tools as a bot reads them, without paths.
fn listed(hub: &Hub, tools: impl Iterator<Item = &'static Tool>, limit: usize) -> Vec<Value> {
    tools
        .take(limit)
        .map(|tool| {
            let area = catalog::area_of(tool);
            let mut entry = json!({
                "id": tool.id,
                "name": tool.name,
                "area": area.map(|area| area.title.as_str()),
                "mode": tool.mode.label(),
                "stance": tool.stance,
                "note": tool.note,
                "installed": hub.toolbox.known(&tool.id),
                "version": hub.toolbox.found(&tool.id).and_then(|found| found.version),
                "rank": catalog::rank(&tool.id),
            });
            // An engine that is up has a dashboard on its port: the clients offer to open it.
            if tool.startable() {
                let engine = hub.toolbox.engines.state(tool);
                entry["running"] = engine["running"].clone();
                entry["starting"] = engine["starting"].clone();
                entry["url"] = engine["url"].clone();
            }
            entry
        })
        .collect()
}

pub fn tools() -> Vec<Value> {
    vec![
        json!({
            "name": LIST,
            "description": "Programs installed on this computer from Codync's open catalog (ffmpeg, ripgrep, jq, Tesseract, whisper.cpp, Pandoc…), by area, with what each does and where the document puts it. By default only what is installed here; installed:false shows the whole catalog and what each would add. Use it before saying a file format, a medium or a document can't be handled.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "area": {"type": "string", "description": "One area id, e.g. media, documents-vision, search."},
                    "query": {"type": "string", "description": "Words to match in a tool's name, note, license, verdict or area."},
                    "installed": {"type": "boolean", "description": "Default true: only programs on this computer."},
                    "limit": {"type": "integer", "description": "Default 40, at most 200."},
                },
            },
            "annotations": {"readOnlyHint": true},
        }),
        json!({
            "name": RUN,
            "description": "Run one installed catalog program with arguments and read what it prints, in your project folder. No shell: pass the arguments as a list, so no pipes, globs, redirections or &&. Only a program the catalog names can run, never an arbitrary command. Waits at most timeoutSeconds (120 by default, 900 at most); a run that passes it is killed.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "tool": {"type": "string", "description": "The tool's id from list_tools, e.g. ffmpeg or ripgrep."},
                    "args": {"type": "array", "items": {"type": "string"}, "description": "Arguments, one per element."},
                    "folder": {"type": "string", "description": "Where to run it, absolute or relative to your project. Default: your project."},
                    "stdin": {"type": "string", "description": "Text written to the program's stdin (at most 1 MiB)."},
                    "timeoutSeconds": {"type": "integer", "description": "Default 120, at most 900."},
                },
                "required": ["tool"],
            },
            "annotations": {"readOnlyHint": false, "openWorldHint": true},
        }),
        json!({
            "name": START,
            "description": "Start one of the catalog's engines that is installed on this computer (a Motor: Ollama, OmniRoute, Qdrant, Meilisearch, Node-RED, VictoriaMetrics, Syncthing, MinIO, ntfy, Mailpit). The host runs it, keeps its data in Codync's folder, and waits until its port answers. Only engines whose catalog entry names a port can be started; the rest need to be run by the user.",
            "inputSchema": {
                "type": "object",
                "properties": {"tool": {"type": "string", "description": "The engine's id from list_tools, e.g. qdrant."}},
                "required": ["tool"],
            },
            "annotations": {"readOnlyHint": false, "openWorldHint": true},
        }),
        json!({
            "name": STOP,
            "description": "Stop one of the catalog's engines that this host started, with everything it started. Its data stays for the next start.",
            "inputSchema": {
                "type": "object",
                "properties": {"tool": {"type": "string", "description": "The engine's id from list_tools."}},
                "required": ["tool"],
            },
            "annotations": {"readOnlyHint": false, "destructiveHint": true},
        }),
        json!({
            "name": DASHBOARD,
            "description": "The address an engine's dashboard answers on, once it is running, and where the person opens it in Codync (Settings, Tools). Use it after start_tool so the person can look instead of you guessing a port.",
            "inputSchema": {
                "type": "object",
                "properties": {"tool": {"type": "string", "description": "The engine's id from list_tools, e.g. qdrant."}},
                "required": ["tool"],
            },
            "annotations": {"readOnlyHint": true},
        }),
    ]
}

/// A bot's call: the catalog's list and run, an engine's start and stop, and its dashboard.
pub async fn call(hub: &Arc<Hub>, caller: &str, name: &str, args: &Value) -> Result<Value> {
    match name {
        LIST => list(hub, args).await,
        RUN => run_tool(hub, caller, args).await,
        START => start_tool(hub, caller, args).await,
        STOP => stop_tool(hub, args).await,
        DASHBOARD => dashboard_tool(hub, args).await,
        _ => bail!("unknown tool"),
    }
}

/// The catalog entry `args` names.
fn named(args: &Value) -> Result<&'static Tool> {
    let asked = args["tool"].as_str().map(str::trim).filter(|name| !name.is_empty()).context("tool is required")?;
    catalog::find(asked).with_context(|| format!("`{asked}` isn't in the catalog: see list_tools"))
}

/// Starts an engine for the bot, on a card unless it approves by itself.
async fn start_tool(hub: &Arc<Hub>, caller: &str, args: &Value) -> Result<Value> {
    let tool = named(args)?;
    if !tool.startable() {
        bail!(
            "{} can't be started here: it enters as {} and its catalog entry has no port. {}",
            tool.name,
            tool.mode.label(),
            tool.note
        );
    }
    let cfg = hub.store.bot(caller)?.filter(|row| !row.deleted).map(|row| row.config).context("unknown bot")?;
    let detail = format!("{}\nport {}\ndata in Codync's folder for it", tool.name, tool.port.unwrap_or(0));
    crate::chat::manage::approve(hub, &cfg, format!("Start {}", tool.name), detail).await?;
    hub.toolbox.engines.start(tool).await
}

/// Its dashboard's address, when it is up, so a bot can hand the person the link to open here.
async fn dashboard_tool(hub: &Arc<Hub>, args: &Value) -> Result<Value> {
    let tool = named(args)?;
    let state = hub.toolbox.engines.state(tool);
    if state["running"] != true {
        bail!("{} isn't running, so it has no dashboard to open.", tool.name);
    }
    Ok(json!({
        "tool": tool.id,
        "url": state["url"],
        // A window is the app's job: the person opens it from Settings, Tools, where it is one click.
        "where": "Settings, Tools",
    }))
}

async fn stop_tool(hub: &Arc<Hub>, args: &Value) -> Result<Value> {
    let tool = named(args)?;
    hub.toolbox.engines.stop(tool).await
}

async fn list(hub: &Arc<Hub>, args: &Value) -> Result<Value> {
    let installed = args["installed"].as_bool().unwrap_or(true);
    // The first listing looks for everything once; after that the answer is instant.
    if installed && !hub.toolbox.scanned() {
        hub.toolbox.scan().await;
    }
    let query = args["query"].as_str().map(str::trim).filter(|query| !query.is_empty()).map(str::to_lowercase);
    let area = match args["area"].as_str().map(str::trim).filter(|area| !area.is_empty()) {
        None => None,
        Some(id) => Some(catalog::area(id).with_context(|| {
            let ids: Vec<&str> = catalog::areas().iter().map(|area| area.id.as_str()).collect();
            format!("no area `{id}`: one of {}", ids.join(", "))
        })?),
    };
    let limit = usize::try_from(args["limit"].as_u64().unwrap_or(40)).unwrap_or(40).clamp(1, MAX_LISTED);
    let picked = catalog::tools().filter(|tool| {
        if installed && hub.toolbox.known(&tool.id) != Some(true) {
            return false;
        }
        if let Some(area) = area
            && catalog::area_of(tool).is_none_or(|own| own.id != area.id)
        {
            return false;
        }
        query.as_ref().is_none_or(|query| {
            tool.name.to_lowercase().contains(query)
                || tool.note.to_lowercase().contains(query)
                || tool.license.to_lowercase().contains(query)
                || tool.stance.to_lowercase().contains(query)
                || tool.id.contains(query)
                || catalog::area_of(tool).is_some_and(|area| {
                    area.title.to_lowercase().contains(query) || area.note.to_lowercase().contains(query)
                })
        })
    });
    let tools = listed(hub, picked, limit);
    let mut answer = json!({"installed": installed, "count": tools.len(), "tools": tools});
    if installed && answer["count"] == 0 {
        answer["hint"] = json!(
            "Nothing from the catalog is installed on this computer. List again with installed:false to see what each would add, and tell the user which program to install."
        );
    }
    Ok(answer)
}

async fn run_tool(hub: &Arc<Hub>, caller: &str, args: &Value) -> Result<Value> {
    let asked = args["tool"].as_str().map(str::trim).filter(|name| !name.is_empty()).context("tool is required")?;
    let tool = catalog::find(asked).with_context(|| format!("`{asked}` isn't in the catalog: see list_tools"))?;
    if !tool.runnable() {
        if tool.detectable() {
            bail!(
                "{} enters as {} ({}): it is a server, and starting servers from the catalog is the bundled runner's job, which this host doesn't have yet. {}",
                tool.name,
                tool.mode.label(),
                tool.license,
                tool.note
            );
        }
        bail!(
            "{} enters as {} ({}): it isn't a program this computer runs. {}",
            tool.name,
            tool.mode.label(),
            tool.license,
            tool.note
        );
    }
    let cfg = hub.store.bot(caller)?.filter(|row| !row.deleted).map(|row| row.config).context("unknown bot")?;
    let folder = folder_for(&cfg, args["folder"].as_str())?;
    let passed = arguments(args)?;
    let stdin = args["stdin"].as_str();
    let timeout = timeout_of(args)?;
    run::check(&passed, stdin)?;
    let found = hub.toolbox.probe(tool).await.with_context(|| install_hint(tool))?;
    ask(hub, &cfg, tool, &found.path, &passed, &folder).await?;
    let ran = run::run(&found.path, &passed, &folder, stdin, timeout).await?;
    Ok(json!({
        "tool": tool.id,
        "name": tool.name,
        "command": found.path.display().to_string(),
        "code": ran.code,
        "stdout": cut(&ran.stdout),
        "stderr": cut(&ran.stderr),
        "truncated": ran.truncated,
        "timedOut": ran.timed_out,
        "ms": ran.ms,
    }))
}

/// Under Ask, a run waits on a card with the program and its arguments.
async fn ask(hub: &Hub, cfg: &BotConfig, tool: &Tool, path: &Path, args: &[String], folder: &Path) -> Result<()> {
    let mut detail = format!("{}\n{}\n{}", path.display(), args.join(" "), folder.display());
    detail.truncate(detail.floor_char_boundary(MAX_CARD_DETAIL));
    crate::chat::manage::approve(hub, cfg, format!("Run {}", tool.name), detail).await
}

fn arguments(args: &Value) -> Result<Vec<String>> {
    let Some(list) = args.get("args").filter(|args| !args.is_null()) else { return Ok(Vec::new()) };
    let list = list.as_array().context("args must be a list of strings")?;
    list.iter().map(|arg| arg.as_str().map(str::to_owned).context("every argument must be a string")).collect()
}

fn timeout_of(args: &Value) -> Result<Duration> {
    let seconds = match args.get("timeoutSeconds").filter(|value| !value.is_null()) {
        None => run::DEFAULT_TIMEOUT,
        Some(value) => Duration::from_secs(value.as_u64().context("timeoutSeconds must be a number of seconds")?),
    };
    Ok(seconds.clamp(Duration::from_secs(1), MAX_TIMEOUT))
}

fn folder_for(cfg: &BotConfig, asked: Option<&str>) -> Result<PathBuf> {
    let base = Path::new(&cfg.cwd);
    let asked = asked.map(str::trim).filter(|folder| !folder.is_empty());
    let path = asked.map_or_else(|| base.to_path_buf(), |folder| base.join(folder));
    if !path.is_dir() {
        bail!("no folder at {}", path.display());
    }
    Ok(path)
}

fn install_hint(tool: &Tool) -> String {
    let names = tool.commands.join(" or ");
    format!(
        "{} isn't installed on this computer (no {names} on PATH). {}. Install it, or point CODYNC_TOOLS at the folder that holds it.",
        tool.name, tool.note
    )
}

/// What the model reads of a stream.
fn cut(text: &str) -> String {
    if text.len() <= MODEL_BYTES {
        return text.to_owned();
    }
    let end = text.floor_char_boundary(MODEL_BYTES);
    format!("{}\n…[{} bytes more]", &text[..end], text.len() - end)
}

/// `toolboxList`, `toolboxScan` and `toolboxRun` for this computer's own apps and the CLI.
pub async fn api_call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "toolboxList" => Ok(snapshot(hub)),
        "toolboxScan" => {
            hub.toolbox.scan().await;
            if b["versions"] == true {
                hub.toolbox.versions().await;
            }
            Ok(snapshot(hub))
        }
        "toolboxRun" => {
            let asked =
                b["tool"].as_str().map(str::trim).filter(|name| !name.is_empty()).context("tool is required")?;
            let tool = catalog::find(asked).with_context(|| format!("`{asked}` isn't in the catalog"))?;
            if !tool.runnable() {
                bail!("{} enters as {}: it needs its own runner", tool.name, tool.mode.label());
            }
            let argv = arguments(b)?;
            let stdin = b["stdin"].as_str();
            let timeout = timeout_of(b)?;
            run::check(&argv, stdin)?;
            let found = hub.toolbox.probe(tool).await.with_context(|| install_hint(tool))?;
            let folder = b["folder"].as_str().map_or_else(home, PathBuf::from);
            let ran = run::run(&found.path, &argv, &folder, stdin, timeout).await?;
            Ok(json!({
                "tool": tool.id,
                "command": found.path.display().to_string(),
                "code": ran.code,
                "stdout": ran.stdout,
                "stderr": ran.stderr,
                "truncated": ran.truncated,
                "timedOut": ran.timed_out,
                "ms": ran.ms,
            }))
        }
        "toolboxStart" => {
            let tool = named(b)?;
            hub.toolbox.engines.start(tool).await
        }
        "toolboxStop" => {
            let tool = named(b)?;
            hub.toolbox.engines.stop(tool).await
        }
        _ => bail!("unknown toolbox method"),
    }
}

fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_else(std::env::temp_dir)
}
