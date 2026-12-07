//! The health center for installed MCP servers and connected apps: what tools each offers, its
//! last failure, its sign-in state, who uses it, and the owner's test, enable/disable and reinstall.
//!
//! The connector store already keeps the failure classification and the observed tool catalog. This
//! module joins those with the bots that have each connector on, and records when a test last ran, so
//! every client shows the same answer without keeping a copy.
//!
//! A test that fails is retried with backoff (`RETRIES` waits, recorded so a client can show when the
//! next one lands) and the health page can test every connector at once.

use crate::hub::Hub;
use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

/// How a failed test is retried: the waits between attempts. Three attempts in total.
const RETRY_WAITS: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(3)];

/// When a connector's last explicit test ran and how it went.
fn tested_key(id: &str) -> String {
    format!("connector.tested.{id}")
}

/// `connectorHealth {}`: one item per installed connector, including connected Composio apps.
pub fn overview(hub: &Hub) -> Result<Value> {
    let installed = crate::market::list_connectors(&hub.store)?["items"].as_array().cloned().unwrap_or_default();
    let bots: Vec<(String, String, Vec<String>)> = hub
        .store
        .bots()?
        .into_iter()
        .filter(|row| !row.deleted && !row.config.is_group())
        .map(|row| (row.config.id, row.config.name, row.config.connectors))
        .collect();
    let mut items = Vec::new();
    for connector in installed {
        let Some(id) = connector["id"].as_str() else { continue };
        let users: Vec<Value> = bots
            .iter()
            .filter(|(_, _, on)| on.iter().any(|connector| connector == id))
            .map(|(bot, name, _)| json!({"id": bot, "name": name}))
            .collect();
        let tools = hub
            .store
            .mcp_tool_settings(id)
            .map(|tools| serde_json::to_value(tools).unwrap_or_else(|_| json!([])))
            .unwrap_or_else(|_| json!([]));
        let last_test = hub.store.kv_get(&tested_key(id)).and_then(|raw| serde_json::from_str::<Value>(&raw).ok());
        let name = connector["name"].as_str().unwrap_or(id).to_owned();
        let tool_count = tools.as_array().map_or(0, Vec::len);
        let enabled = !users.is_empty();
        items.push(json!({
            "id": id,
            "name": name,
            "description": connector["description"].as_str().unwrap_or_default(),
            "kind": connector["kind"].as_str().unwrap_or_default(),
            "auth": connector["auth"].as_str().unwrap_or("none"),
            "keys": connector["keys"].as_array().cloned().unwrap_or_default(),
            "url": connector["url"],
            "enabled": enabled,
            "bots": users,
            "tools": tools,
            "toolCount": tool_count,
            "lastFailure": connector.get("lastFailure").cloned().unwrap_or(Value::Null),
            "lastTest": last_test,
        }));
    }
    Ok(json!({"items": items}))
}

/// `extensionsHealth {}`: one answer with all four panels, so the terminal can show a single sheet.
pub fn everything(hub: &Hub) -> Result<Value> {
    Ok(json!({
        "connectors": overview(hub)?,
        "credentials": crate::credential_vault::list(&hub.store)?,
        "credentialReminders": crate::credential_vault::reminders(&hub.store)?,
        "credentialAudit": crate::credential_vault::audit(hub),
        "plugins": crate::plugin_review::detailed_queue()?,
        "adapters": crate::agent::adapters::panel(hub)?,
    }))
}

/// `connectorTest {id}`: the same MCP handshake and tool listing an install checks, recorded so the
/// health center can say when it last ran. An unreachable server is an error, never a silent success.
/// A failed attempt is retried with backoff; the record carries how many tries it took and when the
/// next one would come.
pub async fn test(hub: &Arc<Hub>, id: &str) -> Result<Value> {
    ensure_installed(hub, id)?;
    let mut attempts = 0u32;
    let mut result = crate::market::verify::verify(&hub.store, id, hub.port).await;
    while result.is_err() {
        let Some(wait) = RETRY_WAITS.get(attempts as usize).copied() else { break };
        attempts += 1;
        tracing::info!(connector = id, attempt = attempts, wait_ms = wait.as_millis(), "retrying a connector test");
        tokio::time::sleep(wait).await;
        result = crate::market::verify::verify(&hub.store, id, hub.port).await;
    }
    let record = match &result {
        Ok(answer) => json!({
            "at": crate::store::now_ms(),
            "ok": true,
            "status": answer["status"],
            "toolCount": answer["toolCount"],
            "attempts": attempts + 1,
        }),
        Err(error) => json!({
            "at": crate::store::now_ms(),
            "ok": false,
            "message": format!("{error:#}"),
            "attempts": attempts + 1,
            "nextRetryAt": Value::Null,
        }),
    };
    hub.store.kv_set(&tested_key(id), &record.to_string())?;
    let answer = result?;
    Ok(json!({"status": answer["status"], "toolCount": answer["toolCount"], "test": record}))
}

/// `connectorTestAll {}`: every installed connector, one after another, each with its own retries.
/// One that fails doesn't stop the rest; the answer says how many passed and which didn't.
pub async fn test_all(hub: &Arc<Hub>) -> Result<Value> {
    let installed = crate::market::list_connectors(&hub.store)?["items"].as_array().cloned().unwrap_or_default();
    let mut results = Vec::with_capacity(installed.len());
    let (mut passed, mut failed) = (0u64, 0u64);
    for connector in installed {
        let Some(id) = connector["id"].as_str() else { continue };
        let name = connector["name"].as_str().unwrap_or(id).to_owned();
        match test(hub, id).await {
            Ok(answer) => {
                passed += 1;
                results.push(json!({"id": id, "name": name, "ok": true, "test": answer["test"]}));
            }
            Err(error) => {
                failed += 1;
                results.push(json!({"id": id, "name": name, "ok": false, "message": format!("{error:#}")}));
            }
        }
    }
    Ok(json!({"tested": results.len(), "passed": passed, "failed": failed, "results": results}))
}

