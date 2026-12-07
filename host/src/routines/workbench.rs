//! `routineWorkbench`: the routine tools page every client renders the same way. The host builds
//! cards (a title, a detail, optional side-by-side columns) with actions (a label and fields, each
//! free text or a choice); a client shows them and sends the action back with the values. Each
//! action carries the page's section, so the answer shows the same page again.
//!
//! Sections: the load planner, pipelines, the webhook inspector, templates and run comparison.
use super::workbench_pages as pages;
use super::*;
use anyhow::{Context, Result, ensure};

/// The pages, in the order the picker lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Planner,
    Pipelines,
    Webhooks,
    Templates,
    Compare,
}

impl Section {
    const ALL: [Self; 5] = [Self::Planner, Self::Pipelines, Self::Webhooks, Self::Templates, Self::Compare];

    pub fn id(self) -> &'static str {
        match self {
            Self::Planner => "planner",
            Self::Pipelines => "pipelines",
            Self::Webhooks => "webhooks",
            Self::Templates => "templates",
            Self::Compare => "compare",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Planner => "Load planner",
            Self::Pipelines => "Pipelines",
            Self::Webhooks => "Webhook inspector",
            Self::Templates => "Templates",
            Self::Compare => "Compare runs",
        }
    }

    fn parse(id: Option<&str>) -> Self {
        Self::ALL.into_iter().find(|s| Some(s.id()) == id).unwrap_or(Self::Planner)
    }
}

/// What an action did, said on top of the page it returns to.
pub(super) struct Said(Option<String>);

pub fn call(hub: &Arc<Hub>, body: &Value) -> Result<Value> {
    let bot = required(body, "botId")?;
    ensure!(hub.store.bot(bot)?.is_some_and(|b| !b.deleted && !b.config.is_group()), "agent bot not found");
    let mut values = body["values"].clone();
    let section = Section::parse(values["section"].as_str());
    let action = body["action"].as_str().unwrap_or("load");
    // An export asks the page to show the file it made: the format rides on as `export`. Only
    // the comparison section shows it, so the other pages keep their own state.
    if action == "exportRuns"
        && let Some(format) = values["format"].as_str()
        && section == Section::Compare
    {
        values["export"] = format.into();
    }
    // A restore asks before it acts: the page shows the confirmation on the same visit.
    if action == "restoreOutput" && values["confirm"].as_str() != Some("true") {
        values["restoreConfirm"] = values["runId"].clone();
    }
    let said = act(hub, bot, action, &values)?;
    page(hub, bot, section, &values, &said)
}

fn act(hub: &Arc<Hub>, bot: &str, action: &str, values: &Value) -> Result<Said> {
    let said = |text: String| -> Result<Said> { Ok(Said(Some(text))) };
    match action {
        "load" | "show" | "compare" | "exportRuns" | "previewTemplate" | "searchTemplates" => Ok(Said(None)),
        "applyPlan" => {
            let changes = &values["changes"];
            let replaced = planner::apply(hub, bot, changes)?;
            planner::remember(hub, bot, &replaced)?;
            said(format!(
                "Rescheduled {} routine{}. Undo is on the page until anything else edits them.",
                replaced.len(),
                if replaced.len() == 1 { "" } else { "s" }
            ))
        }
        "undoPlan" => {
            let names = hub.routines.undo_plan(hub, bot)?;
            said(format!(
                "Put {} routine{} back where they were.",
                names.len(),
                if names.len() == 1 { "" } else { "s" }
            ))
        }
        "moveRoutine" => {
            let id = required(values, "routineId")?;
            let updated_at = hub
                .routines
                .state
                .locked()
                .routines
                .iter()
                .find(|r| r.id == id && r.bot_id == bot && !r.deleted)
                .map(|r| r.updated_at)
                .context("routine not found")?;
            let changes =
                json!([{"routineId": id, "updatedAt": updated_at, "targetBotId": required(values, "targetBotId")?}]);
            let replaced = planner::apply(hub, bot, &changes)?;
            planner::remember(hub, bot, &replaced)?;
            said("Routine moved.".into())
        }
        "connect" => {
            let retries =
                values["retries"].as_str().unwrap_or("0").parse::<u32>().context("choose how many retries")?;
            let link = pipeline::Link {
                routine_id: required(values, "to")?.to_owned(),
                when: pipeline::Condition::parse(required(values, "when")?)?,
                text: values["text"].as_str().unwrap_or_default().to_owned(),
                retries,
            };
            hub.routines.connect(&hub.store, bot, required(values, "from")?, link)?;
            said("Routines linked.".into())
        }
        "disconnect" => {
            hub.routines.disconnect(&hub.store, bot, required(values, "from")?, required(values, "to")?)?;
            said("Link removed.".into())
        }
        "moveLinkUp" | "moveLinkDown" => {
            let up = action == "moveLinkUp";
            hub.routines.reorder_link(&hub.store, bot, required(values, "from")?, required(values, "to")?, up)?;
            said(if up { "Step moved earlier.".into() } else { "Step moved later.".into() })
        }
        "cancelPipeline" => {
            let count = hub.routines.cancel_pipeline(&hub.store, bot, required(values, "runId")?)?;
            said(format!(
                "Cancelled {count} queued steps. A step already running finishes; what follows it is skipped."
            ))
        }
        "replay" => {
            let same = values["sameKey"].as_str() == Some("true");
            let answer = hub.routines.replay(hub, bot, required(values, "callId")?, same)?;
            said(match answer["run"]["id"].as_str() {
                Some(_) if same => {
                    "Replayed with the same key; a delivery already handled returns its first run.".into()
                }
                Some(_) => "Replayed with a new key: a new run was queued.".into(),
                None => format!("Replayed: {}", serde_json::to_string(&answer).unwrap_or_default()),
            })
        }
        "installTemplate" => {
            let template = templates::find(required(values, "template")?)?;
            let filled = templates::fill(
                template,
                required(values, "time")?,
                values["folder"].as_str().unwrap_or_default(),
                values["model"].as_str().unwrap_or_default(),
            )?;
            let target = values["targetBotId"].as_str().filter(|b| !b.is_empty()).unwrap_or(bot);
            hub.routines.install_template(hub, target, &filled)?;
            said(format!("Installed {} on {}.", template.name, bot_name(hub, target)))
        }
        "restoreOutput" => {
            let run_id = required(values, "runId")?;
            // Restoring posts an older reply in the chat and re-sends it to the outputs; the page
            // asks before doing it, and only a second, explicit tap restores.
            if values["confirm"].as_str() != Some("true") {
                // Nothing happens yet: the page carries the confirmation card (`page`).
                let run = hub.routines.find_run(bot, run_id).context("run not found")?;
                ensure!(run.output.is_some(), "this run kept no output to restore");
                Ok(Said(None))
            } else {
                hub.routines.restore_output(hub, bot, run_id)?;
                said("Output restored in the chat and sent to the routine's outputs.".into())
            }
        }
        _ => bail!("unknown routine tools action"),
    }
}

