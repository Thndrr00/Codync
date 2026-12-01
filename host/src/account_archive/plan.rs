//! What importing a file would do here, item by item. The same plan backs the preview and the import, so what
//! the person approved is what happens.

use super::{Archive, ArchivedNote, Resolution, Section};
use crate::chat::artifacts;
use crate::hub::Hub;
use crate::store::BotKind;
use anyhow::Result;
use codync_mem::files::{self as mf, MAIN};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

/// What this computer already holds that a file can collide with.
#[derive(Default)]
pub(super) struct Here {
    /// Agent bots: id and name.
    pub bots: Vec<(String, String)>,
    /// Routine names by bot id, lowercased.
    pub routines: HashMap<String, HashSet<String>>,
    /// The hash of each memory note by layer (`None`: shared) and name.
    pub notes: HashMap<(Option<String>, String), String>,
    /// Published artifacts as (bot id, artifact id).
    pub artifacts: HashSet<(String, String)>,
    /// Keys with a daily token limit (`*` for all bots).
    pub budgets: HashSet<String>,
}

impl Here {
    pub fn read(hub: &Hub) -> Result<Self> {
        let mut here = Self::default();
        for row in hub.store.bots()?.into_iter().filter(|r| !r.deleted && r.config.kind == BotKind::Agent) {
            let id = row.config.id.clone();
            let listed = hub.routines.list(&id, |_| false);
            let names = listed["routines"].as_array().into_iter().flatten();
            here.routines.insert(id.clone(), names.filter_map(|r| r["name"].as_str()).map(str::to_lowercase).collect());
            for artifact in artifacts::list(&hub.store, &id).into_iter().filter(artifacts::Artifact::is_public) {
                here.artifacts.insert((id.clone(), artifact.id));
            }
            here.read_layer(hub, Some(&id))?;
            here.bots.push((id, row.config.name));
        }
        here.read_layer(hub, None)?;
        let status = hub.budget.status(crate::store::now_ms());
        here.budgets = status["budgets"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|b| b["botId"].as_str())
            .map(str::to_owned)
            .collect();
        Ok(here)
    }

    fn read_layer(&mut self, hub: &Hub, layer: Option<&str>) -> Result<()> {
        for file in hub.store.memory_read(|c| mf::layer(c, layer))?.into_iter().filter(|f| !f.deleted) {
            self.notes.insert((layer.map(str::to_owned), file.name), file.hash);
        }
        Ok(())
    }

    fn bot_named(&self, name: &str) -> Option<&str> {
        let wanted = name.trim().to_lowercase();
        self.bots.iter().find(|(_, n)| n.trim().to_lowercase() == wanted).map(|(id, _)| id.as_str())
    }
}

/// Where an archived bot's things go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Target {
    /// A bot already here.
    Existing(String),
    /// A bot the import makes, with this name.
    Create(String),
    /// Neither: the bot isn't here and bots aren't imported.
    Missing,
}

/// How an item compares with what is here.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(super) enum Status {
    New,
    Same,
    Conflict,
    Unavailable,
}

/// What the import does with an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Add,
    /// Adds it under this name, beside what is here.
    AddAs(String),
    /// Adds the lines of `MEMORY.md` it lacks.
    Merge,
    Skip,
}

#[derive(Clone, Debug)]
pub(super) struct Item {
    pub section: Section,
    /// Its position in its list in the file.
    pub index: usize,
    pub title: String,
    pub status: Status,
    pub outcome: Outcome,
    pub detail: &'static str,
}

pub(super) struct Plan {
    /// Each archived bot's target, by `ref`.
    pub targets: HashMap<String, Target>,
    pub items: Vec<Item>,
}

