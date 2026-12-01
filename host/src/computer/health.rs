//! Computer health and cleanup: CPU, memory and disk for this host and its services, the workspace's
//! largest files, the ports in use, and the files a reviewed cleanup may remove.
//!
//! Reading is passive. Nothing is deleted until `prepareComputerAction` returns a plan and the person
//! approves it; the plan names every path and size, and the executor recomputes the candidates so a
//! file that changed or a path that moved cannot be removed under a stale approval.

use crate::hub::Hub;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

const LARGE_FILE: u64 = 10 * 1024 * 1024;
const CLEANUP_FILE: u64 = 25 * 1024 * 1024;
const LARGE_LIMIT: usize = 25;
const OLD_SNAPSHOTS: usize = 10;

/// `computerHealthPanel {botId}`: the health reading, per-service use, disk use, large files and ports.
pub async fn panel(hub: &Hub, bot: &str, root: &Path) -> Result<Value> {
    let host_pid = std::process::id();
    let n8n_pid = hub.n8n.pid().await;
    let opendesign_pid = hub.opendesign.pid().await;
    let root_owned = root.to_path_buf();
    let bot_owned = bot.to_owned();
    let scan = tokio::task::spawn_blocking(move || {
        let large = large_files(&root_owned);
        let disk = disk_use(&root_owned, &bot_owned);
        let cleanup = cleanup_candidates(&root_owned, &bot_owned, &large);
        (large, disk, cleanup)
    })
    .await?;
    let (large, disk, cleanup) = scan;
    let mut services = vec![json!({
        "id": "host",
        "name": "Codync",
        "state": "running",
        "pid": host_pid,
    })];
    let mut process = sysinfo::System::new_all();
    process.refresh_all();
    if let Some(reading) = process.process(sysinfo::Pid::from_u32(host_pid)) {
        services[0]["rss"] = json!(reading.memory());
        services[0]["cpu"] = json!(reading.cpu_usage());
    }
    services.push(service_use(&process, "n8n", "n8n", n8n_pid, hub.n8n.state()));
    services.push(service_use(&process, "opendesign", "OpenDesign", opendesign_pid, hub.opendesign.state()));
    let screen = hub.screen.state();
    services.push(json!({"id": "screen", "name": "Screen",
        "state": if screen["connected"] == true { "running" } else { "idle" }, "pid": Value::Null}));
    let ports = ports(&process).await;
    let health = crate::health::value(hub);
    Ok(json!({
        "health": health,
        "diskTotal": health["diskTotal"],
        "diskFree": health["diskFree"],
        "services": services,
        "disk": disk,
        "largeFiles": large,
        "ports": ports,
        "cleanup": {
            "candidates": cleanup,
            "bytes": cleanup.iter().filter_map(|row| row["size"].as_u64()).sum::<u64>(),
        },
    }))
}

fn service_use(process: &sysinfo::System, id: &str, name: &str, pid: Option<u32>, state: Value) -> Value {
    let running = process.process(sysinfo::Pid::from_u32(pid.unwrap_or(0)));
    json!({
        "id": id,
        "name": name,
        "state": state["state"].as_str().unwrap_or("unknown"),
        "pid": pid,
        "rss": running.map(sysinfo::Process::memory),
        "cpu": running.map(sysinfo::Process::cpu_usage),
    })
}

/// The largest files in the workspace, folders that only hold build output skipped.
fn large_files(root: &Path) -> Vec<Value> {
    let mut files = Vec::new();
    let base = match std::fs::canonicalize(root) {
        Ok(path) => path,
        Err(_) => return files,
    };
    collect(&base, &base, &mut files, 0);
    files.sort_by(|a, b| b.1.cmp(&a.1));
    files
        .into_iter()
        .take(LARGE_LIMIT)
        .filter(|(_, size)| *size >= LARGE_FILE)
        .map(|(path, size)| {
            json!({
                "path": path,
                "size": size,
                "name": Path::new(&path).file_name().and_then(|n| n.to_str()).unwrap_or_default(),
            })
        })
        .collect()
}

