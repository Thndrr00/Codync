//! One bot's canvas as clients load it: its routines and those whose flow passes through it, the
//! links, where the nodes sit and the bots placed before any link reaches them.

use super::{document, folders, format, groups, nodes, output_template, pause, trigger_fields};
use crate::LockExt;
use crate::hub::{Hub, flows::flow_event};
use crate::routines::{Routine, Routines, Run, public};
use crate::store::{FlowPosition, FlowStep, StepStatus, Store, flow_steps, now_ms};
use anyhow::Result;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};

/// Runs shown per routine, newest first.
const RECENT_RUNS: usize = 10;
const UPCOMING_WINDOW_MS: i64 = 7 * 24 * 60 * 60 * 1000;
/// A routine every few seconds fires far more often than a canvas can show.
const UPCOMING_LIMIT: usize = 400;

/**
 * The saved document as the graph the canvas draws. A node keeps its kind, saved fields, size and
 * lock; its position comes from the runnable position table, not from untrusted document fields.
 * Links keep their typed port and branch. Unknown kinds arrive here already replaced by locked
 * placeholders (`format::project_unknown`), so a newer workflow stays readable as drawing only.
 */
pub fn workflow_graph(
    nodes: &BTreeMap<String, Value>,
    links: &BTreeMap<String, Value>,
    positions: &[FlowPosition],
    strokes: Vec<Value>,
) -> Value {
    let points = nodes
        .iter()
        .map(|(key, node)| {
            let at = positions.iter().find(|position| position.node_key == *key);
            json!({
                "id": key,
                "kind": node.get("kind").and_then(Value::as_str).unwrap_or("note"),
                "at": { "x": at.map(|position| position.x).unwrap_or(0.0), "y": at.map(|position| position.y).unwrap_or(0.0) },
                "size": serde_json::to_value(format::node_size(node)).unwrap_or(Value::Null),
                "locked": format::node_locked(node),
                "fields": node.get("fields").cloned().unwrap_or_else(|| node.clone()),
            })
        })
        .collect::<Vec<_>>();
    let edges = links
        .iter()
        .filter_map(|(key, link)| {
            let from = link.get("from")?.as_str()?;
            let to = link.get("to")?.as_str()?;
            Some(json!({
                "id": key,
                "from": from,
                "to": to,
                "type": link.get("type").and_then(Value::as_str).unwrap_or("text"),
                "branch": link.get("branch").cloned().unwrap_or(Value::Null),
            }))
        })
        .collect::<Vec<_>>();
    json!({ "nodes": points, "edges": edges, "strokes": strokes })
}

/// OpenBot 0.85.0: the time a running step started, read from the saved row (it is stamped when the
/// step leaves `queued`), so a client that leaves the canvas and opens it again counts from that
/// moment instead of from zero. A step that is not running has no start time.
pub fn step_started_at(step: &FlowStep) -> Option<i64> {
    (step.status == StepStatus::Running).then_some(step.updated_at)
}

/// A step as a client reads it, with `startedAt` beside the saved times.
pub fn step_json(step: &FlowStep) -> Value {
    let mut value = serde_json::to_value(step).unwrap_or(Value::Null);
    if let (Some(at), Some(object)) = (step_started_at(step), value.as_object_mut()) {
        object.insert("startedAt".to_owned(), json!(at));
    }
    value
}