/// A row of the plan before it is placed: how it compares, what the import does, and why.
type Verdict = (Status, Outcome, &'static str);

const MISSING_BOT: Verdict = (Status::Unavailable, Outcome::Skip, "Its bot isn't on this computer");

impl Plan {
    pub fn new(archive: &Archive, here: &Here, sections: &[Section], resolution: Resolution) -> Self {
        let mut plan = Self { targets: HashMap::new(), items: Vec::new() };
        plan.bots(archive, here, sections.contains(&Section::Bots), resolution);
        let names: HashMap<&str, &str> = archive.bots.iter().map(|b| (b.reference.as_str(), b.name())).collect();
        let title = |reference: &str| names.get(reference).copied().unwrap_or("Unknown bot").to_owned();
        if sections.contains(&Section::Routines) {
            for (index, routine) in archive.routines.iter().enumerate() {
                let verdict = plan.routine(here, &routine.bot, &routine.name, resolution);
                plan.push(Section::Routines, index, format!("{} · {}", title(&routine.bot), routine.name), verdict);
            }
        }
        if sections.contains(&Section::Memory) {
            for (index, note) in archive.memory.iter().enumerate() {
                let owner =
                    note.bot.as_deref().map_or_else(|| "Shared memory".to_owned(), |reference| title(reference));
                let verdict = plan.note(here, note, resolution);
                plan.push(Section::Memory, index, format!("{owner} · {}", note.name), verdict);
            }
        }
        if sections.contains(&Section::Artifacts) {
            for (index, artifact) in archive.artifacts.iter().enumerate() {
                let here_too = match plan.target(&artifact.bot) {
                    Target::Existing(id) => here.artifacts.contains(&(id, artifact.id.clone())),
                    _ => false,
                };
                let verdict = match (here_too, artifact.collections.is_empty()) {
                    (false, _) => {
                        (Status::Unavailable, Outcome::Skip, "Its contents stay on the computer that exported it")
                    }
                    (true, true) => (Status::Same, Outcome::Skip, "Already here"),
                    (true, false) => (Status::Same, Outcome::Add, "Puts it back in its collections"),
                };
                plan.push(Section::Artifacts, index, artifact.title.clone(), verdict);
            }
        }
        if sections.contains(&Section::Settings) {
            for (index, budget) in archive.settings.token_budgets.iter().enumerate() {
                let owner = if budget.bot == "*" { "All bots".to_owned() } else { title(&budget.bot) };
                let verdict = plan.budget(here, &budget.bot);
                plan.push(Section::Settings, index, format!("Daily token limit · {owner}"), verdict);
            }
        }
        plan
    }

    /// Picks each archived bot's target and, when bots are imported, its row.
    fn bots(&mut self, archive: &Archive, here: &Here, import: bool, resolution: Resolution) {
        let mut taken: HashSet<String> = here.bots.iter().map(|(_, n)| n.trim().to_lowercase()).collect();
        for (index, bot) in archive.bots.iter().enumerate() {
            let name = bot.name();
            let (target, verdict) = match (here.bot_named(name), import) {
                (Some(id), false) => {
                    (Target::Existing(id.into()), (Status::Same, Outcome::Skip, "Uses the bot already here"))
                }
                (None, false) => (Target::Missing, (Status::Unavailable, Outcome::Skip, "Bots aren't imported")),
                (None, true) if !taken.contains(&name.trim().to_lowercase()) => {
                    taken.insert(name.trim().to_lowercase());
                    (Target::Create(name.into()), (Status::New, Outcome::Add, "Adds this bot"))
                }
                // A second bot of the same name in the file.
                (None, true) => {
                    let renamed = unique(name, &mut taken);
                    (Target::Create(renamed.clone()), (Status::New, Outcome::AddAs(renamed), "Adds this bot, renamed"))
                }
                (Some(id), true) if resolution == Resolution::Skip => (
                    Target::Existing(id.into()),
                    (Status::Conflict, Outcome::Skip, "Uses the bot already here with this name"),
                ),
                (Some(_), true) => {
                    let renamed = unique(name, &mut taken);
                    let verdict =
                        (Status::Conflict, Outcome::AddAs(renamed.clone()), "Adds it beside the bot here, renamed");
                    (Target::Create(renamed), verdict)
                }
            };
            self.targets.insert(bot.reference.clone(), target);
            if import {
                self.push(Section::Bots, index, name.into(), verdict);
            }
        }
    }

    fn routine(&self, here: &Here, bot: &str, name: &str, resolution: Resolution) -> Verdict {
        match self.target(bot) {
            Target::Missing => MISSING_BOT,
            Target::Create(_) => (Status::New, Outcome::Add, "Adds it, turned off"),
            Target::Existing(id) => {
                let mut names = here.routines.get(&id).cloned().unwrap_or_default();
                if !names.contains(&name.to_lowercase()) {
                    (Status::New, Outcome::Add, "Adds it, turned off")
                } else if resolution == Resolution::Skip {
                    (Status::Conflict, Outcome::Skip, "Keeps the routine already here")
                } else {
                    let renamed = unique(name, &mut names);
                    (Status::Conflict, Outcome::AddAs(renamed), "Adds it beside the one here, renamed and turned off")
                }
            }
        }
    }

    fn note(&self, here: &Here, note: &ArchivedNote, resolution: Resolution) -> Verdict {
        // The layer the note lands in when it may already exist here; `None` for a bot the import makes.
        let layer = match note.bot.as_deref().map(|r| self.target(r)) {
            None => Some(None),
            Some(Target::Existing(id)) => Some(Some(id)),
            Some(Target::Create(_)) => None,
            Some(Target::Missing) => return MISSING_BOT,
        };
        if !mf::valid_name(&note.name) {
            return (Status::Unavailable, Outcome::Skip, "Its name isn't a valid memory note");
        }
        match layer.and_then(|layer| here.notes.get(&(layer, note.name.clone()))) {
            None => (Status::New, Outcome::Add, "Adds this note"),
            Some(hash) if hash == &mf::hash(&note.content) => (Status::Same, Outcome::Skip, "Already here"),
            Some(_) if resolution == Resolution::Skip => {
                (Status::Conflict, Outcome::Skip, "Keeps the note already here")
            }
            Some(_) if note.name == MAIN => (Status::Conflict, Outcome::Merge, "Adds the facts the note here lacks"),
            Some(_) => match renamed_note(&note.name) {
                Some(name) => (Status::Conflict, Outcome::AddAs(name), "Adds it beside the note here, renamed"),
                None => (Status::Conflict, Outcome::Skip, "Keeps the note already here"),
            },
        }
    }

    fn budget(&self, here: &Here, bot: &str) -> Verdict {
        let key = if bot == "*" {
            Some("*".to_owned())
        } else {
            match self.target(bot) {
                Target::Existing(id) => Some(id),
                Target::Create(_) => None,
                Target::Missing => return MISSING_BOT,
            }
        };
        if key.is_some_and(|key| here.budgets.contains(&key)) {
            (Status::Conflict, Outcome::Skip, "Keeps the limit already set here")
        } else {
            (Status::New, Outcome::Add, "Sets this limit")
        }
    }

    pub fn target(&self, reference: &str) -> Target {
        self.targets.get(reference).cloned().unwrap_or(Target::Missing)
    }

    fn push(&mut self, section: Section, index: usize, title: String, (status, outcome, detail): Verdict) {
        self.items.push(Item { section, index, title, status, outcome, detail });
    }

    /// `previewAccountImport`'s answer: per section, its counts and items.
    pub fn preview(&self, archive: &Archive) -> Value {
        let sections: Vec<Value> = Section::ALL
            .iter()
            .filter(|section| self.items.iter().any(|item| item.section == **section))
            .map(|section| {
                let items: Vec<&Item> = self.items.iter().filter(|item| item.section == *section).collect();
                let count = |status: Status| items.iter().filter(|item| item.status == status).count();
                json!({
                    "section": section,
                    "new": count(Status::New), "same": count(Status::Same),
                    "conflicts": count(Status::Conflict), "unavailable": count(Status::Unavailable),
                    "imported": items.iter().filter(|item| item.outcome != Outcome::Skip).count(),
                    "items": items.iter().map(|item| json!({"title": item.title, "status": item.status, "detail": item.detail})).collect::<Vec<_>>(),
                })
            })
            .collect();
        json!({
            "exportedAt": archive.exported_at,
            "sections": sections,
            "notice": "Memory notes become part of your bots' context and routines start turned off. Import only files you made or trust.",
        })
    }
}

/// `name (imported)`, or `name (imported 2)` and on, that no name in `taken` holds; the one picked is added to it.
fn unique(name: &str, taken: &mut HashSet<String>) -> String {
    let base = format!("{} (imported)", name.trim());
    let mut candidate = base.clone();
    let mut n = 2;
    while taken.contains(&candidate.to_lowercase()) {
        candidate = format!("{} (imported {n})", name.trim());
        n += 1;
    }
    taken.insert(candidate.to_lowercase());
    candidate
}

/// `people.md` → `people-imported.md`, when the result is still a valid note name.
pub(super) fn renamed_note(name: &str) -> Option<String> {
    let stem = name.strip_suffix(".md")?;
    let renamed = format!("{stem}-imported.md");
    mf::valid_name(&renamed).then_some(renamed)
}
