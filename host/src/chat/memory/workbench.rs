//! Host-owned memory tools. The four clients render the same sections and action forms;
//! arguments and optimistic hashes are validated again here, never trusted from a form.

mod graph;
#[cfg(test)]
mod tests;

use crate::hub::Hub;
use crate::store::BotConfig;
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::sync::Arc;

pub const METHODS: &[&str] = &["memoryWorkbench", "memoryWorkbenchAction"];

pub async fn call(hub: &Arc<Hub>, method: &str, body: &Value) -> Result<Value> {
    let (hub, method, body) = (hub.clone(), method.to_owned(), body.clone());
    tokio::task::spawn_blocking(move || dispatch(&hub, &method, &body)).await?
}

fn dispatch(hub: &Hub, method: &str, body: &Value) -> Result<Value> {
    let id = arg(body, "botId")?;
    let cfg =
        hub.store.bot(id)?.filter(|b| !b.deleted && !b.config.is_group()).context("Pick an existing bot.")?.config;
    super::files::scan(hub, &cfg);
    if method == "memoryWorkbenchAction" {
        let action = arg(body, "action")?;
        let args = &body["args"];
        match action {
            "save" | "forget" | "merge" | "restore" => graph::act(hub, &cfg, action, args, body["confirmed"] == true)?,
            _ => bail!("Unknown memory action; reload the memory tools."),
        }
    }
    view(hub, &cfg)
}

fn view(hub: &Hub, cfg: &BotConfig) -> Result<Value> {
    Ok(json!({"sections": [graph::section(hub, cfg)?]}))
}

fn arg<'a>(body: &'a Value, key: &str) -> Result<&'a str> {
    body[key].as_str().with_context(|| format!("{key} is required."))
}

fn section(id: &str, title: &str, detail: &str, items: Vec<Value>, actions: Vec<Value>) -> Value {
    json!({"id": id, "title": title, "detail": detail, "items": items, "actions": actions})
}

fn item(id: &str, title: &str, detail: &str, text: &str, links: Vec<Value>, actions: Vec<Value>) -> Value {
    json!({"id": id, "title": title, "detail": detail, "text": text, "links": links, "actions": actions})
}

fn action(id: &str, label: &str, args: Value, fields: Vec<Value>, confirmation: &str) -> Value {
    json!({"id": id, "label": label, "args": args, "fields": fields, "confirmation": confirmation})
}

fn field(key: &str, label: &str, value: &str, multiline: bool, options: Vec<Value>) -> Value {
    json!({"key": key, "label": label, "value": value, "multiline": multiline, "options": options})
}

fn choice(id: &str, label: &str) -> Value {
    json!({"id": id, "label": label})
}