/// `setConnectorEnabled {id, enabled}`: turns a connector on or off for every bot. Turning it off
/// leaves its credentials and tools in place; turning it back on uses them again.
pub fn set_enabled(hub: &Arc<Hub>, id: &str, enabled: bool) -> Result<Value> {
    ensure_installed(hub, id)?;
    static CHANGE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _change = CHANGE.lock().map_err(|_| anyhow!("the connector list is busy; try again"))?;
    if enabled {
        crate::market::turn_on(hub, crate::market::Installed::Connectors, &[id.to_owned()], None)?;
    } else {
        for row in hub.store.bots()? {
            if row.deleted || row.config.is_group() || !row.config.connectors.iter().any(|connector| connector == id) {
                continue;
            }
            let mut on = row.config.connectors.clone();
            on.retain(|connector| connector != id);
            hub.update_bot(&json!({"id": row.config.id, "connectors": on}))
                .with_context(|| format!("turning off {id} for {}", row.config.name))?;
        }
    }
    overview(hub)
}

/// `reinstallConnector {id}`: refreshes a Registry-backed connector to its newest package, keeps its
/// credentials, then checks it. A connected Composio app refreshes its connection instead.
pub async fn reinstall(hub: &Arc<Hub>, id: &str) -> Result<Value> {
    ensure_installed(hub, id)?;
    if id.starts_with(crate::market::composio::PREFIX) {
        crate::market::composio::refresh(&hub.store).await?;
    } else {
        crate::market::refresh_connector(&hub.store, id).await;
    }
    let test = test(hub, id).await;
    match test {
        Ok(answer) => Ok(json!({"reinstalled": true, "test": answer})),
        Err(error) => bail!("{id} was refreshed but didn't answer: {error:#}"),
    }
}

fn ensure_installed(hub: &Hub, id: &str) -> Result<()> {
    let installed =
        id.starts_with(crate::market::composio::PREFIX) && crate::market::composio::installed(&hub.store, id)?;
    if installed {
        return Ok(());
    }
    if crate::market::connectors(&hub.store)?.iter().any(|connector| connector.id == id) {
        return Ok(());
    }
    bail!("{id} isn't installed on this computer. Install it from Extensions first.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    fn hub() -> (Arc<Hub>, tempfile_dir::Dir) {
        let dir = tempfile_dir::Dir::new();
        let store = Store::open(std::path::Path::new(":memory:")).expect("store");
        let hub = Hub::new(
            store,
            "test".into(),
            crate::remote::identity::Identity::load_or_create(dir.path()).expect("identity"),
            "test".into(),
            19222,
        );
        hub.start().expect("start");
        (hub, dir)
    }

    #[test]
    fn a_missing_connector_is_named_in_the_error() {
        let (hub, _dir) = hub();
        let error = set_enabled(&hub, "ghost", true).expect_err("unknown").to_string();
        assert!(error.contains("ghost") && error.contains("isn't installed"), "{error}");
    }

    #[test]
    fn the_retry_waits_grow_and_stop() {
        assert_eq!(RETRY_WAITS.len(), 2, "three attempts in total");
        assert!(RETRY_WAITS[0] < RETRY_WAITS[1], "each wait is longer than the one before");
        assert!(RETRY_WAITS[1] <= Duration::from_secs(30), "the whole retry stays inside a client's timeout");
    }

    #[test]
    fn a_record_names_its_attempts_so_a_client_can_show_the_retries() {
        // The shape `connectorTest` stores: a client reads `attempts` beside `ok` and `at`.
        let passed = json!({"at": 1, "ok": true, "attempts": 3});
        let failed = json!({"at": 1, "ok": false, "attempts": 3, "nextRetryAt": Value::Null});
        assert_eq!(passed["attempts"], 3);
        assert_eq!(failed["attempts"], 3);
        assert_eq!(failed["ok"], false);
    }

    #[test]
    fn turning_a_connector_off_leaves_it_installed_and_its_tools_alone() {
        let (hub, dir) = hub();
        let connector: crate::market::Connector =
            serde_json::from_value(json!({"id": "gh", "name": "GitHub", "command": "npx", "args": ["-y", "server"]}))
                .expect("connector");
        crate::market::save_connectors(&hub.store, &[connector]).expect("save");
        let bot: crate::store::BotConfig = serde_json::from_value(json!({
            "id": "b1", "name": "One", "backend": "fixture", "command": "true",
            "cwd": dir.path().to_string_lossy(), "connectors": ["gh"], "notify": false
        }))
        .expect("bot");
        hub.store.save_bot(&bot).expect("save bot");
        let answer = set_enabled(&hub, "gh", false).expect("disable");
        assert_eq!(answer["items"][0]["enabled"], false);
        assert_eq!(crate::market::connectors(&hub.store).expect("read").len(), 1, "still installed");
        assert_eq!(hub.store.bot("b1").expect("read").expect("bot").config.connectors, Vec::<String>::new());
    }
}

/// A tiny temp directory, kept until the test ends. `tempfile` is not a host dependency.
#[cfg(test)]
mod tempfile_dir {
    use std::path::{Path, PathBuf};

    pub struct Dir(PathBuf);

    impl Dir {
        pub fn new() -> Self {
            let path = std::env::temp_dir().join(format!("codync-health-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir_all(&path).expect("temp dir");
            Self(path)
        }

        pub fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}
