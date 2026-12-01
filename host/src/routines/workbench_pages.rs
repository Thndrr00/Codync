//! The routine tools pages after the planner: pipelines, the webhook inspector, templates and run
//! comparison (`workbench`).
use super::workbench::{action, agent_bots, bot_name, card, date, field};
use super::{Arc, Hub, LockExt, Result, Run, Value, compare, json, pipeline, templates, webhook_log};
use std::collections::HashMap;

/// How many calls the inspector shows.
const CALLS_SHOWN: usize = 20;
/// How much of a call's body its card shows.
const BODY_SHOWN: usize = 4_000;
/// How many runs the pickers list.
const RUNS_LISTED: usize = 40;

/// Every live routine's name by id, with its bot's name when it isn't `bot`'s.
fn routine_names(hub: &Hub, bot: &str) -> HashMap<String, String> {
    let routines: Vec<(String, String, String)> = hub
        .routines
        .state
        .locked()
        .routines
        .iter()
        .filter(|r| !r.deleted)
        .map(|r| (r.id.clone(), r.bot_id.clone(), r.name.clone()))
        .collect();
    routines
        .into_iter()
        .map(|(id, owner, name)| {
            let label = if owner.as_str() == bot { name } else { format!("{} \u{b7} {name}", bot_name(hub, &owner)) };
            (id, label)
        })
        .collect()
}

fn own_routines(hub: &Hub, bot: &str) -> Vec<(String, String, Vec<pipeline::Link>)> {
    hub.routines
        .state
        .locked()
        .routines
        .iter()
        .filter(|r| r.bot_id == bot && !r.deleted)
        .map(|r| (r.id.clone(), r.name.clone(), r.pipeline.clone()))
        .collect()
}

fn choice(value: &str, label: &str) -> Value {
    json!({"value": value, "label": label})
}

fn run_label(run: &Run, names: &HashMap<String, String>) -> String {
    let name = names.get(&run.routine_id).map_or("Removed routine", String::as_str);
    format!(
        "{} \u{b7} {name} \u{b7} {}",
        date(Some(run.started_at.unwrap_or(run.created_at))),
        compare::status_text(run.status)
    )
}

pub(super) fn pipelines(hub: &Arc<Hub>, bot: &str) -> Result<Vec<Value>> {
    let own = own_routines(hub, bot);
    if own.is_empty() {
        return Ok(vec![card(
            "Pipelines",
            "This bot has no routines yet. Set one up, then link it to the routine that should run after it.",
            vec![],
        )]);
    }
    let names = routine_names(hub, bot);
    let mut cards = Vec::new();
    for (id, name, links) in &own {
        if links.is_empty() {
            continue;
        }
        let detail = links
            .iter()
            .map(|l| l.describe(names.get(&l.routine_id).map_or("a removed routine", String::as_str)))
            .collect::<Vec<_>>()
            .join("\n");
        let actions = links
            .iter()
            .map(|l| {
                let target = names.get(&l.routine_id).map_or("removed routine", String::as_str);
                action(
                    &format!("Remove link to {target}"),
                    "disconnect",
                    json!({"from": id, "to": l.routine_id}),
                    vec![],
                )
            })
            .collect();
        cards.push(card(&format!("Pipeline: {name}"), &detail, actions));
    }
    if cards.is_empty() {
        cards.push(card(
            "Pipelines",
            "No routines are linked yet. Link one below: when it ends, the next starts with its reply and artifacts.",
            vec![],
        ));
    }
    let from = own.iter().map(|(id, name, _)| choice(id, name)).collect::<Vec<_>>();
    let mut to: Vec<_> = names.iter().map(|(id, name)| (name.clone(), id.clone())).collect();
    to.sort();
    let to = to.into_iter().map(|(name, id)| choice(&id, &name)).collect();
    let when = pipeline::Condition::ALL.iter().map(|c| choice(c.id(), c.label())).collect();
    let retries = (0..=pipeline::MAX_RETRIES).map(|n| choice(&n.to_string(), &n.to_string())).collect();
    cards.push(card(
        "Link two routines",
        "When a run of the first ends and the condition holds, the second runs with its reply and artifacts as trigger data. A failed step is retried up to the number of retries before its own links run; a step that doesn't run skips everything after it. Loops are refused.",
        vec![action(
            "Link routines",
            "connect",
            json!({}),
            vec![
                field("from", "First routine", "", from),
                field("to", "Then run", "", to),
                field("when", "Condition", "succeeded", when),
                field("text", "Reply contains (for that condition)", "", vec![]),
                field("retries", "Retries", "0", retries),
            ],
        )],
    ));
    let runs = hub.routines.pipeline_runs(bot, RUNS_LISTED);
    if runs.is_empty() {
        cards.push(card("Pipeline runs", "No pipeline has run yet.", vec![]));
        return Ok(cards);
    }
    let detail = runs
        .iter()
        .map(|r| {
            let from =
                r.pipeline.as_ref().and_then(|o| names.get(&o.routine_id)).map_or("a removed routine", String::as_str);
            let extra = r.detail.as_deref().map(|d| format!(" \u{2014} {d}")).unwrap_or_default();
            format!("{} (after {from}){extra}", run_label(r, &names))
        })
        .collect::<Vec<_>>()
        .join("\n");
    let active = hub
        .routines
        .active_runs(bot, RUNS_LISTED)
        .into_iter()
        .filter(|r| r.pipeline.is_some() || own.iter().any(|(id, _, links)| id == &r.routine_id && !links.is_empty()))
        .collect::<Vec<_>>();
    let cancellable = {
        let mut choices = vec![choice("", "Choose a run")];
        choices.extend(active.iter().map(|r| choice(&r.id, &run_label(r, &names))));
        choices
    };
    let actions = if active.is_empty() {
        vec![]
    } else {
        vec![action("Cancel pipeline", "cancelPipeline", json!({}), vec![field("runId", "From run", "", cancellable)])]
    };
    cards.push(card("Pipeline runs", &detail, actions));
    Ok(cards)
}

