use super::{Capability, files, git, health, shells, snapshots, terminal};
use crate::hub::Hub;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const METHODS: &[&str] = &[
    "computerPanel",
    "listComputerFiles",
    "readComputerFile",
    "runComputerCommand",
    "workspaceFileInfo",
    "previewWorkspaceFile",
    "workspaceImagePreview",
    "downloadWorkspaceFile",
    "uploadWorkspaceFile",
    "workspaceFileHistory",
    "workspaceSnapshots",
    "createWorkspaceSnapshot",
    "setSnapshotRetention",
    "workspaceSnapshotDiff",
    "gitPanel",
    "gitDiff",
    "gitLog",
    "terminalTabs",
    "openTerminalTab",
    "readTerminalTab",
    "writeTerminalTab",
    "searchTerminalTab",
    "reconnectTerminalTab",
    "prepareComputerAction",
    "resolveComputerAction",
    "computerHealthPanel",
];
pub fn is_tool(name: &str) -> bool {
    matches!(name, "workspace_list" | "workspace_read" | "workspace_shell")
}
pub fn tools() -> Vec<Value> {
    vec![
        json!({"name":"workspace_list","description":"List up to 500 entries in a bot workspace directory. Paths are relative; no parent traversal.","inputSchema":{"type":"object","properties":{"path":{"type":"string"}}},"annotations":{"readOnlyHint":true}}),
        json!({"name":"workspace_read","description":"Preview a UTF-8 workspace file (128 KiB maximum).","inputSchema":{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]},"annotations":{"readOnlyHint":true}}),
        json!({"name":"workspace_shell","description":"Run one command in the bot workspace (30 seconds; output limited). Requires shell permission. This is the real host, not a sandbox.","inputSchema":{"type":"object","properties":{"command":{"type":"string"}},"required":["command"]}}),
    ]
}

