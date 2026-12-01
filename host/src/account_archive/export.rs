//! `exportAccount`: this computer's account as an [`Archive`]. Blocking (memory files are read from disk).

use super::{
    Archive, ArchivedArtifact, ArchivedBot, ArchivedBudget, ArchivedNote, ArchivedRoutine, ArchivedSettings, FORMAT,
    VERSION,
};
use crate::chat::memory::files;
use crate::chat::{artifacts, collections};
use crate::hub::Hub;
use crate::store::{BotKind, now_ms};
use anyhow::Result;
use codync_mem::files as mf;
use serde_json::Value;
use std::collections::HashMap;

pub(crate) fn archive(hub: &Hub) -> Result<Value> {
    let bots: Vec<_> = hub
        .store
        .bots()?
        .into_iter()
        .filter(|row| !row.deleted && row.config.kind == BotKind::Agent)
        .map(|row| row.config)
        .collect();
    // A reference local to the file, so nothing in it names this computer's bot ids.
    let refs: HashMap<&str, String> =
        bots.iter().enumerate().map(|(i, cfg)| (cfg.id.as_str(), format!("bot-{}", i + 1))).collect();
    let mut archive = Archive { format: FORMAT.into(), version: VERSION, exported_at: now_ms(), ..Archive::default() };
    let mut shared_read = false;
    for cfg in &bots {
        let reference = refs[cfg.id.as_str()].clone();
        archive.bots.push(ArchivedBot { reference: reference.clone(), bundle: crate::bundle::export(&[cfg.clone()])? });
        let listed = hub.routines.list(&cfg.id, |_| false);
        for routine in listed["routines"].as_array().into_iter().flatten() {
            archive.routines.push(ArchivedRoutine {
                bot: reference.clone(),
                name: routine["name"].as_str().unwrap_or_default().into(),
                instruction: routine["instruction"].as_str().unwrap_or_default().into(),
                triggers: routine["triggers"].clone(),
                timeout_seconds: routine["timeoutSeconds"].as_u64(),
                thread: routine["thread"] == true,
            });
        }
        files::scan(hub, cfg);
        archive.memory.extend(notes(hub, Some(&cfg.id), Some(&reference))?);
        if !shared_read && files::layers(cfg).contains(&None) {
            archive.memory.extend(notes(hub, None, None)?);
            shared_read = true;
        }
        let groups = collections::list(&hub.store, &cfg.id);
        for artifact in artifacts::list(&hub.store, &cfg.id) {
            let in_groups =
                groups.iter().filter(|c| c.artifact_ids.contains(&artifact.id)).map(|c| c.name.clone()).collect();
            archive.artifacts.push(ArchivedArtifact {
                bot: reference.clone(),
                id: artifact.id,
                title: artifact.title,
                kind: serde_json::to_value(artifact.kind)?,
                updated_at: artifact.updated_at,
                collections: in_groups,
            });
        }
    }
    archive.settings = ArchivedSettings { token_budgets: budgets(hub, &refs) };
    Ok(serde_json::to_value(&archive)?)
}

/// The notes of one memory layer as they are on disk now; `reference` names the bot in the file.
fn notes(hub: &Hub, layer: Option<&str>, reference: Option<&str>) -> Result<Vec<ArchivedNote>> {
    let listed = hub.store.memory_read(|c| mf::layer(c, layer))?;
    let mut out = Vec::new();
    for file in listed.into_iter().filter(|f| !f.deleted) {
        if let Some(content) = files::read(layer, &file.name)? {
            out.push(ArchivedNote { bot: reference.map(str::to_owned), name: file.name, content });
        }
    }
    Ok(out)
}

/// The daily token limits of the exported bots and of all bots together.
fn budgets(hub: &Hub, refs: &HashMap<&str, String>) -> Vec<ArchivedBudget> {
    let status = hub.budget.status(now_ms());
    status["budgets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let key = row["botId"].as_str()?;
            let bot = if key == "*" { "*".to_owned() } else { refs.get(key)?.clone() };
            Some(ArchivedBudget { bot, limit: row["limit"].as_u64()? })
        })
        .collect()
}
