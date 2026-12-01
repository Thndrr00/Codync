//! A whole account as one portable file: bots (as bot bundles), routines, memory notes, artifact
//! metadata and per-bot settings. `exportAccount` writes it, `previewAccountImport` says what each
//! item would do on this computer (new, already there, conflict, unavailable) and
//! `importAccount` applies it with the chosen conflict resolution.
//!
//! Nothing tied to the exporting computer travels: folders, accounts, connectors, commands,
//! secrets, chat history and artifact contents stay there (see `bundle.rs`). Imported routines
//! start turned off, so nothing runs before the person looks at it.

mod apply;
mod export;
mod plan;
#[cfg(test)]
mod tests;

use crate::hub::Hub;
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;

/// Methods this module answers (see `api::host`).
pub const METHODS: &[&str] = &["exportAccount", "previewAccountImport", "importAccount"];

const FORMAT: &str = "codync-account";
const VERSION: u32 = 1;
const MAX_BOTS: usize = 200;
const MAX_ROUTINES: usize = 1_000;
const MAX_NOTES: usize = 2_000;
const MAX_ARTIFACTS: usize = 5_000;
/// The longest memory note a file may carry; a real note is capped far lower by tokens.
const MAX_NOTE_BYTES: usize = 64 * 1024;

/// The portable file.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Archive {
    pub format: String,
    pub version: u32,
    #[serde(default)]
    pub exported_at: i64,
    #[serde(default)]
    pub bots: Vec<ArchivedBot>,
    #[serde(default)]
    pub routines: Vec<ArchivedRoutine>,
    #[serde(default)]
    pub memory: Vec<ArchivedNote>,
    #[serde(default)]
    pub artifacts: Vec<ArchivedArtifact>,
    #[serde(default)]
    pub settings: ArchivedSettings,
}

/// A bot, as the one-bot bundle `bundle::export` makes, under a reference local to the file.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedBot {
    #[serde(rename = "ref")]
    pub reference: String,
    pub bundle: Value,
}

impl ArchivedBot {
    pub fn name(&self) -> &str {
        self.bundle["bots"][0]["name"].as_str().unwrap_or_default()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedRoutine {
    /// The `ref` of its bot in this file.
    pub bot: String,
    pub name: String,
    pub instruction: String,
    pub triggers: Value,
    #[serde(default)]
    pub timeout_seconds: Option<u64>,
    #[serde(default)]
    pub thread: bool,
}

/// A memory note; `bot` is `None` for the shared layer every sharing bot reads.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedNote {
    #[serde(default)]
    pub bot: Option<String>,
    pub name: String,
    pub content: String,
}

/// What is known about an artifact; its contents stay on the computer that made it.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedArtifact {
    pub bot: String,
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub kind: Value,
    #[serde(default)]
    pub updated_at: i64,
    #[serde(default)]
    pub collections: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedSettings {
    #[serde(default)]
    pub token_budgets: Vec<ArchivedBudget>,
}

/// A daily token limit: `bot` is a bot `ref`, or `*` for all bots together.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ArchivedBudget {
    pub bot: String,
    pub limit: u64,
}

/// The parts of a file a person can choose to import.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub enum Section {
    Bots,
    Routines,
    Memory,
    Artifacts,
    Settings,
}

impl Section {
    pub const ALL: [Self; 5] = [Self::Bots, Self::Routines, Self::Memory, Self::Artifacts, Self::Settings];
}

/// What to do with an item that already exists here in another form.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Resolution {
    /// Keep what is here; the item is left out.
    #[default]
    Skip,
    /// Keep what is here and add the imported one beside it, renamed.
    KeepBoth,
}

impl Archive {
    /// Reads a file a client sent, refusing what isn't one, is too new or too large.
    pub fn parse(value: &Value) -> Result<Self> {
        if value["format"] != FORMAT {
            bail!("This isn't a Codync account file");
        }
        if value["version"].as_u64().is_none_or(|v| v > u64::from(VERSION)) {
            bail!("This account file is from a newer Codync; update to import it");
        }
        let archive: Self = serde_json::from_value(value.clone())
            .map_err(|e| anyhow::anyhow!("The account file is unreadable: {e}"))?;
        ensure!(archive.bots.len() <= MAX_BOTS, "An account file holds at most {MAX_BOTS} bots");
        ensure!(archive.routines.len() <= MAX_ROUTINES, "An account file holds at most {MAX_ROUTINES} routines");
        ensure!(archive.memory.len() <= MAX_NOTES, "An account file holds at most {MAX_NOTES} memory notes");
        ensure!(archive.artifacts.len() <= MAX_ARTIFACTS, "An account file holds at most {MAX_ARTIFACTS} artifacts");
        ensure!(
            archive.memory.iter().all(|note| note.content.len() <= MAX_NOTE_BYTES),
            "A memory note in this file is too large"
        );
        let mut refs = std::collections::HashSet::new();
        ensure!(archive.bots.iter().all(|bot| refs.insert(bot.reference.as_str())), "The file names a bot twice");
        Ok(archive)
    }
}

/// The portable file this computer's account makes now (also what a cloud backup seals).
pub(crate) fn archive(hub: &Hub) -> Result<Value> {
    export::archive(hub)
}

/// The sections a request names; none named means all of them.
fn sections(b: &Value) -> Result<Vec<Section>> {
    match b.get("sections") {
        None | Some(Value::Null) => Ok(Section::ALL.to_vec()),
        Some(value) => {
            let named: Vec<Section> =
                serde_json::from_value(value.clone()).map_err(|_| anyhow::anyhow!("Unknown section to import"))?;
            // A client with every section switched off sends an empty list; it means the same as naming none.
            Ok(if named.is_empty() { Section::ALL.to_vec() } else { named })
        }
    }
}

fn resolution(b: &Value) -> Result<Resolution> {
    match b.get("resolution") {
        None | Some(Value::Null) => Ok(Resolution::default()),
        Some(value) => serde_json::from_value(value.clone()).map_err(|_| anyhow::anyhow!("Unknown conflict choice")),
    }
}

pub async fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Value> {
    match method {
        "exportAccount" => {
            let hub = hub.clone();
            tokio::task::spawn_blocking(move || export::archive(&hub)).await?
        }
        "previewAccountImport" => {
            let archive = Archive::parse(&b["archive"])?;
            let (sections, resolution) = (sections(b)?, resolution(b)?);
            let hub = hub.clone();
            tokio::task::spawn_blocking(move || {
                let here = plan::Here::read(&hub)?;
                Ok(plan::Plan::new(&archive, &here, &sections, resolution).preview(&archive))
            })
            .await?
        }
        "importAccount" => {
            let archive = Archive::parse(&b["archive"])?;
            let (sections, resolution) = (sections(b)?, resolution(b)?);
            let cwd = b["cwd"].as_str().unwrap_or_default().trim().to_owned();
            apply::run(hub, &archive, &sections, resolution, &cwd).await
        }
        other => bail!("unknown account method {other}"),
    }
}