pub async fn call(hub: &Arc<Hub>, method: &str, body: &Value, actor_kind: &str, actor_id: &str) -> Result<Value> {
    let bot = body["botId"].as_str().context("botId is required")?;
    let row = hub.store.bot(bot)?.filter(|row| !row.deleted && !row.config.is_group()).context("unknown bot")?;
    let actor = format!("{actor_kind}:{actor_id}");
    if method == "computerPanel" {
        return Ok(json!({
            "enabled": row.config.computer,
            "permissions": row.config.computer_permissions,
            "workspace": row.config.cwd,
            "screen": hub.screen.state(),
            "activity": hub.store.computer_activity(bot)?,
            "protectedBrowserAvailable": cfg!(windows),
            "services": {"research": crate::research::configuration_state(&hub.store), "slack": crate::slack::configuration_state(&hub.store)},
        }));
    }
    let root = PathBuf::from(&row.config.cwd);
    ensure!(!row.config.cwd.trim().is_empty() && root.is_dir(), "This bot has no folder yet");
    match method {
        "listComputerFiles" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            let path = body["path"].as_str().unwrap_or_default().to_owned();
            let result = blocking(&root, lease, move |root, lease| {
                lease.check()?;
                let page = files::list(root, &path)?;
                lease.check()?;
                Ok(page)
            })
            .await;
            record(hub, bot, method, &result, &actor);
            result
        }
        "readComputerFile" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            let path = body["path"].as_str().context("path is required")?.to_owned();
            let result = blocking(&root, lease, move |root, lease| {
                lease.check()?;
                let page = files::preview(root, &path)?;
                lease.check()?;
                Ok(page)
            })
            .await;
            record(hub, bot, method, &result, &actor);
            result
        }
        "previewWorkspaceFile" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            let path = body["path"].as_str().context("path is required")?.to_owned();
            blocking(&root, lease, move |root, lease| {
                lease.check()?;
                let page = files::preview(root, &path)?;
                lease.check()?;
                Ok(page)
            })
            .await
        }
        "workspaceImagePreview" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            let path = body["path"].as_str().context("path is required")?.to_owned();
            blocking(&root, lease, move |root, lease| {
                lease.check()?;
                let image = files::image_preview(root, &path)?;
                lease.check()?;
                Ok(image)
            })
            .await
        }
        "workspaceFileInfo" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            let path = body["path"].as_str().context("path is required")?.to_owned();
            blocking(&root, lease, move |root, lease| {
                lease.check()?;
                let info = files::info(root, &path)?;
                lease.check()?;
                Ok(info)
            })
            .await
        }
        "downloadWorkspaceFile" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            let path = body["path"].as_str().context("path is required")?.to_owned();
            let offset = body["offset"].as_u64().context("offset must be a nonnegative integer")?;
            blocking(&root, lease, move |root, lease| {
                lease.check()?;
                let chunk = files::download(root, &path, offset)?;
                lease.check()?;
                Ok(chunk)
            })
            .await
        }
        "uploadWorkspaceFile" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            lease.check()?;
            let hub = hub.clone();
            let bot = bot.to_owned();
            let body = body.clone();
            let actor = actor.clone();
            let root = root.clone();
            let result = tokio::task::spawn_blocking(move || {
                lease.check()?;
                let value = files::upload(&hub.workspace_uploads, &bot, &root, &body, &actor)?;
                lease.check()?;
                Ok(value)
            })
            .await??;
            Ok(result)
        }
        "workspaceFileHistory" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            let path = body["path"].as_str().context("path is required")?.to_owned();
            let before = body["before"].as_u64().and_then(|value| usize::try_from(value).ok());
            let limit = body["limit"].as_u64().and_then(|value| usize::try_from(value).ok());
            let owner = bot.to_owned();
            blocking(&root, lease, move |root, lease| {
                lease.check()?;
                let history = files::history(root, &owner, &path, before, limit)?;
                lease.check()?;
                Ok(history)
            })
            .await
        }
        "runComputerCommand" => {
            let lease = hub.computer.begin(hub, bot, Capability::Shell)?;
            let command = body["command"].as_str().context("command is required")?.to_owned();
            let result = terminal::run(&root, &command, lease.clone()).await;
            record(hub, bot, method, &result, &actor);
            result
        }
        "workspaceSnapshots" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            lease.check()?;
            let value = snapshots::list(bot);
            lease.check()?;
            Ok(value)
        }
        "createWorkspaceSnapshot" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            let label = body["label"].as_str().unwrap_or("Manual snapshot").to_owned();
            let root = root.clone();
            let bot = bot.to_owned();
            tokio::task::spawn_blocking(move || {
                lease.check()?;
                let value = snapshots::create(&root, &bot, &label, "manual")?;
                lease.check()?;
                Ok(value)
            })
            .await?
        }
        "setSnapshotRetention" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            lease.check()?;
            let bot = bot.to_owned();
            let body = body.clone();
            let value = tokio::task::spawn_blocking(move || snapshots::set_retention(&bot, &body)).await??;
            lease.check()?;
            Ok(value)
        }
        "workspaceSnapshotDiff" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            let id = body["snapshotId"].as_str().context("snapshotId is required")?.to_owned();
            let path = body["path"].as_str().map(str::to_owned);
            let root = root.clone();
            let bot = bot.to_owned();
            tokio::task::spawn_blocking(move || {
                lease.check()?;
                let value = snapshots::diff(&root, &bot, &id, path.as_deref())?;
                lease.check()?;
                Ok(value)
            })
            .await?
        }
        "gitPanel" => {
            let lease = hub.computer.begin(hub, bot, Capability::Shell)?;
            lease.check()?;
            let value = git::panel(hub, &root).await?;
            lease.check()?;
            Ok(value)
        }
        "gitDiff" => {
            let lease = hub.computer.begin(hub, bot, Capability::Shell)?;
            lease.check()?;
            let value = git::diff(&root, body).await?;
            lease.check()?;
            Ok(value)
        }
        "gitLog" => {
            let lease = hub.computer.begin(hub, bot, Capability::Shell)?;
            lease.check()?;
            let value = git::log(&root, body).await?;
            lease.check()?;
            Ok(value)
        }
        "terminalTabs" => {
            let lease = hub.computer.begin(hub, bot, Capability::Shell)?;
            lease.check()?;
            Ok(hub.shells.list(bot))
        }
        "openTerminalTab" => {
            let lease = hub.computer.begin(hub, bot, Capability::Shell)?;
            lease.check()?;
            if body["snapshotBefore"].as_bool().unwrap_or(false) {
                let files = hub.computer.begin(hub, bot, Capability::Files)?;
                files.check()?;
                let snapshot_root = root.clone();
                let snapshot_bot = bot.to_owned();
                tokio::task::spawn_blocking(move || {
                    files.check()?;
                    snapshots::auto(&snapshot_root, &snapshot_bot, "Before terminal")
                })
                .await??;
                lease.check()?;
            }
            let cols = u16::try_from(body["cols"].as_u64().unwrap_or(100)).unwrap_or(100);
            let rows = u16::try_from(body["rows"].as_u64().unwrap_or(30)).unwrap_or(30);
            let value = hub.shells.open(bot, &root, cols, rows)?;
            lease.check()?;
            Ok(value)
        }
        "readTerminalTab" => {
            let lease = hub.computer.begin(hub, bot, Capability::Shell)?;
            lease.check()?;
            let id = body["tabId"].as_str().context("tabId is required")?;
            let since = body["since"].as_u64().unwrap_or(0);
            hub.shells.read(bot, id, since)
        }
        "reconnectTerminalTab" => {
            let lease = hub.computer.begin(hub, bot, Capability::Shell)?;
            lease.check()?;
            let id = body["tabId"].as_str().context("tabId is required")?;
            hub.shells.reconnect(bot, id)
        }
        "searchTerminalTab" => {
            let lease = hub.computer.begin(hub, bot, Capability::Shell)?;
            lease.check()?;
            let id = body["tabId"].as_str().context("tabId is required")?;
            hub.shells.search(bot, id, body["query"].as_str().unwrap_or_default())
        }
        "writeTerminalTab" => {
            let lease = hub.computer.begin(hub, bot, Capability::Shell)?;
            lease.check()?;
            let id = body["tabId"].as_str().context("tabId is required")?;
            hub.shells.write(bot, id, body["data"].as_str().context("data is required")?)?;
            lease.check()?;
            Ok(json!({"written": true}))
        }
        "computerHealthPanel" => {
            let lease = hub.computer.begin(hub, bot, Capability::Files)?;
            lease.check()?;
            let value = health::panel(hub, bot, &root).await?;
            lease.check()?;
            Ok(value)
        }
        "prepareComputerAction" => prepare(hub, bot, &root, body, &actor).await,
        "resolveComputerAction" => resolve(hub, bot, &root, body, &actor).await,
        _ => bail!("unknown computer panel method"),
    }
}