pub(super) fn webhooks(hub: &Arc<Hub>, bot: &str) -> Vec<Value> {
    let calls = webhook_log::recent(hub, bot, CALLS_SHOWN);
    if calls.is_empty() {
        return vec![card(
            "Webhook inspector",
            "No webhook calls yet. Calls to this bot's routine webhooks appear here with their headers, body, response and duration.",
            vec![],
        )];
    }
    let names = routine_names(hub, bot);
    calls
        .iter()
        .map(|c| {
            let name = names.get(&c.routine_id).map_or("Removed routine", String::as_str);
            let source = match c.source {
                webhook_log::Source::Delivery => "Delivery",
                webhook_log::Source::Replay => "Replay",
            };
            let headers = c.headers.iter().map(|(k, v)| format!("  {k}: {v}")).collect::<Vec<_>>().join("\n");
            let response = serde_json::to_string_pretty(&c.response).unwrap_or_default();
            let detail = format!(
                "{source} \u{b7} {} ms \u{b7} delivery id {}\nHeaders:\n{headers}\nBody:\n{}\nResponse:\n{}",
                c.duration_ms,
                c.delivery_id.as_deref().unwrap_or("none"),
                compare::bounded(&c.body, BODY_SHOWN),
                compare::bounded(&response, BODY_SHOWN),
            );
            // A call whose routine moved to another bot can't be replayed from here (and the host
            // would refuse it), so its card offers no replay.
            let actions = if c.truncated || !hub.routines.owns(bot, &c.routine_id) {
                vec![]
            } else {
                vec![
                    action("Replay with the same key", "replay", json!({"callId": c.id, "sameKey": "true"}), vec![]),
                    action("Replay with a new key", "replay", json!({"callId": c.id, "sameKey": "false"}), vec![]),
                ]
            };
            card(&format!("{} \u{b7} {name} \u{b7} {}", date(Some(c.at)), c.outcome), &detail, actions)
        })
        .collect()
}

