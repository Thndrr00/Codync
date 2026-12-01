//! Host-owned memory tools. The four clients render the same sections and action forms;
//! arguments and optimistic hashes are validated again here, never trusted from a form.

mod bench;
mod bench_fixture;
mod context_view;
mod graph;
mod packs;
mod provenance;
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
        let confirmed = body["confirmed"] == true;
        match action {
            "save" | "forget" | "merge" | "restore" => graph::act(hub, &cfg, action, args, confirmed)?,
            a if provenance::ACTIONS.contains(&a) => provenance::act(hub, &cfg, a, args, confirmed)?,
            a if context_view::ACTIONS.contains(&a) => context_view::act(hub, &cfg, a, args)?,
            a if bench::ACTIONS.contains(&a) => bench::act(hub, &cfg, a, args)?,
            a if packs::ACTIONS.contains(&a) => packs::act(hub, &cfg, a, args, confirmed)?,
            _ => bail!("Unknown memory action; reload the memory tools."),
        }
    }
    view(hub, &cfg)
}

fn view(hub: &Hub, cfg: &BotConfig) -> Result<Value> {
    Ok(json!({"sections": [
        graph::section(hub, cfg)?,
        provenance::section(hub, cfg)?,
        context_view::section(hub, cfg)?,
        bench::section(hub, cfg),
        packs::section(hub, cfg),
    ]}))
}

/// The memory layer a form names: the bot's own, or the shared one when the bot uses it.
fn layer<'a>(cfg: &'a BotConfig, args: &Value) -> Result<Option<&'a str>> {
    if arg(args, "shared")? != "true" {
        return Ok(Some(cfg.id.as_str()));
    }
    if !super::shared(cfg) {
        bail!("Enable shared memory before editing it.");
    }
    Ok(None)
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