async fn prepare(hub: &Arc<Hub>, bot: &str, root: &Path, body: &Value, actor: &str) -> Result<Value> {
    let action = body["action"].as_str().context("action is required")?;
    let (summary, details) = match action {
        "file.rename" => {
            ensure_capability(hub, bot, Capability::Files)?;
            files::plan_rename(bot, root, body)?
        }
        "file.delete" => {
            ensure_capability(hub, bot, Capability::Files)?;
            files::plan_delete(bot, root, body)?
        }
        "snapshot.restore" => {
            ensure_capability(hub, bot, Capability::Files)?;
            let (summary, details) = snapshots::plan_restore(root, bot, body)?;
            (summary, details)
        }
        "snapshot.delete" => {
            ensure_capability(hub, bot, Capability::Files)?;
            let id = body["snapshotId"].as_str().context("snapshotId is required")?;
            let list = snapshots::list(bot);
            let found = list["snapshots"].as_array().and_then(|rows| rows.iter().find(|row| row["id"] == id));
            ensure!(found.is_some(), "That snapshot no longer exists");
            let label = found.and_then(|row| row["label"].as_str()).unwrap_or(id);
            (format!("Delete snapshot {label}"), json!({"kind": "snapshot.delete", "bot": bot, "snapshotId": id}))
        }
        "snapshot.cleanup" => {
            if !super::approvals::cleanup_allowed(actor) {
                bail!("Retention cleanup runs only from the computer itself.");
            }
            ensure_capability(hub, bot, Capability::Files)?;
            snapshots::plan_cleanup(bot)?
        }
        "git.commit" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            git::plan_commit(body)?
        }
        "git.branch" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            git::plan_branch(root, body).await?
        }
        "git.checkout" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            git::plan_checkout(root, body).await?
        }
        "git.push" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            git::plan_push(root).await?
        }
        "git.pullRequest" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            git::plan_pull_request(root, body).await?
        }
        "terminal.close" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            let id = body["tabId"].as_str().context("tabId is required")?;
            let list = hub.shells.list(bot);
            let found = list["tabs"].as_array().and_then(|rows| rows.iter().find(|row| row["id"] == id));
            let title = found.and_then(|row| row["title"].as_str()).unwrap_or("terminal");
            (format!("Close {title}"), json!({"kind": "terminal.close", "tabId": id}))
        }
        "cleanup" => {
            if !super::approvals::cleanup_allowed(actor) {
                bail!("Cleanup runs only from the computer itself.");
            }
            ensure_capability(hub, bot, Capability::Files)?;
            health::ensure_workspace(root)?;
            health::plan_cleanup(root, bot, body)?
        }
        _ => bail!("That action isn't one Codync can prepare"),
    };
    hub.approvals.prepare(bot, action, summary, details, actor)
}