impl Routines {
    fn flow_routine(&self, hub: &Hub, store: &Store, r: &Routine, now: i64) -> Result<Value> {
        let runs: Vec<Run> = self
            .state
            .locked()
            .runs
            .iter()
            .rev()
            .filter(|run| run.routine_id == r.id)
            .take(RECENT_RUNS)
            .cloned()
            .collect();
        let steps = store.flow_last_steps(&r.id)?;
        let flow_runs = store.flow_runs()?.into_iter().filter(|run| run.routine_id == r.id).collect::<Vec<_>>();
        // What each step actually ran with, keyed by step id. Older runs have no settings, so a
        // client can show "no saved settings" rather than treating the field as missing.
        let mut step_settings = serde_json::Map::new();
        for step in &steps {
            if let Some(settings) = store.flow_step_settings(&step.id)? {
                step_settings.insert(step.id.clone(), settings);
            }
        }
        let webhook = self.webhook_status(hub, &r.bot_id, &r.id);
        Ok(json!({
            "routine": public(r),
            "paused": pause::is_paused(store, &r.id),
            "upcomingRuns": if r.enabled && !pause::is_paused(store, &r.id) { upcoming(r, now) } else { vec![] },
            "recentRuns": runs,
            "runNumbers": flow_steps::numbered_runs(&flow_runs),
            "steps": steps.iter().map(step_json).collect::<Vec<_>>(),
            "stepSettings": step_settings,
            "output": output_template::load(store, &r.id),
            // Fixed fields this routine's triggers give to later steps, for the client's `{{` picker.
            "triggerFields": trigger_fields::fixed_field_names(&r.triggers)
                .into_iter()
                .map(|(name, ty)| json!({"name": name, "step": "", "icon": "bolt", "type": ty, "values": []}))
                .collect::<Vec<_>>(),
            // Bounded histories of the event triggers; no event bodies or message text are sent.
            "githubDeliveries": self.github_history(&r.bot_id, &r.id)["deliveries"],
            "chatDeliveries": self.chat_history(&r.bot_id, &r.id)["deliveries"],
            // The webhook trigger node's URL. Its secret is never projected: rotation returns it once.
            "webhook": webhook.clone(),
            // Trigger nodes on the canvas: one per saved trigger, with its fields and live state.
            "triggerNodes": trigger_nodes(store, r, now, webhook["url"].as_str())?,
        }))
    }

    /// The routines a bot's canvas shows: its own, then those whose links name it.
    pub(super) fn canvas_routines(&self, store: &Store, bot: &str) -> Result<Vec<Routine>> {
        let touching = store.flow_routines_touching(bot)?;
        let state = self.state.locked();
        let own = state.routines.iter().filter(|r| r.bot_id == bot && !r.deleted);
        let own_ids: HashSet<&str> = own.clone().map(|r| r.id.as_str()).collect();
        let others = touching
            .iter()
            .filter(|id| !own_ids.contains(id.as_str()))
            .filter_map(|id| state.routines.iter().find(|r| r.id == *id && !r.deleted));
        Ok(own.chain(others).cloned().collect())
    }
}

/// The trigger nodes of one workflow, from the routine's triggers (the host owns their schedule)
/// overlaid with any fields the person saved on a `trigger:<n>` node. The state is live: `nextDueAt`
/// comes from the schedule and `webhookUrl` from the routine's webhook, never from untrusted fields.
fn trigger_nodes(store: &Store, routine: &Routine, now: i64, webhook_url: Option<&str>) -> Result<Vec<Value>> {
    let saved = store.flow_nodes(&routine.id).unwrap_or_default();
    let mut projected = Vec::new();
    for (index, trigger) in routine.triggers.iter().enumerate() {
        let id = format!("t{index}");
        let url = if matches!(trigger, crate::routines::Trigger::Webhook) { webhook_url } else { None };
        let mut node = nodes::trigger_node_fields(trigger, now, url);
        if let Some(saved) = saved.iter().find(|saved| saved.kind == "trigger" && saved.id == id)
            && let Some(object) = node.as_object_mut()
        {
            for key in ["event", "filters", "connectionId", "placeId", "roles", "text", "answer"] {
                if let Some(value) = saved.fields.get(key) {
                    object.insert(key.to_owned(), value.clone());
                }
            }
        }
        if let Some(object) = node.as_object_mut() {
            object.insert("nodeId".to_owned(), json!(format!("trigger:{id}")));
            object.insert("routineId".to_owned(), json!(routine.id));
        }
        projected.push(node);
    }
    Ok(projected)
}