fn collect(base: &Path, dir: &Path, files: &mut Vec<(String, u64)>, depth: usize) {
    if depth > 24 || files.len() > 20_000 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if matches!(
            name.as_str(),
            ".git"
                | "node_modules"
                | "target"
                | ".next"
                | "dist"
                | "build"
                | ".cache"
                | "venv"
                | ".venv"
                | "__pycache__"
        ) {
            continue;
        }
        let path = entry.path();
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            collect(base, &path, files, depth + 1);
            continue;
        }
        if !kind.is_file() {
            continue;
        }
        let Ok(size) = entry.metadata().map(|meta| meta.len()) else { continue };
        if size < LARGE_FILE {
            continue;
        }
        let Ok(relative) = path.strip_prefix(base) else { continue };
        files.push((relative.to_string_lossy().replace('\\', "/"), size));
    }
}

/// Disk used by the things this bot's computer panel can name, without walking the whole disk.
fn disk_use(root: &Path, bot: &str) -> Value {
    let data = crate::service::data_dir();
    let mut services = vec![
        json!({"id": "workspace", "label": "Bot workspace", "path": root.to_string_lossy(), "bytes": dir_size(root)}),
    ];
    for (id, label, path) in [
        ("n8n", "n8n", data.join("n8n")),
        ("opendesign", "OpenDesign", data.join("opendesign")),
        ("snapshots", "Workspace snapshots", data.join("bots").join(bot).join("snapshots")),
        ("files", "Shared files", data.join("bots").join(bot).join("files")),
    ] {
        services.push(json!({"id": id, "label": label, "path": path.to_string_lossy(), "bytes": dir_size(&path)}));
    }
    json!({"services": services, "total": dir_size(&data.join("bots").join(bot))})
}