pub(super) fn templates(hub: &Arc<Hub>, bot: &str, values: &Value) -> Result<Vec<Value>> {
    let mut bots = agent_bots(hub)?;
    // This bot first: the pickers default to their first choice.
    bots.sort_by_key(|(id, _)| id.as_str() != bot);
    let bots: Vec<Value> = bots.iter().map(|(id, name)| choice(id, name)).collect();
    let mut cards = Vec::new();
    if let Some(id) = values["template"].as_str()
        && values["preview"] == true
    {
        let template = templates::find(id)?;
        let filled = templates::fill(
            template,
            values["time"].as_str().unwrap_or(template.default_time),
            values["folder"].as_str().unwrap_or_default(),
            values["model"].as_str().unwrap_or_default(),
        )?;
        let runs = templates::next_runs(&filled.trigger, 3)?
            .into_iter()
            .map(|at| date(Some(at)))
            .collect::<Vec<_>>()
            .join("\n");
        cards.push(card(
            &format!("Preview: {}", template.name),
            &format!("Next runs:\n{runs}\n\nInstruction:\n{}", filled.body["instruction"].as_str().unwrap_or_default()),
            vec![],
        ));
    }
    for t in templates::TEMPLATES {
        // The template just previewed keeps what was typed for it.
        let typed = |key: &str, default: &'static str| -> String {
            if values["template"] == t.id {
                values[key].as_str().unwrap_or(default).to_owned()
            } else {
                default.to_owned()
            }
        };
        let fields = vec![
            field("time", "Time (HH:MM)", &typed("time", t.default_time), vec![]),
            field("targetBotId", "Bot", &typed("targetBotId", ""), bots.clone()),
            field("folder", "Folder (full path)", &typed("folder", ""), vec![]),
            field("model", "Model (empty for the bot's)", &typed("model", ""), vec![]),
        ];
        cards.push(card(
            t.name,
            t.summary,
            vec![
                action(
                    "Preview next runs",
                    "previewTemplate",
                    json!({"template": t.id, "preview": true}),
                    fields.clone(),
                ),
                action("Install", "installTemplate", json!({"template": t.id}), fields),
            ],
        ));
    }
    Ok(cards)
}

pub(super) fn compare(hub: &Arc<Hub>, bot: &str, values: &Value) -> Vec<Value> {
    let runs = hub.routines.comparable_runs(bot, RUNS_LISTED);
    if runs.len() < 2 {
        return vec![card(
            "Compare runs",
            "Two finished runs are needed to compare. They appear here as routines run.",
            vec![],
        )];
    }
    let names = routine_names(hub, bot);
    let list: Vec<Value> = runs.iter().map(|r| choice(&r.id, &run_label(r, &names))).collect();
    let (first, second) = (values["runA"].as_str(), values["runB"].as_str());
    let mut cards = vec![card(
        "Compare runs",
        "Choose two runs: their output, artifacts, duration, tokens and cost side by side, with what changed.",
        vec![action(
            "Compare",
            "compare",
            json!({}),
            vec![
                field("runA", "First run", first.unwrap_or(runs[1].id.as_str()), list.clone()),
                field("runB", "Second run", second.unwrap_or(runs[0].id.as_str()), list),
            ],
        )],
    )];
    let (Some(a), Some(b)) =
        (first.and_then(|id| hub.routines.find_run(bot, id)), second.and_then(|id| hub.routines.find_run(bot, id)))
    else {
        return cards;
    };
    let pair = json!({"runA": a.id.clone(), "runB": b.id.clone()});
    let restore = |run: &Run, label: &str| {
        let mut values = pair.clone();
        values["runId"] = run.id.clone().into();
        action(label, "restoreOutput", values, vec![])
    };
    let mut restores = Vec::new();
    if a.output.is_some() {
        restores.push(restore(&a, "Restore the first run's output"));
    }
    if b.output.is_some() {
        restores.push(restore(&b, "Restore the second run's output"));
    }
    let mut side = card("Side by side", "", restores);
    side["columns"] = json!([
        {"title": format!("First \u{b7} {}", run_label(&a, &names)), "detail": compare::describe(&a)},
        {"title": format!("Second \u{b7} {}", run_label(&b, &names)), "detail": compare::describe(&b)},
    ]);
    let mut changed = card("What changed", &compare::changes(&a, &b), vec![]);
    // Lines marked + and − are the reply's changes: clients tint them.
    changed["diff"] = true.into();
    cards.push(changed);
    cards.push(side);
    cards
}

impl super::Routines {
    /// `bot`'s runs that are queued or running: what a pipeline cancel can start from.
    pub fn active_runs(&self, bot: &str, limit: usize) -> Vec<Run> {
        self.state
            .locked()
            .runs
            .iter()
            .rev()
            .filter(|r| r.bot_id == bot && r.status.active())
            .take(limit)
            .cloned()
            .collect()
    }
}