fn page(hub: &Arc<Hub>, bot: &str, section: Section, values: &Value, said: &Said) -> Result<Value> {
    let mut cards = vec![picker(section)];
    if let Said(Some(text)) = said {
        cards.push(card("Done", text, vec![]));
    }
    // A restore asks first: its page carries the confirmation with the rest of it.
    if let (Section::Compare, Some(run_id)) = (section, values["restoreConfirm"].as_str()) {
        let mut asked = card(
            "Restore this run's output?",
            "It posts the reply in the routine's chat and sends it to the routine's outputs again. It does not rerun the task or rewrite history.",
            vec![action(
                "Restore the output",
                "restoreOutput",
                json!({"runId": run_id, "confirm": "true", "runA": values["runA"].clone(), "runB": values["runB"].clone()}),
                vec![],
            )],
        );
        // A confirmation the client shows as a dialog, if it has one.
        asked["warn"] = true.into();
        cards.push(asked);
    }
    match section {
        Section::Planner => cards.extend(planner_cards(hub, bot)?),
        Section::Pipelines => cards.extend(pages::pipelines(hub, bot)?),
        Section::Webhooks => cards.extend(pages::webhooks(hub, bot)),
        Section::Templates => cards.extend(pages::templates(hub, bot, values)?),
        Section::Compare => cards.extend(pages::compare(hub, bot, values)),
    }
    Ok(json!({"section": section.id(), "cards": in_section(cards, section)}))
}

fn picker(current: Section) -> Value {
    let options = Section::ALL.iter().map(|s| json!({"value": s.id(), "label": s.label()})).collect();
    let mut picker = card(
        "Routine tools",
        "Plan the load, link routines into pipelines, inspect webhook calls, install templates and compare runs.",
        vec![action("Show", "show", json!({}), vec![field("section", "Tool", current.id(), options)])],
    );
    // Choosing a tool opens it: there is nothing else to fill in.
    picker["actions"][0]["submitOnChange"] = true.into();
    picker
}