fn dir_size(path: &Path) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![(path.to_path_buf(), 0usize)];
    let mut seen = 0usize;
    while let Some((dir, depth)) = stack.pop() {
        if depth > 24 || seen > 100_000 {
            break;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            seen += 1;
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                stack.push((entry.path(), depth + 1));
            } else if kind.is_file()
                && let Ok(meta) = entry.metadata()
            {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

/// Everything a cleanup may delete. Each row is recomputed at execution time, so its id is a digest of
/// the exact path and kind, and its size must still match.
fn cleanup_candidates(root: &Path, bot: &str, large: &[Value]) -> Vec<Value> {
    let data = crate::service::data_dir();
    let mut rows = Vec::new();
    let uploads = data.join("bots").join(bot).join("uploads-tmp");
    for path in stale_files(&uploads, Duration::from_hours(24)) {
        push_candidate(&mut rows, "staleUpload", &path, "Unfinished upload");
    }
    let temp = data.join("tmp");
    for path in stale_files(&temp, Duration::from_days(7)) {
        push_candidate(&mut rows, "temp", &path, "Temporary host file");
    }
    let mut snapshots = Vec::new();
    if let Ok(entries) = std::fs::read_dir(data.join("bots").join(bot).join("snapshots")) {
        for entry in entries.flatten() {
            if entry.path().extension().and_then(|e| e.to_str()) != Some("zip") {
                continue;
            }
            if let Ok(modified) = entry.metadata().and_then(|meta| meta.modified()) {
                snapshots.push((modified, entry.path()));
            }
        }
    }
    snapshots.sort_by_key(|(modified, _)| *modified);
    let snapshots: Vec<PathBuf> = snapshots.into_iter().map(|(_, path)| path).collect();
    for path in snapshots.into_iter().rev().skip(OLD_SNAPSHOTS) {
        push_candidate(&mut rows, "oldSnapshot", &path, "Old workspace snapshot");
    }
    if let Ok(base) = std::fs::canonicalize(root) {
        for file in large {
            let relative = file["path"].as_str().unwrap_or_default();
            let size = file["size"].as_u64().unwrap_or(0);
            if size < CLEANUP_FILE {
                continue;
            }
            let path = base.join(relative);
            if std::fs::canonicalize(&path).is_ok_and(|path| path.starts_with(&base)) {
                push_candidate(&mut rows, "largeFile", &path, "Large workspace file");
            }
        }
    }
    rows.sort_by(|a, b| b["size"].as_u64().cmp(&a["size"].as_u64()));
    rows
}

fn stale_files(dir: &Path, age: Duration) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter(|entry| {
            entry
                .metadata()
                .and_then(|meta| meta.modified())
                .ok()
                .and_then(|time| time.elapsed().ok())
                .is_some_and(|elapsed| elapsed > age)
        })
        .map(|entry| entry.path())
        .collect()
}

fn push_candidate(rows: &mut Vec<Value>, kind: &str, path: &Path, label: &str) {
    let Ok(meta) = std::fs::metadata(path) else { return };
    if !meta.is_file() {
        return;
    }
    rows.push(json!({
        "id": candidate_id(kind, path),
        "kind": kind,
        "label": label,
        "name": path.file_name().and_then(|n| n.to_str()).unwrap_or_default(),
        "path": path.to_string_lossy(),
        "size": meta.len(),
    }));
}

fn candidate_id(kind: &str, path: &Path) -> String {
    let mut hash = Sha256::new();
    hash.update(kind.as_bytes());
    hash.update([0u8]);
    hash.update(path.to_string_lossy().as_bytes());
    format!("{:x}", hash.finalize())[..20].to_owned()
}

/// A reviewed cleanup: the exact ids, paths and sizes the client showed.
pub fn plan_cleanup(root: &Path, bot: &str, body: &Value) -> Result<(String, Value)> {
    let ids: Vec<String> = body["candidateIds"]
        .as_array()
        .context("candidateIds is required")?
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    ensure!(!ids.is_empty() && ids.len() <= 200, "Choose the files to clean");
    let large = large_files(root);
    let candidates = cleanup_candidates(root, bot, &large);
    let selected: Vec<&Value> = candidates.iter().filter(|row| ids.iter().any(|id| row["id"] == id.as_str())).collect();
    ensure!(selected.len() == ids.len(), "A cleanup candidate changed; refresh and choose again");
    let bytes: u64 = selected.iter().filter_map(|row| row["size"].as_u64()).sum();
    Ok((
        format!("Free {} by deleting {} file(s)", size(bytes), selected.len()),
        json!({"kind": "cleanup", "bot": bot, "bytes": bytes, "candidates": selected}),
    ))
}

pub fn apply_cleanup(root: &Path, bot: &str, plan: &Value) -> Result<Value> {
    let planned = plan["candidates"].as_array().context("invalid plan")?;
    ensure!(!planned.is_empty(), "Nothing was chosen");
    let large = large_files(root);
    let candidates = cleanup_candidates(root, bot, &large);
    let by_id: BTreeMap<&str, &Value> =
        candidates.iter().filter_map(|row| row["id"].as_str().map(|id| (id, row))).collect();
    let base = std::fs::canonicalize(root).ok();
    let data = crate::service::data_dir();
    let mut freed = 0u64;
    let mut removed = Vec::new();
    for row in planned {
        let id = row["id"].as_str().context("invalid plan")?;
        let current = by_id.get(id).context("A cleanup candidate changed; refresh and choose again")?;
        ensure!(current["size"] == row["size"], "A file changed size after you reviewed it");
        let path = PathBuf::from(current["path"].as_str().context("invalid candidate")?);
        let canonical = std::fs::canonicalize(&path).with_context(|| format!("reading {}", path.display()))?;
        let inside_workspace = base.as_ref().is_some_and(|base| canonical.starts_with(base));
        let inside_data = std::fs::canonicalize(&data).is_ok_and(|data| canonical.starts_with(data));
        ensure!(inside_workspace || inside_data, "That file is outside the workspace and Codync's data");
        ensure!(canonical.is_file(), "Only files are cleaned up");
        std::fs::remove_file(&canonical).with_context(|| format!("deleting {}", canonical.display()))?;
        freed = freed.saturating_add(current["size"].as_u64().unwrap_or(0));
        removed.push(json!({"path": canonical.to_string_lossy(), "size": current["size"]}));
    }
    Ok(json!({"freed": freed, "removed": removed}))
}

/// Readable bytes, for the approval summary.
fn size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 * 1024 {
        format!("{:.1} GiB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    } else if bytes >= 1024 * 1024 {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

/// Listening TCP ports and the process that owns each, best effort. A platform without a readable
/// tool answers with an empty list and a sentence rather than inventing ports.
async fn ports(process: &sysinfo::System) -> Value {
    if cfg!(windows) {
        let output = command("netstat", &["-ano", "-p", "tcp"]).await;
        return match output {
            Some(text) => {
                let rows = parse_netstat(&text, process);
                json!({"ports": rows, "note": if rows.is_empty() { Some("No listening TCP ports were reported.") } else { None }})
            }
            None => json!({"ports": [], "note": "netstat couldn't be read on this computer."}),
        };
    }
    if let Some(text) = command("lsof", &["-nP", "-iTCP", "-sTCP:LISTEN", "-Fpcn"]).await {
        let rows = parse_lsof(&text);
        if !rows.is_empty() {
            return json!({"ports": rows});
        }
    }
    if let Some(text) = command("ss", &["-ltnp"]).await {
        let rows = parse_ss(&text);
        if !rows.is_empty() {
            return json!({"ports": rows});
        }
    }
    match command("netstat", &["-an", "-p", "tcp"]).await {
        Some(text) => json!({"ports": parse_listen(&text), "note": "Port owners need lsof or ss on this computer."}),
        None => json!({"ports": [], "note": "No port tool (lsof, ss or netstat) could be read on this computer."}),
    }
}

async fn command(program: &str, args: &[&str]) -> Option<String> {
    let mut command = tokio::process::Command::new(crate::shell::program(program));
    command.args(args);
    let output = tokio::time::timeout(Duration::from_secs(5), command.output()).await.ok()?.ok()?;
    if !output.status.success() && output.stdout.is_empty() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).chars().take(512 * 1024).collect())
}

fn parse_netstat(text: &str, process: &sysinfo::System) -> Vec<Value> {
    let mut rows = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 5 || fields[0] != "TCP" || !fields[3].eq_ignore_ascii_case("LISTENING") {
            continue;
        }
        let (host, port) = split_address(fields[1]);
        let pid = fields[4].parse::<u32>().ok();
        rows.push(json!({"address": host, "port": port, "pid": pid,
            "process": pid.and_then(|pid| process.process(sysinfo::Pid::from_u32(pid))).map(|p| p.name().to_string_lossy().into_owned())}));
    }
    dedupe(rows)
}