async fn resolve(hub: &Arc<Hub>, bot: &str, root: &Path, body: &Value, actor: &str) -> Result<Value> {
    let id = body["approvalId"].as_str().context("approvalId is required")?;
    let approve = body["approve"].as_bool().unwrap_or(false);
    if !approve {
        return hub.approvals.cancel(bot, id);
    }
    let pending = hub.approvals.take(bot, id)?;
    if pending.kind == "cleanup" && !super::approvals::cleanup_allowed(actor) {
        bail!("Cleanup runs only from the computer itself.");
    }
    let plan = &pending.details;
    let result = match pending.kind.as_str() {
        "file.rename" => {
            ensure_capability(hub, bot, Capability::Files)?;
            let root = root.to_path_buf();
            let bot = bot.to_owned();
            let plan = plan.clone();
            let actor = actor.to_owned();
            tokio::task::spawn_blocking(move || files::apply_rename(&bot, &root, &plan, &actor)).await??
        }
        "file.delete" => {
            ensure_capability(hub, bot, Capability::Files)?;
            let root = root.to_path_buf();
            let bot = bot.to_owned();
            let plan = plan.clone();
            let actor = actor.to_owned();
            tokio::task::spawn_blocking(move || files::apply_delete(&bot, &root, &plan, &actor)).await??
        }
        "snapshot.restore" => {
            ensure_capability(hub, bot, Capability::Files)?;
            let root = root.to_path_buf();
            let bot = bot.to_owned();
            let plan = plan.clone();
            let actor = actor.to_owned();
            tokio::task::spawn_blocking(move || snapshots::apply_restore(&root, &bot, &plan, &actor)).await??
        }
        "snapshot.delete" => {
            ensure_capability(hub, bot, Capability::Files)?;
            let id = plan["snapshotId"].as_str().context("invalid plan")?;
            snapshots::delete(bot, id)?
        }
        "snapshot.cleanup" => {
            if !super::approvals::cleanup_allowed(actor) {
                bail!("Retention cleanup runs only from the computer itself.");
            }
            ensure_capability(hub, bot, Capability::Files)?;
            let bot = bot.to_owned();
            let plan = plan.clone();
            tokio::task::spawn_blocking(move || snapshots::apply_cleanup(&bot, &plan)).await??
        }
        "git.commit" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            git::apply_commit(root, plan).await?
        }
        "git.branch" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            git::apply_branch(root, plan).await?
        }
        "git.checkout" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            git::apply_checkout(root, plan).await?
        }
        "git.push" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            git::apply_push(root, plan).await?
        }
        "git.pullRequest" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            git::apply_pull_request(hub, root, plan).await?
        }
        "terminal.close" => {
            ensure_capability(hub, bot, Capability::Shell)?;
            let id = plan["tabId"].as_str().context("invalid plan")?;
            hub.shells.close(bot, id)?
        }
        "cleanup" => {
            ensure_capability(hub, bot, Capability::Files)?;
            let root = root.to_path_buf();
            let bot = bot.to_owned();
            let plan = plan.clone();
            tokio::task::spawn_blocking(move || health::apply_cleanup(&root, &bot, &plan)).await??
        }
        other => bail!("That action can't be executed ({other})"),
    };
    let mut value = result;
    value["action"] = json!(pending.kind);
    value["approvalId"] = json!(pending.id);
    Ok(value)
}

fn ensure_capability(hub: &Hub, bot: &str, capability: Capability) -> Result<()> {
    hub.computer.begin(hub, bot, capability).map(|_| ())
}

async fn blocking<T: Send + 'static>(
    root: &Path,
    lease: super::Lease,
    work: impl FnOnce(&Path, &super::Lease) -> Result<T> + Send + 'static,
) -> Result<T> {
    let root = root.to_path_buf();
    let value = tokio::task::spawn_blocking(move || {
        lease.check()?;
        work(&root, &lease)
    })
    .await??;
    Ok(value)
}

fn record(hub: &Hub, bot: &str, method: &str, result: &Result<Value>, actor: &str) {
    let outcome = if result.as_ref().is_ok_and(|value| value["success"] != false) {
        crate::store::ComputerActivityResult::Success
    } else {
        crate::store::ComputerActivityResult::Failed
    };
    let (kind, id) = actor.split_once(':').unwrap_or(("owner", actor));
    if let Err(error) = hub.store.record_computer_activity_as(bot, method, outcome, kind, id) {
        tracing::warn!(%error, "couldn't retain computer activity");
    }
}

/// The agent-facing workspace tools. They share the panel's path policy and capability leases.
pub async fn tool(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    let capability = if name == "workspace_shell" { Capability::Shell } else { Capability::Files };
    let mut lease = hub.computer.begin(hub, bot, capability)?;
    let root = PathBuf::from(hub.store.bot(bot)?.context("unknown bot")?.config.cwd);
    if name == "workspace_shell" {
        return terminal::run(&root, args["command"].as_str().context("command is required")?, lease).await;
    }
    let guard = lease.clone();
    let work = async {
        match name {
            "workspace_list" => super::workspace::list(&root, args["path"].as_str().unwrap_or(""), &guard).await,
            "workspace_read" => {
                super::workspace::read(&root, args["path"].as_str().context("path is required")?, &guard).await
            }
            _ => bail!("unknown workspace tool"),
        }
    };
    tokio::select! {
        biased;
        () = lease.cancelled() => bail!("File permission revoked; request cancelled."),
        result = work => result
    }
}