fn planner_cards(hub: &Arc<Hub>, bot: &str) -> Result<Vec<Value>> {
    let plan = planner::plan(hub, bot)?;
    let suggestions = plan["suggestions"].as_array().context("planner returned no suggestions")?;
    let mut cards = Vec::new();
    for suggestion in suggestions {
        cards.push(card(
            &format!("Plan: {}", suggestion["name"].as_str().unwrap_or("Routine")),
            &format!(
                "{}\nNext run: {} \u{2192} {}",
                suggestion["reason"].as_str().unwrap_or_default(),
                date(suggestion["from"].as_i64()),
                date(suggestion["to"].as_i64())
            ),
            vec![],
        ));
    }
    if suggestions.is_empty() {
        cards.push(card("Load planner", "No overlapping runs or near-capacity usage windows found in the next seven days. Duration estimates use recent runs, or five minutes when history is empty.", vec![]));
    } else {
        let mut detail =
            "Review the proposed next-run changes above. Later occurrences keep their saved schedule.".to_owned();
        if plan["truncated"] == true {
            detail.push_str(" This plan stops at the first 100 proposals; apply them, then plan again for the rest.");
        }
        cards.push(card(
            "Reschedule batch",
            &detail,
            vec![action("Apply all reschedules", "applyPlan", json!({"changes": suggestions}), vec![])],
        ));
        // What the batch changes, tinted like a run comparison, so applying is not a blind tap.
        let mut diff = card("What changes", &planner::batch_diff(suggestions), vec![]);
        diff["diff"] = true.into();
        cards.push(diff);
    }
    if planner::has_undo(hub, bot) {
        cards.push(card(
            "Undo",
            "Put every routine this batch rescheduled or moved back where it was, with its next run as it was. An edit made since then cancels the undo.",
            vec![action("Undo the reschedules", "undoPlan", json!({}), vec![])],
        ));
    }
    let listing = hub.routines.list(bot, |_| false);
    let routines = options(&listing["routines"], "id", "name");
    if routines.is_empty() {
        return Ok(cards);
    }
    // A destructive or moving action starts on a placeholder, not on whichever routine happens to be first.
    let mut routine_choices = vec![choice("", "Choose a routine")];
    routine_choices.extend(routines);
    let bots = agent_bots(hub)?
        .into_iter()
        .filter(|(id, _)| id != bot)
        .map(|(id, name)| json!({"value": id, "label": name}))
        .collect::<Vec<_>>();
    if !bots.is_empty() {
        let mut bot_choices = vec![choice("", "Choose a bot")];
        bot_choices.extend(bots);
        cards.push(card(
            "Move a routine",
            "Moves its ownership and future runs. Active runs and linked bot flows must finish or be disconnected first.",
            vec![action("Move routine", "moveRoutine", json!({}), vec![field("routineId", "Routine", "", routine_choices), field("targetBotId", "Destination bot", "", bot_choices)])],
        ));
    }
    Ok(cards)
}

/// The agent bots a routine can belong to, as (id, name).
pub(super) fn agent_bots(hub: &Hub) -> Result<Vec<(String, String)>> {
    Ok(hub
        .store
        .bots()?
        .into_iter()
        .filter(|b| !b.deleted && !b.config.hidden && !b.config.is_group() && !crate::external::is_external(&b.config))
        .map(|b| (b.config.id, b.config.name))
        .collect())
}

pub(super) fn bot_name(hub: &Hub, bot: &str) -> String {
    hub.store.bot(bot).ok().flatten().map_or_else(|| bot.to_owned(), |b| b.config.name)
}

pub(super) fn date(at: Option<i64>) -> String {
    at.and_then(chrono::DateTime::<chrono::Utc>::from_timestamp_millis)
        .map_or_else(|| "Not available".into(), |d| d.format("%Y-%m-%d %H:%M UTC").to_string())
}
pub(super) fn options(items: &Value, key: &str, label: &str) -> Vec<Value> {
    items.as_array().into_iter().flatten().map(|v| json!({"value": v[key], "label": v[label]})).collect()
}
pub(super) fn card(title: &str, detail: &str, actions: Vec<Value>) -> Value {
    json!({"title": title, "detail": detail, "actions": actions})
}
/// An action of `section`'s page; the section rides along so the answer shows the same page.
pub(super) fn action(label: &str, name: &str, values: Value, fields: Vec<Value>) -> Value {
    json!({"label": label, "name": name, "values": values, "fields": fields})
}
pub(super) fn field(key: &str, label: &str, value: &str, options: Vec<Value>) -> Value {
    json!({"key": key, "label": label, "value": value, "options": options})
}

/// Stamps every action of `cards` with `section`, keeping the values it has.
pub(super) fn in_section(mut cards: Vec<Value>, section: Section) -> Vec<Value> {
    for card in &mut cards {
        for action in card["actions"].as_array_mut().into_iter().flatten() {
            if let Some(values) = action["values"].as_object_mut() {
                values.entry("section").or_insert_with(|| section.id().into());
            }
        }
    }
    cards
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_keeps_its_page() {
        let cards =
            in_section(vec![card("t", "d", vec![action("a", "show", json!({"x": 1}), vec![])])], Section::Webhooks);
        assert_eq!(cards[0]["actions"][0]["values"], json!({"x": 1, "section": "webhooks"}));
        assert_eq!(Section::parse(Some("compare")), Section::Compare);
        assert_eq!(Section::parse(None), Section::Planner);
        assert_eq!(Section::parse(Some("unknown")), Section::Planner);
    }
}
