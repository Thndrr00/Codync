//! `importAccount`: carries out the [`Plan`] the preview showed. One item that fails doesn't stop the rest: its
//! error is in the answer, beside how many items of each section were imported.

use super::plan::{Here, Item, Outcome, Plan, Target};
use super::{Archive, ArchivedNote, Resolution, Section};
use crate::chat::collections;
use crate::chat::memory::files::{self, Writer};
use crate::hub::Hub;
use anyhow::{Context, Result, ensure};
use codync_mem::files::{self as mf, Author, Cause};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;

pub(super) async fn run(
    hub: &Arc<Hub>,
    archive: &Archive,
    sections: &[Section],
    resolution: Resolution,
    cwd: &str,
) -> Result<Value> {
    let plan = {
        let (hub, archive, sections) = (hub.clone(), archive.clone(), sections.to_vec());
        tokio::task::spawn_blocking(move || -> Result<Plan> {
            Ok(Plan::new(&archive, &Here::read(&hub)?, &sections, resolution))
        })
        .await??
    };
    let creates = plan.targets.values().any(|target| matches!(target, Target::Create(_)));
    ensure!(!creates || !cwd.is_empty(), "Choose the folder the imported bots work in");
    let mut report = Report::default();
    // Bots first: the other sections go to the bots this makes.
    let mut ids: HashMap<String, String> = plan
        .targets
        .iter()
        .filter_map(|(reference, target)| match target {
            Target::Existing(id) => Some((reference.clone(), id.clone())),
            _ => None,
        })
        .collect();
    for item in plan.items.iter().filter(|item| item.section == Section::Bots) {
        let bot = &archive.bots[item.index];
        let Target::Create(name) = plan.target(&bot.reference) else {
            report.skipped(item);
            continue;
        };
        let mut bundle = bot.bundle.clone();
        bundle["bots"][0]["name"] = name.into();
        match create_bot(hub, &bundle, cwd).await {
            Ok(id) => {
                ids.insert(bot.reference.clone(), id);
                report.imported(item);
            }
            Err(error) => report.failed(item, &error),
        }
    }
    let hub = hub.clone();
    let archive = archive.clone();
    tokio::task::spawn_blocking(move || {
        for item in plan.items.iter().filter(|item| item.section != Section::Bots) {
            if item.outcome == Outcome::Skip {
                report.skipped(item);
                continue;
            }
            match apply_item(&hub, &archive, &ids, item) {
                Ok(()) => report.imported(item),
                Err(error) => report.failed(item, &error),
            }
        }
        report.into_value()
    })
    .await
    .map_err(Into::into)
}

/// Makes one bot from its one-bot bundle; answers its id.
async fn create_bot(hub: &Arc<Hub>, bundle: &Value, cwd: &str) -> Result<String> {
    let made = crate::bundle::import(hub, bundle, cwd).await?;
    made["bots"][0]["id"].as_str().map(str::to_owned).context("the new bot has no id")
}

fn apply_item(hub: &Arc<Hub>, archive: &Archive, ids: &HashMap<String, String>, item: &Item) -> Result<()> {
    let bot_id = |reference: &str| ids.get(reference).cloned().context("its bot wasn't imported");
    match item.section {
        Section::Bots => Ok(()),
        Section::Routines => {
            let routine = &archive.routines[item.index];
            let name = match &item.outcome {
                Outcome::AddAs(name) => name.clone(),
                _ => routine.name.clone(),
            };
            let mut body = json!({"name": name, "instruction": routine.instruction, "triggers": routine.triggers,
                "thread": routine.thread, "enabled": false});
            if let Some(seconds) = routine.timeout_seconds {
                body["timeoutSeconds"] = seconds.into();
            }
            hub.routines.save(hub, &bot_id(&routine.bot)?, &body).map(drop)
        }
        Section::Memory => {
            let note = &archive.memory[item.index];
            let layer = note.bot.as_deref().map(bot_id).transpose()?;
            write_note(hub, layer.as_deref(), note, &item.outcome)
        }
        Section::Artifacts => {
            let artifact = &archive.artifacts[item.index];
            let bot = bot_id(&artifact.bot)?;
            for name in &artifact.collections {
                let mut ids: Vec<String> = collections::list(&hub.store, &bot)
                    .into_iter()
                    .find(|c| &c.name == name)
                    .map(|c| c.artifact_ids)
                    .unwrap_or_default();
                if !ids.contains(&artifact.id) {
                    ids.push(artifact.id.clone());
                    collections::call(hub, "setCollection", &json!({"botId": bot, "name": name, "artifactIds": ids}))?;
                }
            }
            Ok(())
        }
        Section::Settings => {
            let budget = &archive.settings.token_budgets[item.index];
            let key = if budget.bot == "*" { "*".to_owned() } else { bot_id(&budget.bot)? };
            hub.budget.set_limit(&hub.store, &key, Some(budget.limit))
        }
    }
}

/// Writes one note as an imported change, only over the content the plan saw (`files::write` refuses otherwise).
fn write_note(hub: &Hub, layer: Option<&str>, note: &ArchivedNote, outcome: &Outcome) -> Result<()> {
    let writer = Writer { author: Author::Imported, bot: None, cause: Cause::Edit, message: None };
    let (name, content) = match outcome {
        Outcome::AddAs(name) => (name.as_str(), note.content.clone()),
        Outcome::Merge => {
            let here = files::read(layer, &note.name)?.unwrap_or_default();
            (note.name.as_str(), merged(&here, &note.content))
        }
        Outcome::Add | Outcome::Skip => (note.name.as_str(), note.content.clone()),
    };
    let expected = files::read(layer, name)?.map(|now| mf::hash(&now));
    files::write(hub, layer, name, Some(&content), expected.as_deref(), writer).map(drop)
}

/// `here` with the lines of `imported` it doesn't hold yet added at the end.
pub(super) fn merged(here: &str, imported: &str) -> String {
    let known: std::collections::HashSet<&str> = here.lines().map(str::trim).collect();
    let missing: Vec<&str> =
        imported.lines().filter(|line| !line.trim().is_empty() && !known.contains(line.trim())).collect();
    if missing.is_empty() {
        return here.to_owned();
    }
    let mut out = here.trim_end().to_owned();
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(&missing.join("\n"));
    out.push('\n');
    out
}

/// Counts per section and the items that failed.
#[derive(Default)]
struct Report {
    imported: HashMap<Section, usize>,
    skipped: HashMap<Section, usize>,
    failed: Vec<Value>,
}

impl Report {
    fn imported(&mut self, item: &Item) {
        *self.imported.entry(item.section).or_default() += 1;
    }
    fn skipped(&mut self, item: &Item) {
        *self.skipped.entry(item.section).or_default() += 1;
    }
    fn failed(&mut self, item: &Item, error: &anyhow::Error) {
        tracing::warn!(section = ?item.section, error = format!("{error:#}"), "an account import item failed");
        self.failed.push(json!({"section": item.section, "title": item.title, "error": format!("{error:#}")}));
    }
    fn into_value(self) -> Value {
        let sections: Vec<Value> = Section::ALL
            .iter()
            .map(|s| {
                json!({"section": s, "imported": self.imported.get(s).copied().unwrap_or(0),
                    "skipped": self.skipped.get(s).copied().unwrap_or(0)})
            })
            .collect();
        json!({"sections": sections, "failed": self.failed})
    }
}
