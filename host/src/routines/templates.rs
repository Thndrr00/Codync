//! Routine templates: ready recipes with parameters (the time, the bot, the folder, the model).
//! A template previews its next runs before it is installed, and installs as an ordinary routine
//! through `save`, so the editor, the calendar and the planner see it like any other.
use super::{Hub, LockExt, Routines, Trigger, Value, json, local_zone, now_ms};
use anyhow::{Context, Result, ensure};

pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    /// What it does, shown on its card.
    pub summary: &'static str,
    /// The group the templates page lists it under (`Category::ALL`).
    pub category: Category,
    /// The cron days field: `*` every day, `1-5` weekdays, `1` Mondays…
    pub days: &'static str,
    /// `{folder}` is replaced with the folder parameter.
    pub instruction: &'static str,
    pub default_time: &'static str,
}

/// The groups the templates page sorts its recipes into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Overview,
    Quality,
    Maintenance,
}

impl Category {
    pub const ALL: [Self; 3] = [Self::Overview, Self::Quality, Self::Maintenance];

    pub fn id(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Quality => "quality",
            Self::Maintenance => "maintenance",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Status and summaries",
            Self::Quality => "Tests and dependencies",
            Self::Maintenance => "Tidying up",
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.id() == id)
    }
}

pub const TEMPLATES: &[Template] = &[
    Template {
        id: "morningBrief",
        name: "Morning brief",
        summary: "Every day: what changed in the folder since yesterday, and what is left to do.",
        category: Category::Overview,
        days: "*",
        instruction: "Review {folder}: the commits and changed files since yesterday and the open TODO notes. Send a short brief: what changed, what is unfinished, what needs me. Change nothing.",
        default_time: "08:30",
    },
    Template {
        id: "testWatch",
        name: "Test watch",
        summary: "Weekdays: run the project's tests and report only what fails.",
        category: Category::Quality,
        days: "1-5",
        instruction: "In {folder}, run the project's test suite with its usual command. If everything passes, return exactly (pass). Otherwise list each failing test with the likely cause. Do not change any file.",
        default_time: "12:00",
    },
    Template {
        id: "dependencyCheck",
        name: "Dependency check",
        summary: "Mondays: outdated and vulnerable dependencies, with the upgrade each needs.",
        category: Category::Quality,
        days: "1",
        instruction: "In {folder}, list the outdated dependencies and any known vulnerabilities, using the package manager's own commands. Group them by risk and say which upgrades are safe. Do not upgrade anything.",
        default_time: "09:00",
    },
    Template {
        id: "weeklySummary",
        name: "Weekly summary",
        summary: "Fridays: a summary of the week's work in the folder.",
        category: Category::Overview,
        days: "5",
        instruction: "Summarize this week's work in {folder}: the commits, the files that changed most, and what is still in progress. Keep it to one screen.",
        default_time: "17:00",
    },
    Template {
        id: "cleanupReport",
        name: "Cleanup report",
        summary: "Sundays: the largest and oldest temporary files in the folder, without deleting them.",
        category: Category::Maintenance,
        days: "0",
        instruction: "In {folder}, find build outputs, caches and temporary files that take the most space or haven't changed in 30 days. Report them with their sizes. Delete nothing.",
        default_time: "10:00",
    },
];

/// The templates that match `query` (name, summary or id, any case) and `category` when one is
/// chosen. An empty query lists all of a category.
pub fn matching(query: &str, category: Option<Category>) -> Vec<&'static Template> {
    let query = query.trim().to_lowercase();
    TEMPLATES
        .iter()
        .filter(|t| category.is_none_or(|c| t.category == c))
        .filter(|t| {
            query.is_empty()
                || t.name.to_lowercase().contains(&query)
                || t.summary.to_lowercase().contains(&query)
                || t.id.to_lowercase().contains(&query)
        })
        .collect()
}

/// A template filled in: what `save` takes.
pub struct Filled {
    pub body: Value,
    pub trigger: Trigger,
}

/// `HH:MM` as (hour, minute).
fn time(value: &str) -> Result<(u32, u32)> {
    let (h, m) = value.trim().split_once(':').context("use the time as HH:MM, such as 08:30")?;
    let (h, m) = (h.parse::<u32>().ok(), m.parse::<u32>().ok());
    match (h, m) {
        (Some(h), Some(m)) if h < 24 && m < 60 => Ok((h, m)),
        _ => anyhow::bail!("use the time as HH:MM, such as 08:30"),
    }
}

pub fn find(id: &str) -> Result<&'static Template> {
    TEMPLATES.iter().find(|t| t.id == id).context("template not found")
}

/// The template with its parameters: a time, an absolute folder, and a model or none for the bot's.
pub fn fill(template: &Template, at: &str, folder: &str, model: &str) -> Result<Filled> {
    let (hour, minute) = time(at)?;
    let folder = folder.trim();
    ensure!(
        !folder.is_empty() && folder.len() <= 500 && std::path::Path::new(folder).is_absolute(),
        "choose the folder as a full path"
    );
    let model = model.trim();
    ensure!(model.len() <= 200, "the model name is too long");
    let trigger =
        Trigger::Cron { expression: format!("{minute} {hour} * * {}", template.days), time_zone: local_zone() };
    trigger.validate(now_ms())?;
    let body = json!({
        "name": template.name,
        "instruction": template.instruction.replace("{folder}", folder),
        "triggers": [trigger.clone()],
        "model": if model.is_empty() { Value::Null } else { model.into() },
    });
    Ok(Filled { body, trigger })
}