pub(super) fn canvas(hub: &Hub, bot: &str) -> Result<Value> {
    let (store, now) = (&hub.store, now_ms());
    let routines = hub.routines.canvas_routines(store, bot)?;
    let ids: Vec<String> = routines.iter().map(|r| r.id.clone()).collect();
    let cards = routines.iter().map(|r| hub.routines.flow_routine(hub, store, r, now)).collect::<Result<Vec<_>>>()?;
    let rev = store.flow_revs_since(-1).into_iter().find(|(b, _)| b == bot).map_or(0, |(_, rev)| rev);
    let mut canvas = json!({
        "botId": bot,
        "rev": rev,
        "routines": cards,
        "links": store.flow_links_for(&ids)?,
        "positions": store.flow_positions(bot)?,
        "placedBotIds": store.flow_placed_bots(bot)?,
        "mediaNodes": store.flow_media_for(&ids)?,
        "groups": groups::load(store, bot),
        "formatVersion": format::version(store, bot),
    });
    // The saved document carries drawing state the runnable tables do not: node sizes and locks,
    // freehand strokes and kinds this host may not know. An unknown kind is shown as a locked note
    // and flagged, so the rest of the canvas stays usable instead of the whole workflow failing.
    let stored = document::history(store, bot).last().map(|snapshot| snapshot.document.clone()).unwrap_or_default();
    let (nodes, needs_newer) = format::project_unknown(&stored.nodes);
    let strokes = document::strokes(&stored);
    if let Some(object) = canvas.as_object_mut() {
        object.insert("nodeSizes".to_owned(), serde_json::to_value(document::node_sizes(&stored))?);
        object.insert("lockedNodes".to_owned(), serde_json::to_value(document::locked_nodes(&stored))?);
        object.insert("strokes".to_owned(), serde_json::to_value(&strokes)?);
        object.insert("placeholderNodes".to_owned(), serde_json::to_value(nodes)?);
        // The full node table, so a client can draw and edit llm/condition/approval/output nodes
        // instead of only the bots and media steps the runnable tables know about.
        object.insert(
            "workflowGraph".to_owned(),
            workflow_graph(&stored.nodes, &stored.links, &store.flow_positions(bot)?, strokes),
        );
        if needs_newer {
            object.insert("needsNewerApp".to_owned(), json!(true));
        }
    }
    // An older canvas has no folder blob at all, so the field is omitted rather than sent empty.
    if let Some(snapshot) = folders::load(store) {
        canvas["folders"] = serde_json::to_value(folders::pruned(&snapshot, &super::api::known_workflows(hub)))?;
    }
    Ok(canvas)
}

/// The times a routine fires in the next week, soonest first. Watches and webhooks have none.
fn upcoming(r: &Routine, from: i64) -> Vec<i64> {
    let end = from.saturating_add(UPCOMING_WINDOW_MS);
    let mut times = vec![];
    for trigger in &r.triggers {
        let mut at = from;
        while times.len() < UPCOMING_LIMIT {
            match trigger.next(at) {
                Ok(Some(next))
                    if next < end && next > at && !matches!(trigger, crate::routines::Trigger::Watch { .. }) =>
                {
                    times.push(next);
                    at = next;
                }
                _ => break,
            }
        }
    }
    times.sort_unstable();
    times.dedup();
    times.truncate(UPCOMING_LIMIT);
    times
}

/// The `routineFlow` events a client's catch-up holds: every canvas changed after `since`.
pub fn catch_up(store: &Store, since: i64) -> Vec<Value> {
    store.flow_revs_since(since).into_iter().map(|(bot, rev)| flow_event(rev, &[bot])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_workflow_graph_keeps_saved_nodes_links_and_positions() {
        let nodes = BTreeMap::from([
            ("llm:1".to_owned(), json!({"kind": "llm", "fields": {"model": "gpt"}})),
            ("future:2".to_owned(), json!({"kind": "future", "locked": true, "note": "newer app"})),
        ]);
        let links = BTreeMap::from([
            ("e1".to_owned(), json!({"from": "llm:1", "to": "future:2", "type": "image", "branch": "yes"})),
            ("bad".to_owned(), json!({"from": "llm:1"})),
        ]);
        let positions = vec![FlowPosition { node_key: "llm:1".to_owned(), x: 10.0, y: 20.0 }];
        let graph = workflow_graph(
            &nodes,
            &links,
            &positions,
            vec![json!({"id": "s", "brush": "pen", "color": "ink", "width": 2, "points": []})],
        );
        let drawn = graph["nodes"].as_array().expect("nodes");
        assert_eq!(drawn.len(), 2);
        let llm = drawn.iter().find(|node| node["id"] == "llm:1").expect("the model node");
        assert_eq!(llm["kind"], "llm");
        assert_eq!(llm["at"]["x"], json!(10.0));
        assert_eq!(llm["at"]["y"], json!(20.0));
        assert_eq!(llm["fields"]["model"], "gpt");
        assert_eq!(llm["locked"], false);
        let newer = drawn.iter().find(|node| node["id"] == "future:2").expect("the placeholder");
        assert_eq!(newer["locked"], true);
        let edges = graph["edges"].as_array().expect("edges");
        assert_eq!(edges.len(), 1, "a link without both ends cannot be drawn");
        assert_eq!(edges[0]["type"], "image");
        assert_eq!(edges[0]["branch"], "yes");
        assert_eq!(graph["strokes"].as_array().expect("strokes").len(), 1);
    }
}
