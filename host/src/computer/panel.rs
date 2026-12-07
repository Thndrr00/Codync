use super::{Capability, runtime, terminal, workspace};
use crate::hub::Hub;
use crate::store::{ComputerActivityRecord, ComputerActivityResult, file_detail, now_ms};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::sync::Arc;

pub const METHODS: &[&str] =
    &["computerPanel", "listComputerFiles", "readComputerFile", "writeComputerFile", "runComputerCommand"];
pub fn is_tool(name: &str) -> bool {
    matches!(name, "workspace_list" | "workspace_read" | "workspace_write" | "workspace_shell")
}
pub fn tools() -> Vec<Value> {
    vec![
        json!({"name":"workspace_list","description":"List up to 500 entries in a bot workspace directory. Paths are relative; no parent traversal.","inputSchema":{"type":"object","properties":{"path":{"type":"string"}}},"annotations":{"readOnlyHint":true}}),
        json!({"name":"workspace_read","description":"Preview a UTF-8 workspace file (128 KiB maximum).","inputSchema":{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]},"annotations":{"readOnlyHint":true}}),
        json!({"name":"workspace_write","description":"Save UTF-8 text to a relative workspace path (256 KiB maximum), making folders as needed. The answer is the path and its size, never the contents.","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"text":{"type":"string"}},"required":["path","text"]}}),
        json!({"name":"workspace_shell","description":"Run one command in the bot computer (30 seconds; output limited). It runs here, or in the bot's Docker container when its computer runtime is Container; without Docker it falls back to the local workspace and says so in the panel. Requires shell permission.","inputSchema":{"type":"object","properties":{"command":{"type":"string"}},"required":["command"]}}),
    ]
}
pub async fn call(hub: &Arc<Hub>, method: &str, body: &Value, actor_kind: &str, actor_id: &str) -> Result<Value> {
    let bot = body["botId"].as_str().context("botId is required")?;
    if method == "computerPanel" {
        let row = hub.store.bot(bot)?.filter(|row| !row.deleted && !row.config.is_group()).context("unknown bot")?;
        let computer = runtime::Runtime::resolve(&row.config, &row.config.computer_runtime);
        return Ok(json!({"enabled":row.config.computer,"permissions":row.config.computer_permissions,
            "workspace":computer.root().display().to_string(),"screen":hub.screen.state(),"activity":hub.store.computer_activity(bot)?,"protectedBrowserAvailable":cfg!(windows),
            "runtime":runtime::status(hub, &row.config).await,"runtimeChoices":["local","container"],
            "browser":{"profile":computer.browser_profile().display().to_string(),"inContainer":computer.is_container()},
            "scriptLimit":{"perHour":crate::routines::limits::saved(&hub.store),"choices":crate::routines::limits::CHOICES},
            "localApps":crate::local_apps::status(&hub.store)?,
            "planStart":{"afterMs":crate::external::plan::saved(&hub.store),"presets":crate::external::plan::PRESETS},
            "services":{"research":crate::research::configuration_state(&hub.store),"slack":crate::slack::configuration_state(&hub.store)}}));
    }
    let name = match method {
        "listComputerFiles" => "workspace_list",
        "readComputerFile" => "workspace_read",
        "writeComputerFile" => "workspace_write",
        "runComputerCommand" => "workspace_shell",
        _ => bail!("unknown computer panel method"),
    };
    let result = tool(hub, bot, name, body).await;
    let outcome = if result.as_ref().is_ok_and(|value| value["success"] != false) {
        ComputerActivityResult::Success
    } else {
        ComputerActivityResult::Failed
    };
    let detail = activity_detail(name, body, result.as_ref().ok());
    let record = ComputerActivityRecord {
        // The panel is not a conversation; the bot's own chat is the closest lane a reader knows.
        bot,
        conversation: bot,
        action: name,
        detail: &detail,
        result: outcome,
        actor_kind,
        actor_id,
        request_id: "",
        at: now_ms(),
    };
    if let Err(error) = hub.store.record_computer_activity_full(&record) {
        tracing::warn!(%error, "couldn't retain owner computer activity");
    }
    result
}
pub async fn tool(hub: &Arc<Hub>, bot: &str, name: &str, args: &Value) -> Result<Value> {
    let capability = if name == "workspace_shell" { Capability::Shell } else { Capability::Files };
    let mut lease = hub.computer.begin(hub, bot, capability)?;
    let cfg = hub.store.bot(bot)?.filter(|row| !row.deleted).context("unknown bot")?.config;
    let runtime = runtime::Runtime::resolve(&cfg, &cfg.computer_runtime);
    if name == "workspace_shell" {
        return terminal::run(&runtime, args["command"].as_str().context("command is required")?, lease).await;
    }
    let root = runtime.root().to_path_buf();
    let guard = lease.clone();
    let work = async {
        match name {
            "workspace_list" => workspace::list(&root, args["path"].as_str().unwrap_or(""), &guard).await,
            "workspace_read" => {
                workspace::read(&root, args["path"].as_str().context("path is required")?, &guard).await
            }
            "workspace_write" => {
                workspace::write(
                    &root,
                    args["path"].as_str().context("path is required")?,
                    args["text"].as_str().context("text is required")?,
                    &guard,
                )
                .await
            }
            _ => bail!("unknown workspace tool"),
        }
    };
    tokio::select! { biased; () = lease.cancelled() => bail!("File permission revoked; request cancelled."), result = work => result }
}

/// The bounded line the activity trail keeps for one action: what ran and where, or a short tail of
/// what it printed. Never file contents, a secret or a full error.
pub(crate) fn activity_detail(name: &str, args: &Value, result: Option<&Value>) -> String {
    let Some(value) = result else { return "failed".to_owned() };
    match name {
        "workspace_list" => {
            let path = args["path"].as_str().unwrap_or("");
            format!("{path} · {} entries", value["items"].as_array().map_or(0, Vec::len))
        }
        "workspace_read" => {
            let path = args["path"].as_str().unwrap_or("");
            format!("{path} · {} bytes", value["text"].as_str().map_or(0, str::len))
        }
        "workspace_write" => file_detail(
            value["path"].as_str().unwrap_or_default(),
            value["size"].as_u64().and_then(|size| usize::try_from(size).ok()).unwrap_or_default(),
        ),
        "workspace_shell" => {
            let code = value["exitCode"].map(|code| code.to_string()).unwrap_or_else(|| "?".into());
            let out = value["stdout"].as_str().unwrap_or_default();
            let err = value["stderr"].as_str().unwrap_or_default();
            format!("exit {code}\n{out}{err}")
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_file_row_keeps_the_path_and_size_not_the_text() {
        let result = json!({"path": "notes/today.md", "size": 42});
        let detail =
            activity_detail("workspace_write", &json!({"path": "notes/today.md", "text": "private"}), Some(&result));
        assert_eq!(detail, "notes/today.md · 42 bytes");
        assert!(!detail.contains("private"));
    }

    #[test]
    fn a_read_row_never_keeps_the_file_text() {
        let result = json!({"text": "private contents"});
        let detail = activity_detail("workspace_read", &json!({"path": "a.txt"}), Some(&result));
        assert_eq!(detail, "a.txt · 16 bytes");
        assert!(!detail.contains("private"));
    }

    #[test]
    fn a_command_row_keeps_a_bounded_tail_of_its_output() {
        let result = json!({"stdout": "x".repeat(2_000), "stderr": "the error", "exitCode": 1});
        let detail = activity_detail("workspace_shell", &json!({}), Some(&result));
        assert!(detail.starts_with("exit 1\n"));
        assert!(detail.ends_with("the error"));
    }
}