fn parse_lsof(text: &str) -> Vec<Value> {
    let mut rows = Vec::new();
    let (mut pid, mut name) = (None, String::new());
    for line in text.lines() {
        if let Some(value) = line.strip_prefix('p') {
            pid = value.trim().parse::<u32>().ok();
            name.clear();
        } else if let Some(value) = line.strip_prefix('c') {
            name = value.trim().to_owned();
        } else if let Some(value) = line.strip_prefix('n') {
            let (host, port) = split_address(value);
            rows.push(json!({"address": host, "port": port, "pid": pid, "process": if name.is_empty() { Value::Null } else { json!(name) }}));
        }
    }
    dedupe(rows)
}

fn parse_ss(text: &str) -> Vec<Value> {
    let mut rows = Vec::new();
    for line in text.lines() {
        if !line.starts_with("LISTEN") {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 4 {
            continue;
        }
        let (host, port) = split_address(fields[3]);
        let pid = line
            .split("pid=")
            .nth(1)
            .and_then(|rest| rest.split([',', ')']).next())
            .and_then(|pid| pid.parse::<u32>().ok());
        let name = line.split("((\"").nth(1).and_then(|rest| rest.split('"').next());
        rows.push(json!({"address": host, "port": port, "pid": pid, "process": name}));
    }
    dedupe(rows)
}

fn parse_listen(text: &str) -> Vec<Value> {
    let mut rows = Vec::new();
    for line in text.lines() {
        if !line.contains("LISTEN") {
            continue;
        }
        let Some(field) = line.split_whitespace().find(|field| field.contains(':')) else { continue };
        let (host, port) = split_address(field);
        rows.push(json!({"address": host, "port": port, "pid": Value::Null, "process": Value::Null}));
    }
    dedupe(rows)
}

fn split_address(value: &str) -> (String, Option<u16>) {
    let value = value.trim_end_matches(":*");
    let Some((host, port)) = value.rsplit_once(':') else { return (value.to_owned(), None) };
    let host = host.trim_matches(|c| matches!(c, '[' | ']' | '*')).to_owned();
    let port = port.parse::<u16>().ok();
    (if host.is_empty() { "*".to_owned() } else { host }, port)
}

fn dedupe(rows: Vec<Value>) -> Vec<Value> {
    let mut seen = std::collections::HashSet::new();
    rows.into_iter()
        .filter(|row| {
            let key = format!("{}:{}:{}", row["address"], row["port"], row["pid"]);
            seen.insert(key)
        })
        .take(200)
        .collect()
}

/// `prepareComputerAction`'s cleanup branch needs the workspace to exist.
pub fn ensure_workspace(root: &Path) -> Result<()> {
    ensure!(root.is_dir(), "This bot's folder is missing");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ports_are_read_from_netstat_lines() {
        let text =
            "  TCP    0.0.0.0:3000    0.0.0.0:0    LISTENING    42\n  TCP    127.0.0.1:5432  0.0.0.0:0  LISTENING  7\n";
        let system = sysinfo::System::new();
        let rows = parse_netstat(text, &system);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["port"], 3000);
        assert_eq!(rows[0]["pid"], 42);
    }

    #[test]
    fn an_ss_line_names_its_process() {
        let text = "LISTEN 0 4096 127.0.0.1:3000 0.0.0.0:* users:((\"node\",pid=123,fd=20))\n";
        let rows = parse_ss(text);
        assert_eq!(rows[0]["port"], 3000);
        assert_eq!(rows[0]["pid"], 123);
        assert_eq!(rows[0]["process"], "node");
    }

    #[test]
    fn cleanup_ids_are_stable_for_the_same_path() {
        let path = Path::new("/tmp/a");
        assert_eq!(candidate_id("temp", path), candidate_id("temp", path));
        assert_ne!(candidate_id("temp", path), candidate_id("largeFile", path));
    }

    #[test]
    fn a_cleanup_removes_only_the_large_file_that_was_reviewed() {
        let root = std::env::temp_dir().join(format!("codync-cleanup-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        let large = root.join("large.bin");
        let file = std::fs::File::create(&large).unwrap();
        file.set_len(26 * 1024 * 1024).unwrap();
        drop(file);
        let rows = large_files(&root);
        assert_eq!(rows.len(), 1);
        let candidates = cleanup_candidates(&root, "bot", &rows);
        let id = candidates.iter().find(|row| row["kind"] == "largeFile").unwrap()["id"].as_str().unwrap().to_owned();
        let plan = plan_cleanup(&root, "bot", &json!({"candidateIds":[id]})).unwrap().1;
        apply_cleanup(&root, "bot", &plan).unwrap();
        assert!(!large.exists());
        std::fs::remove_dir_all(root).ok();
    }
}