/// The next `count` times the filled template would run.
pub fn next_runs(trigger: &Trigger, count: usize) -> Result<Vec<i64>> {
    let mut out = Vec::new();
    let mut after = now_ms();
    while out.len() < count {
        let Some(at) = trigger.next(after)? else { break };
        out.push(at);
        after = at;
    }
    Ok(out)
}

impl Routines {
    /// The model routine run `run_id`'s routine runs on, when it names one.
    pub fn model_for_run(&self, run_id: &str) -> Option<String> {
        let s = self.state.locked();
        let run = s.runs.iter().find(|r| r.id == run_id)?;
        s.routines.iter().find(|r| r.id == run.routine_id)?.model.clone()
    }

    /// Installs a filled template into `bot` as a new routine.
    pub(super) fn install_template(&self, hub: &Hub, bot: &str, filled: &Filled) -> Result<Value> {
        self.save(hub, bot, &filled.body)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;
    use crate::store::Store;

    #[test]
    fn a_filled_template_is_a_cron_routine_in_the_folder() {
        let t = find("testWatch").unwrap();
        let folder = if cfg!(windows) { "C:\\work\\app" } else { "/work/app" };
        let filled = fill(t, "07:05", folder, " sonnet ").unwrap();
        let Trigger::Cron { expression, .. } = &filled.trigger else { panic!("a cron trigger") };
        assert_eq!(expression, "5 7 * * 1-5");
        assert!(filled.body["instruction"].as_str().unwrap().contains(folder));
        assert_eq!(filled.body["model"], "sonnet");
        assert_eq!(fill(t, "07:05", folder, "").unwrap().body["model"], Value::Null);
        assert_eq!(next_runs(&filled.trigger, 3).unwrap().len(), 3);
    }

    #[test]
    fn bad_parameters_are_refused_in_a_sentence() {
        let t = find("morningBrief").unwrap();
        assert!(fill(t, "25:00", "/x", "").is_err());
        assert!(fill(t, "8h", "/x", "").is_err());
        assert!(fill(t, "08:00", "relative/path", "").is_err());
        assert!(find("nope").is_err());
    }

    #[test]
    fn every_template_has_a_valid_schedule_and_a_folder() {
        for t in TEMPLATES {
            assert!(t.instruction.contains("{folder}"), "{}", t.id);
            time(t.default_time).unwrap();
        }
    }

    #[test]
    fn templates_search_by_name_and_group_by_category() {
        // An empty query in one group lists only that group.
        let quality = matching("", Some(Category::Quality));
        assert_eq!(quality.iter().map(|t| t.id).collect::<Vec<_>>(), ["testWatch", "dependencyCheck"]);
        // A query matches the name, the summary or the id, any case, across groups.
        assert_eq!(matching("CLEANUP", None).iter().map(|t| t.id).collect::<Vec<_>>(), ["cleanupReport"]);
        assert_eq!(matching("week", None).iter().map(|t| t.id).collect::<Vec<_>>(), ["weeklySummary"]);
        assert_eq!(matching("tests", None).iter().map(|t| t.id).collect::<Vec<_>>(), ["testWatch"]);
        assert!(matching("nonsense", None).is_empty());
        assert!(Category::ALL.iter().all(|c| Category::parse(c.id()) == Some(*c)));
        assert_eq!(Category::parse("unknown"), None);
        // Every template belongs to one of the groups the page offers.
        assert!(TEMPLATES.iter().all(|t| Category::ALL.contains(&t.category)));
    }

    #[test]
    fn installing_a_template_saves_a_routine_its_bot_can_run() {
        let dir = std::env::temp_dir().join(format!("codync-template-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(std::path::Path::new(":memory:")).unwrap();
        let cfg: crate::store::BotConfig =
            serde_json::from_value(json!({"id": "bot", "name": "Mika", "cwd": dir.display().to_string()})).unwrap();
        store.save_bot(&cfg).unwrap();
        let hub = Hub::new(
            store,
            "template-test".into(),
            crate::remote::identity::Identity::load_or_create(&dir).unwrap(),
            "t".into(),
            0,
        );
        let folder = dir.display().to_string();
        let filled = fill(find("morningBrief").unwrap(), "08:30", &folder, "").unwrap();
        let saved = hub.routines.install_template(&hub, "bot", &filled).unwrap();
        assert_eq!(saved["routine"]["name"], "Morning brief");
        assert_eq!(saved["routine"]["model"], Value::Null);
        assert!(saved["routine"]["instruction"].as_str().unwrap().contains(&folder));
        assert!(saved["routine"]["nextRunAt"].as_i64().is_some(), "the cron already has its next run");
        let listing = hub.routines.list("bot", |_| false);
        assert_eq!(listing["routines"].as_array().unwrap().len(), 1, "saved through the ordinary editor path");
        let _ = std::fs::remove_dir_all(dir);
    }
}
