//! The host API methods of routine flows, with strict validation of every input.

use super::answer_paths;
use super::answers;
use super::merge::{FlowDocument, Version};
use super::{
    FlowGroup, MAX_INSTRUCTION_BYTES, canvas, document, engine, folders, format, graph, groups, merge, nodes,
    workflow_api,
};
use crate::LockExt;
use crate::chat::team::flow::recipient;
use crate::hub::Hub;
use crate::routines::{Routine, default_timeout};
use crate::store::flow_steps;
use crate::store::flows::FlowNode;
use crate::store::flows::{PortType, parse_port};
use crate::store::{FlowChange, FlowLink, FlowMedia, now_ms};
use anyhow::{Context, Result, anyhow, bail, ensure};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

/// The sample reply a flow test hands on when the caller gives none.
const SAMPLE_REPLY: &str = "This is a test of the routine's flow: a sample reply from the routine's own bot.";
const MAX_ID_CHARS: usize = 200;
/// How many model options (effort and the like) a link may set.
const MAX_MODEL_OPTIONS: usize = 10;

pub const METHODS: &[&str] = &[
    "routineFlowCanvas",
    "saveRoutineFlowPosition",
    "removeRoutineFlowPosition",
    "placeRoutineFlowBot",
    "connectRoutineFlow",
    "disconnectRoutineFlow",
    "updateRoutineFlowLink",
    "addRoutineFlowMedia",
    "updateRoutineFlowMedia",
    "removeRoutineFlowMedia",
    "saveRoutineFlowGroups",
    "workflowFolders",
    "workflowFolderApply",
    "saveRoutineFlow",
    "resolveRoutineFlowConflict",
    "testRoutineFlow",
    "runRoutineFlowFromStep",
    "renameRoutineFlowStep",
    "setRoutineFlowAnswers",
    // OpenBot 0.70.0 node kinds: standalone model steps, routed conditions, approvals, outputs,
    // assets and trigger nodes, plus the decision that resumes a paused approval step.
    "createRoutineFlowNode",
    "updateRoutineFlowNode",
    "removeRoutineFlowNode",
    "decideWorkflowStep",
    // Workflow trigger surfaces (OpenBot 0.70.0): webhook rotation/receipts, trigger histories
    // and "run with last event" for a GitHub or chat trigger node.
    "workflowWebhookCredentials",
    "workflowWebhookReceipts",
    "workflowGitHubHistory",
    "workflowChatHistory",
    "runWorkflowWithLastEvent",
    // OpenBot workflow history, versions and run control, used by the canvas.
    "workflowVersions",
    "workflowVersionList",
    "workflowVersionGraph",
    "workflowGraphVersion",
    "restoreWorkflowVersion",
    "workflowRestoreVersion",
    "workflowRuns",
    "workflowRunHistory",
    "workflowRun",
    "workflowRunDetail",
    "retryWorkflowStep",
    "workflowRetryStep",
    "stopWorkflowStep",
    "workflowStopStep",
    "stopWorkflowRun",
    "workflowStopRun",
    "rotateWorkflowWebhookSecret",
    "workflowRotateWebhookSecret",
    "saveWorkflowGraph",
    "saveRoutineWorkflowGraph",
];

/// An answer or check spec from a request: text, bounded well below the canvas document limit.
fn spec_arg(b: &Value, key: &str) -> Result<Option<String>> {
    match b.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.chars().count() <= 2000 => Ok(Some(text.clone())),
        _ => bail!("`{key}` must be text of at most 2000 characters"),
    }
}

fn str_arg<'a>(b: &'a Value, key: &str) -> Result<&'a str> {
    b[key].as_str().ok_or_else(|| anyhow!("`{key}` is required"))
}

/// A canvas coordinate: a finite number within the limit.
fn f64_arg(b: &Value, key: &str) -> Result<f64> {
    let v = b[key].as_f64().ok_or_else(|| anyhow!("`{key}` must be a number"))?;
    if !v.is_finite() || v.abs() > crate::store::flows::MAX_COORDINATE {
        bail!("`{key}` must be within ±{}", crate::store::flows::MAX_COORDINATE);
    }
    Ok(v)
}

/// An id from a request: present, short and free of control characters.
fn id_arg<'a>(b: &'a Value, key: &str) -> Result<&'a str> {
    let id = str_arg(b, key)?;
    if id.is_empty() || id.chars().count() > MAX_ID_CHARS || id.chars().any(char::is_control) {
        bail!("`{key}` must be an id of 1 to {MAX_ID_CHARS} characters");
    }
    Ok(id)
}

/// The model a link's step runs on, when it names one instead of the target bot's own.
fn model_arg(b: &Value) -> Result<Option<String>> {
    let model = match b.get("model") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::String(model)) => model.trim(),
        _ => bail!("`model` must be text"),
    };
    if model.is_empty() {
        return Ok(None);
    }
    if model.chars().count() > MAX_ID_CHARS || model.chars().any(char::is_control) {
        bail!("`model` must be a model id of at most {MAX_ID_CHARS} characters");
    }
    Ok(Some(model.to_owned()))
}

/// A link's model options (effort…): short option ids and values, a handful at most.
fn model_options_arg(b: &Value) -> Result<BTreeMap<String, String>> {
    let Some(value) = b.get("modelOptions").filter(|v| !v.is_null()) else { return Ok(BTreeMap::new()) };
    let Some(options) = value.as_object() else { bail!("`modelOptions` must be an object of option ids to values") };
    if options.len() > MAX_MODEL_OPTIONS {
        bail!("`modelOptions` must have at most {MAX_MODEL_OPTIONS} options");
    }
    options
        .iter()
        .map(|(id, value)| {
            let Some(value) = value.as_str() else { bail!("`modelOptions` values must be text") };
            let short = |s: &str| !s.is_empty() && s.chars().count() <= MAX_ID_CHARS;
            if !short(id) || !short(value) {
                bail!("`modelOptions` ids and values must be 1 to {MAX_ID_CHARS} characters");
            }
            Ok((id.clone(), value.to_owned()))
        })
        .collect()
}

/// A step's name: absent or null clears it, text is trimmed, empty clears it too.
fn name_arg(b: &Value) -> Result<String> {
    let name = match b.get("name") {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(text)) => text.trim().to_owned(),
        _ => bail!("`name` must be text"),
    };
    crate::store::flows::check_name(&name).context("`name` is invalid")?;
    Ok(name)
}

/// The `yes`/`no` branch of a condition edge, absent on a plain hand-off.
fn branch_arg(b: &Value, current: Option<&str>) -> Result<Option<String>> {
    match b.get("branch") {
        None | Some(Value::Null) => Ok(current.map(str::to_owned)),
        Some(Value::String(branch)) if branch == "yes" || branch == "no" => Ok(Some(branch.clone())),
        Some(Value::String(branch)) if branch.is_empty() => Ok(None),
        _ => bail!("`branch` must be yes, no or null"),
    }
}

fn instruction_arg(b: &Value, required: bool) -> Result<String> {
    let text = match b.get("instruction") {
        Some(Value::String(text)) => text.trim(),
        None | Some(Value::Null) if !required => "",
        _ => bail!("`instruction` must be text"),
    };
    if text.len() > MAX_INSTRUCTION_BYTES {
        bail!("`instruction` must be at most {MAX_INSTRUCTION_BYTES} bytes");
    }
    Ok(text.to_owned())
}

/// A bot whose canvas can be opened: it exists and takes routines (a group has none).
fn canvas_bot(hub: &Hub, id: &str) -> Result<()> {
    hub.store.bot(id)?.filter(|b| !b.deleted && !b.config.is_group()).context("unknown bot")?;
    Ok(())
}

pub(super) fn routine(hub: &Hub, id: &str) -> Result<Routine> {
    let state = hub.routines.state.locked();
    state.routines.iter().find(|r| r.id == id && !r.deleted).cloned().context("routine not found")
}

/// The live workflows (routines) a folder placement may name. A deleted one is pruned from the
/// snapshot on load, so a stale id never blocks a canvas or a new placement.
pub(super) fn known_workflows(hub: &Hub) -> BTreeSet<String> {
    let state = hub.routines.state.locked();
    state.routines.iter().filter(|r| !r.deleted).map(|r| r.id.clone()).collect()
}

fn node_exists(hub: &Hub, key: &str) -> Result<()> {
    let known = match key.split_once(':') {
        Some(("routine", id)) => routine(hub, id).is_ok(),
        Some(("bot", id)) => hub.store.bot(id)?.is_some_and(|b| !b.deleted),
        Some(("media", id)) => hub.store.flow_media_node(id)?.is_some(),
        Some((_, _)) => hub.store.flow_node_by_key(key)?.is_some(),
        None => false,
    };
    if !known {
        bail!("nodeKey must name an existing routine, bot, media step or workflow node");
    }
    Ok(())
}

/// A locked node is read-only in the model: a locked placeholder of a newer kind must not be moved
/// or removed by a client that cannot draw it.
fn locked_node(hub: &Hub, bot: &str, key: &str) -> Result<bool> {
    Ok(document::history(&hub.store, bot)
        .last()
        .and_then(|snapshot| snapshot.document.nodes.get(key))
        .is_some_and(|node| format::node_locked(node)))
}

/// The groups a request saves: a checked list, every member naming a node that still exists.
fn groups_arg(hub: &Hub, b: &Value) -> Result<Vec<FlowGroup>> {
    let Some(value) = b.get("groups") else { bail!("`groups` is required") };
    let parsed: Vec<FlowGroup> = serde_json::from_value(value.clone()).context("`groups` is invalid")?;
    groups::validate(&parsed)?;
    for group in &parsed {
        for member in &group.members {
            node_exists(hub, member)?;
        }
    }
    Ok(parsed)
}

/// The flow document a client sends, bounded before it is merged or stored.
fn document_arg(b: &Value) -> Result<FlowDocument> {
    let value = b.get("document").filter(|value| !value.is_null()).context("`document` is required")?;
    let document: FlowDocument = serde_json::from_value(value.clone()).context("`document` is invalid")?;
    Ok(merge::bound(&document))
}

/// The groups of a merged document, in the form `groups::save` validates.
fn document_groups(document: &FlowDocument) -> Result<Vec<FlowGroup>> {
    document
        .groups
        .values()
        .map(|value| serde_json::from_value(value.clone()).context("a group in `document` is invalid"))
        .collect()
}

/// The ids of the routines whose links and media a merged save writes back: those on this canvas.
fn canvas_routine_ids(hub: &Hub, bot: &str) -> Result<Vec<String>> {
    Ok(hub.routines.canvas_routines(&hub.store, bot)?.into_iter().map(|r| r.id).collect())
}

/// A step of a flow a link may end at: a bot that takes hand-offs or a media step of this routine.
fn end_node(hub: &Hub, routine: &Routine, id: &str) -> Result<()> {
    match id.strip_prefix(crate::store::flow_media::PREFIX) {
        Some(media) => {
            hub.store.flow_media_in(media, &routine.id)?.context("that media step is not part of this routine")?;
            Ok(())
        }
        None => match hub.store.flow_node_by_key(id)? {
            Some(node) if node.routine_id == routine.id => Ok(()),
            Some(_) => bail!("that workflow node is not part of this routine"),
            None => recipient(hub, id).map(drop),
        },
    }
}

/// Creates a link in `routine` from `from` to `to`; the routine's own bot is the flow's start.
pub(super) fn connect(
    hub: &Hub,
    routine: &Routine,
    from: &str,
    to: &str,
    instruction: String,
    answer: Option<&str>,
    check: Option<&str>,
    branch: Option<&str>,
    port: PortType,
) -> Result<FlowLink> {
    end_node(hub, routine, to)?;
    if from != routine.bot_id {
        end_node(hub, routine, from).context("the step handing work on can't take part in a flow")?;
    }
    // A new link may not make one field ambiguous in a single run: two steps that can both give it.
    // Path problems are only shown in the canvas; saved workflows keep running as before.
    let mut specs = answers::load_specs(&hub.store, &routine.bot_id);
    if answer.is_some() || check.is_some() {
        specs.insert(
            to.to_owned(),
            answers::NodeSpec {
                answer: answer.unwrap_or_default().to_owned(),
                check: check.unwrap_or_default().to_owned(),
            },
        );
    }
    let run_fields =
        answers::fields_of(specs.get(&format!("routine:{}", routine.id)).unwrap_or(&answers::NodeSpec::default()));
    let mut candidate = hub.store.flow_links(&routine.id)?;
    let link = FlowLink {
        id: uuid::Uuid::new_v4().to_string(),
        routine_id: routine.id.clone(),
        owner_bot_id: routine.bot_id.clone(),
        from_bot_id: from.to_owned(),
        to_bot_id: to.to_owned(),
        name: String::new(),
        instruction,
        model: None,
        model_options: BTreeMap::new(),
        branch: branch.map(str::to_owned),
        port,
        created_at: now_ms(),
    };
    let max = super::max_depth();
    candidate.push(link.clone());
    let graph = engine::answer_graph(
        &hub.store,
        &routine.id,
        &routine.bot_id,
        &routine.instruction,
        &specs,
        &run_fields,
        &candidate,
    );
    if let Some(problem) = answer_paths::graph_problems(&graph)
        .into_iter()
        .find(|problem| matches!(problem, answer_paths::GraphProblem::Repeated { .. }) && problem.node_key() == to)
    {
        bail!("{}", problem.text());
    }
    if answer.is_some() || check.is_some() {
        answers::save_spec(&hub.store, &routine.bot_id, to, answer, check)?;
    }
    hub.emit_flow_change(|| {
        let change = hub.store.flow_add_link(&link, |links| {
            match graph::connect_problem_typed(&routine.bot_id, links, from, to, max, port, branch) {
                Some(problem) => Err(problem.into()),
                None => Ok(()),
            }
        })?;
        Ok(((), Some(change)))
    })?;
    Ok(link)
}

/// Removes the link from `from` to `to` in `routine`. Whether there was one.
pub(super) fn disconnect(hub: &Hub, link_id: &str) -> Result<bool> {
    let Some(link) = hub.store.flow_link(link_id)? else { return Ok(false) };
    hub.routines.flows.cancel_routine(&link.routine_id);
    hub.routines.cancel_flow_deliveries(&hub.store, &link.routine_id)?;
    hub.emit_flow_change(|| Ok(((), hub.store.flow_remove_link(link_id)?)))?;
    Ok(true)
}

/// The kind of a media step being added.
fn kind_arg(b: &Value) -> Result<crate::media::Kind> {
    match str_arg(b, "kind")? {
        "image" => Ok(crate::media::Kind::Image),
        "video" => Ok(crate::media::Kind::Video),
        other => bail!("`kind` must be image or video, not {other}"),
    }
}

fn text_arg(b: &Value, key: &str) -> Result<Option<String>> {
    match b.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) if text.chars().count() <= MAX_ID_CHARS => Ok(Some(text.clone())),
        _ => bail!("`{key}` must be text of at most {MAX_ID_CHARS} characters"),
    }
}

/// What a media step's settings say when it starts, before the request is checked.
fn start_node(routine: &Routine, kind: crate::media::Kind, model: &'static crate::media::catalog::Model) -> FlowMedia {
    let mut node = crate::store::flow_media::new_media(
        uuid::Uuid::new_v4().to_string(),
        routine.id.clone(),
        routine.bot_id.clone(),
    );
    kind.as_str().clone_into(&mut node.kind);
    model.id.clone_into(&mut node.model);
    reset_node(&mut node, model, kind);
    node
}

/// The choices a model makes, put back after the model changed.
fn reset_node(node: &mut FlowMedia, model: &'static crate::media::catalog::Model, kind: crate::media::Kind) {
    crate::media::catalog::aspects(model)[0].clone_into(&mut node.aspect);
    node.duration = crate::media::catalog::durations(model)[0];
    crate::media::catalog::resolutions(model)[0].clone_into(&mut node.resolution);
    node.voice = None;
    if kind == crate::media::Kind::Video {
        node.transparent = false;
    }
}

/// Applies the settings a request gives, leaving out the ones it omits.
fn apply_settings(b: &Value, node: &mut FlowMedia) -> Result<()> {
    if let Some(prompt) = text_arg(b, "prompt")? {
        node.prompt = prompt;
    }
    if let Some(aspect) = text_arg(b, "aspect")? {
        node.aspect = aspect;
    }
    if let Some(batch) = b.get("batch").filter(|value| !value.is_null()) {
        let asked = batch.as_u64().and_then(|value| u32::try_from(value).ok()).context("`batch` must be 1 to 4")?;
        node.batch = crate::media::media_batch(asked);
    }
    if b.get("duration").is_some() {
        node.duration =
            b["duration"].as_u64().and_then(|value| u32::try_from(value).ok()).context("`duration` must be seconds")?;
    }
    if let Some(resolution) = text_arg(b, "resolution")? {
        node.resolution = resolution;
    }
    if let Some(transparent) = b.get("transparent").filter(|value| !value.is_null()) {
        node.transparent = transparent.as_bool().context("`transparent` must be true or false")?;
    }
    if b.get("voice").is_some() {
        node.voice = text_arg(b, "voice")?.filter(|voice| !voice.trim().is_empty());
    }
    Ok(())
}

/// The model a step is set to, checked against its kind.
fn model_for(b: &Value, kind: crate::media::Kind) -> Result<&'static crate::media::catalog::Model> {
    let id = model_arg(b)?.context("`model` is required")?;
    let model = crate::media::catalog::model(&id).context("unknown media model")?;
    if !model.kinds.contains(&kind) {
        bail!("{} does not make a {}", model.name, kind.as_str());
    }
    Ok(model)
}

/// Stores the advanced image inputs only when the request named any: an update that leaves them
/// out keeps what the step already had. The pure decision bounds every field before the write.
fn save_media_inputs(hub: &Hub, b: &Value, id: &str) -> Result<()> {
    if !crate::media::has_image_inputs(b) {
        return Ok(());
    }
    let inputs = crate::media::image_inputs(b)?;
    hub.store.flow_set_media_inputs(id, &inputs)
}

pub(super) fn add_media(hub: &Hub, b: &Value) -> Result<Value> {
    let routine_id = id_arg(b, "routineId")?;
    let r = routine(hub, routine_id)?;
    let kind = kind_arg(b)?;
    let model = if let Some(id) = model_arg(b)? {
        let model = crate::media::catalog::model(&id).context("unknown media model")?;
        if !model.kinds.contains(&kind) {
            bail!("{} does not make a {}", model.name, kind.as_str());
        }
        model
    } else {
        let backend = hub.store.bot(&r.bot_id)?.map(|bot| bot.config.backend).unwrap_or_default();
        crate::media::catalog::first(&backend, kind)
            .with_context(|| format!("no installed agent can make a {}", kind.as_str()))?
    };
    let mut node = start_node(&r, kind, model);
    apply_settings(b, &mut node)?;
    crate::media::check_settings(&node)?;
    hub.emit_flow_change(|| Ok(((), Some(hub.store.flow_add_media(&node)?))))?;
    save_media_inputs(hub, b, &node.id)?;
    Ok(json!({"media": node}))
}

fn update_media(hub: &Hub, b: &Value) -> Result<Value> {
    let id = id_arg(b, "mediaId")?;
    let mut node = hub.store.flow_media_node(id)?.context("media step not found")?;
    let kind = if node.kind == "video" { crate::media::Kind::Video } else { crate::media::Kind::Image };
    if b.get("model").is_some() {
        let model = model_for(b, kind)?;
        if model.id != node.model {
            model.id.clone_into(&mut node.model);
            reset_node(&mut node, model, kind);
        }
    }
    apply_settings(b, &mut node)?;
    crate::media::check_settings(&node)?;
    let changed = hub.emit_flow_change(|| {
        let change = hub.store.flow_update_media(&node)?;
        Ok((change.is_some(), change))
    })?;
    save_media_inputs(hub, b, &node.id)?;
    Ok(json!({"media": node, "changed": changed}))
}

/// A deleted routine leaves its flow, and a running one stops.
pub fn forget_routine(hub: &Hub, routine_id: &str, owner: &str) {
    hub.routines.flows.cancel_routine(routine_id);
    if let Err(error) = hub.routines.cancel_flow_deliveries(&hub.store, routine_id) {
        tracing::error!(routine = routine_id, %error, "could not cancel a deleted routine's deliveries");
    }
    if let Err(error) = hub.emit_flow_change(|| Ok(((), hub.store.flow_forget_routine(routine_id, owner)?))) {
        tracing::error!(routine = routine_id, error = format!("{error:#}"), "couldn't clear a deleted routine's flow");
    }
}

/// A deleted bot leaves every flow.
pub fn forget_bot(hub: &Hub, bot: &str) {
    hub.routines.flows.cancel_bot(bot);
    if let Err(error) = hub.emit_flow_change(|| Ok(((), hub.store.flow_forget_bot(bot)?))) {
        tracing::error!(bot, error = format!("{error:#}"), "couldn't clear a deleted bot's flows");
    }
}

/// Starts the flow of `routine` as if its own bot had just replied with `reply`, without running the
/// routine. Returns the run id its steps carry.
fn test(hub: &Arc<Hub>, routine: &Routine, reply: String, input: Option<&Value>) -> Result<String> {
    if hub.store.flow_links(&routine.id)?.is_empty() {
        bail!("this routine has no flow: connect it to a bot first");
    }
    let specs = answers::load_specs(&hub.store, &routine.bot_id);
    let run_fields =
        answers::fields_of(specs.get(&format!("routine:{}", routine.id)).unwrap_or(&answers::NodeSpec::default()));
    if let Some(input) = input {
        let problems = answer_paths::run_input_problems(&run_fields, Some(input));
        if !problems.is_empty() {
            bail!("The workflow's input did not fit its answer fields: {}", answers::fix_text(&problems));
        }
    }
    let reply = input
        .and_then(|value| answer_paths::run_input_answer(&run_fields, Some(value)))
        .map(|answer| serde_json::to_string(&answer).unwrap_or_default())
        .unwrap_or(reply);
    let run_id = format!("flow-test-{}", uuid::Uuid::new_v4());
    let now = now_ms();
    let start = engine::Start {
        run_id: run_id.clone(),
        routine_id: routine.id.clone(),
        routine_name: routine.name.clone(),
        owner: routine.bot_id.clone(),
        run_at: now,
        timeout: Duration::from_secs(if routine.timeout_seconds == 0 {
            default_timeout()
        } else {
            routine.timeout_seconds
        }),
        max_depth: super::max_depth(),
        instruction: routine.instruction.clone(),
        case_text: None,
        outputs: routine.outputs.clone(),
        event: if routine.outputs.iter().any(|output| output.kind == "whatsapp") {
            hub.store.snapshot_whatsapp_output(&json!({"source":"test"}))?
        } else {
            json!({"source":"test"})
        },
        root: engine::Root::Replied(reply),
        from_step: None,
        seed: BTreeMap::new(),
        run_time_text: engine::run_time_text(now, &routine.triggers),
        answer_specs: specs,
        run_fields,
        trigger_fields: super::trigger_fields::fixed_answers(now, &routine.triggers, &engine_start_event()),
        attempt: 1,
    };
    hub.routines.stage_flow(&hub.store, start.clone())?;
    tokio::spawn(engine::execute(hub.clone(), start));
    Ok(run_id)
}

/// The event a test or step run carries: a manual start, with trigger fields from the routine's
/// own triggers so a check that reads `{{weekday}}` works when testing a scheduled workflow.
fn engine_start_event() -> Value {
    json!({"source": "test"})
}

/// Starts a new run at `step` (a bot id or a `media:<id>` key), using the answers and settings of
/// the routine's latest run for every step before it. Those steps are recorded again with their
/// stored answers but are never sent or made again.
fn run_from_step(hub: &Arc<Hub>, routine: &Routine, step: &str) -> Result<String> {
    let links = hub.store.flow_links(&routine.id)?;
    if links.is_empty() {
        bail!("this routine has no flow: connect it to a bot first");
    }
    // The newest run that actually has this step: a newer test run may have stopped before it.
    let last = hub
        .store
        .flow_runs()?
        .into_iter()
        .filter(|run| run.routine_id == routine.id)
        .find(|run| {
            hub.store
                .flow_run_steps(&run.run_id)
                .map(|steps| steps.iter().any(|saved| saved.bot_id == step))
                .unwrap_or(false)
        })
        .with_context(|| format!("this routine has no run with a saved answer for {step}"))?;
    let saved_steps = hub.store.flow_run_steps(&last.run_id)?;
    // "Run one step" may not reuse an answer from a step that failed or was stopped most recently.
    let specs = answers::load_specs(&hub.store, &routine.bot_id);
    let run_fields =
        answers::fields_of(specs.get(&format!("routine:{}", routine.id)).unwrap_or(&answers::NodeSpec::default()));
    let graph = engine::answer_graph(
        &hub.store,
        &routine.id,
        &routine.bot_id,
        &routine.instruction,
        &specs,
        &run_fields,
        &links,
    );
    let statuses: BTreeMap<String, crate::store::StepStatus> =
        saved_steps.iter().map(|saved| (saved.bot_id.clone(), saved.status)).collect();
    let sources = answer_paths::source_ids(&graph, &answer_paths::forward_edges(&graph), step);
    if let Some(problem) = answer_paths::stale_seed_problem(&sources, &statuses) {
        bail!("{problem}");
    }
    let seed: BTreeMap<String, engine::SeededStep> = saved_steps
        .into_iter()
        .map(|saved| {
            let settings = hub.store.flow_step_settings(&saved.id)?;
            Ok((saved.bot_id, engine::SeededStep { output: saved.output, settings }))
        })
        .collect::<Result<_>>()?;
    let root =
        seed.get(&routine.bot_id).and_then(|saved| saved.output.clone()).unwrap_or_else(|| SAMPLE_REPLY.to_owned());
    let now = now_ms();
    let run_id = format!("flow-step-{}", uuid::Uuid::new_v4());
    let start = engine::Start {
        run_id: run_id.clone(),
        routine_id: routine.id.clone(),
        routine_name: routine.name.clone(),
        owner: routine.bot_id.clone(),
        run_at: now,
        timeout: Duration::from_secs(if routine.timeout_seconds == 0 {
            default_timeout()
        } else {
            routine.timeout_seconds
        }),
        max_depth: super::max_depth(),
        instruction: routine.instruction.clone(),
        case_text: None,
        outputs: routine.outputs.clone(),
        event: json!({"source":"test"}),
        root: engine::Root::Replied(root),
        from_step: Some(step.to_owned()),
        seed,
        run_time_text: engine::run_time_text(now, &routine.triggers),
        answer_specs: specs,
        run_fields,
        trigger_fields: super::trigger_fields::fixed_answers(now, &routine.triggers, &engine_start_event()),
        attempt: 1,
    };
    hub.routines.stage_flow(&hub.store, start.clone())?;
    tokio::spawn(engine::execute(hub.clone(), start));
    Ok(run_id)
}

/// The kinds of workflow node a client may create besides bots and media steps. The drawing-only
/// kinds live in the document's `nodes` map; these are the ones the engine can route to.
fn step_node_kind(b: &Value) -> Result<&'static str> {
    match str_arg(b, "kind")? {
        "llm" => Ok("llm"),
        "condition" => Ok("condition"),
        "approval" => Ok("approval"),
        "output" => Ok("output"),
        "asset" => Ok("asset"),
        "trigger" => Ok("trigger"),
        other => bail!("`kind` must be a workflow step node, not {other}"),
    }
}

fn node_fields_arg(b: &Value) -> Result<BTreeMap<String, Value>> {
    match b.get("fields") {
        None | Some(Value::Null) => Ok(BTreeMap::new()),
        Some(Value::Object(fields)) => {
            ensure!(fields.len() <= nodes::MAX_FIELDS, "`fields` has too many entries");
            for (name, value) in fields {
                ensure!(!name.is_empty() && name.chars().count() <= 64, "a field name is at most 64 characters");
                ensure!(
                    matches!(value, Value::String(_) | Value::Number(_) | Value::Bool(_) | Value::Null),
                    "field `{name}` must be text, a number or true or false"
                );
                if let Value::String(text) = value {
                    ensure!(text.chars().count() <= nodes::MAX_FIELD_CHARS, "field `{name}` is too long");
                }
            }
            Ok(fields.clone())
        }
        _ => bail!("`fields` must be an object"),
    }
}

/// Validates the node's own fields with the pure decision of its kind before anything is stored.
fn check_node_fields(kind: &str, node: &Value) -> Result<()> {
    match kind {
        "llm" => nodes::llm_step_spec(node).map(drop),
        "output" => nodes::output_action(node).map(drop),
        _ => Ok(()),
    }
}

fn create_node(hub: &Hub, b: &Value) -> Result<Value> {
    let routine_id = id_arg(b, "routineId")?;
    let r = routine(hub, routine_id)?;
    let kind = step_node_kind(b)?;
    let id = match b.get("nodeId").filter(|value| !value.is_null()) {
        Some(Value::String(text)) => id_arg(b, "nodeId")?.to_owned(),
        None => uuid::Uuid::new_v4().to_string(),
        _ => bail!("`nodeId` must be text"),
    };
    let fields = node_fields_arg(b)?;
    let node = FlowNode {
        id,
        routine_id: routine_id.to_owned(),
        owner_bot_id: r.bot_id.clone(),
        kind: kind.to_owned(),
        fields,
        created_at: now_ms(),
    };
    check_node_fields(kind, &serde_json::to_value(&node)?)?;
    hub.emit_flow_change(|| Ok(((), Some(hub.store.flow_add_node(&node)?))))?;
    Ok(json!({"node": node}))
}

fn update_node(hub: &Hub, b: &Value) -> Result<Value> {
    let (routine_id, id) = (id_arg(b, "routineId")?, id_arg(b, "nodeId")?);
    routine(hub, routine_id)?;
    let mut node = hub.store.flow_node(routine_id, id)?.context("workflow node not found")?;
    if let Some(kind) = b.get("kind").filter(|value| !value.is_null()) {
        ensure!(kind.as_str() == Some(node.kind.as_str()), "a workflow node's kind cannot change");
    }
    if b.get("fields").is_some() {
        node.fields = node_fields_arg(b)?;
    }
    check_node_fields(&node.kind, &serde_json::to_value(&node)?)?;
    let changed = hub.emit_flow_change(|| {
        let change = hub.store.flow_update_node(&node)?;
        Ok((change.is_some(), change))
    })?;
    Ok(json!({"node": node, "changed": changed}))
}

fn remove_node(hub: &Hub, b: &Value) -> Result<Value> {
    let (routine_id, id) = (id_arg(b, "routineId")?, id_arg(b, "nodeId")?);
    routine(hub, routine_id)?;
    hub.emit_flow_change(|| Ok(((), hub.store.flow_remove_node(routine_id, id)?)))?;
    Ok(json!({"ok": true}))
}

/// `decideWorkflowStep`: the host half of an approval step. The card and the step are settled with
/// the same pure decision, and a waiting engine is woken to continue the run.
fn decide_step(hub: &Arc<Hub>, b: &Value) -> Result<Value> {
    let step_id = id_arg(b, "stepId")?;
    let approved = b["approved"].as_bool().context("`approved` must be true or false")?;
    let outcome = nodes::approval_outcome(approved);
    let settings = hub.store.flow_step_settings(step_id)?.context("workflow step not found")?;
    let entry_id = settings["entryId"].as_str().unwrap_or_default().to_owned();
    if !entry_id.is_empty()
        && let Some(mut card) = hub.store.entry(&entry_id)
        && card.data["status"].as_str() == Some("pending")
    {
        card.data["status"] = "answered".into();
        card.data["selected"] = nodes::approval_option(outcome).into();
        hub.set_entry(&entry_id, &card.data);
    }
    let resumed = engine::decide_approval(step_id, outcome);
    Ok(json!({"stepId": step_id, "status": outcome.as_str(), "resumed": resumed}))
}

/// Answers a routine-flow method, or hands the body back (`None`) when it isn't one.
pub fn call(hub: &Arc<Hub>, method: &str, b: &Value) -> Result<Option<Value>> {
    if !METHODS.contains(&method) {
        return workflow_api::call(hub, method, b);
    }
    Ok(Some(match method {
        "routineFlowCanvas" => {
            let bot = id_arg(b, "botId")?;
            canvas_bot(hub, bot)?;
            let mut value = canvas::canvas(hub, bot)?;
            let specs = answers::load_specs(&hub.store, bot);
            let mut answer_problems = Vec::new();
            for routine in hub.routines.canvas_routines(&hub.store, bot)? {
                let links = hub.store.flow_links(&routine.id)?;
                let run_fields = answers::fields_of(
                    specs.get(&format!("routine:{}", routine.id)).unwrap_or(&answers::NodeSpec::default()),
                );
                let graph = engine::answer_graph(
                    &hub.store,
                    &routine.id,
                    &routine.bot_id,
                    &routine.instruction,
                    &specs,
                    &run_fields,
                    &links,
                );
                answer_problems.extend(
                    answer_paths::graph_problems(&graph)
                        .into_iter()
                        .map(|problem| json!({"nodeKey": problem.node_key(), "text": problem.text()})),
                );
            }
            if let Some(object) = value.as_object_mut() {
                object.insert("answerSpecs".to_owned(), json!(specs));
                object.insert("answerProblems".to_owned(), json!(answer_problems));
            }
            value
        }
        "saveRoutineFlowPosition" => {
            let bot = id_arg(b, "botId")?;
            canvas_bot(hub, bot)?;
            let key = id_arg(b, "nodeKey")?;
            node_exists(hub, key)?;
            if locked_node(hub, bot, key)? {
                bail!("that node is locked and cannot be moved");
            }
            let (x, y) = (f64_arg(b, "x")?, f64_arg(b, "y")?);
            hub.emit_flow_change(|| Ok(((), Some(hub.store.flow_save_position(bot, key, x, y)?))))?;
            json!({"ok": true})
        }
        "removeRoutineFlowPosition" => {
            let (bot, key) = (id_arg(b, "botId")?, id_arg(b, "nodeKey")?);
            canvas_bot(hub, bot)?;
            if locked_node(hub, bot, key)? {
                bail!("that node is locked and cannot be removed");
            }
            hub.emit_flow_change(|| Ok(((), hub.store.flow_remove_position(bot, key)?)))?;
            json!({"ok": true})
        }
        "placeRoutineFlowBot" => {
            let (bot, placed) = (id_arg(b, "botId")?, id_arg(b, "placedBotId")?);
            canvas_bot(hub, bot)?;
            if bot == placed {
                bail!("the canvas's own bot is already on it");
            }
            recipient(hub, placed)?;
            let (x, y) = (f64_arg(b, "x")?, f64_arg(b, "y")?);
            hub.emit_flow_change(|| Ok(((), Some(hub.store.flow_place_bot(bot, placed, x, y)?))))?;
            json!({"ok": true})
        }
        "connectRoutineFlow" => {
            let (routine_id, from, to) = (id_arg(b, "routineId")?, id_arg(b, "fromBotId")?, id_arg(b, "toBotId")?);
            let r = routine(hub, routine_id)?;
            let (answer, check) = (spec_arg(b, "answer")?, spec_arg(b, "check")?);
            let branch = branch_arg(b, None)?;
            let port = parse_port(b.get("port").and_then(Value::as_str))?;
            json!({"link": connect(hub, &r, from, to, instruction_arg(b, false)?, answer.as_deref(), check.as_deref(), branch.as_deref(), port)?})
        }
        "disconnectRoutineFlow" => {
            disconnect(hub, id_arg(b, "linkId")?)?;
            json!({"ok": true})
        }
        "updateRoutineFlowLink" => {
            let (id, instruction) = (id_arg(b, "linkId")?, instruction_arg(b, true)?);
            let current = hub.store.flow_link(id)?.context("link not found")?;
            // Left out, each keeps what the link already had; given empty, it clears.
            let model = if b.get("model").is_some() { model_arg(b)? } else { current.model };
            let options = if b.get("modelOptions").is_some() { model_options_arg(b)? } else { current.model_options };
            let branch = branch_arg(b, current.branch.as_deref())?;
            let updated = hub.emit_flow_change(|| {
                match hub.store.flow_update_link(id, &instruction, model.as_deref(), &options, branch.as_deref())? {
                    Some((link, change)) => Ok((Some(link), Some(change))),
                    None => Ok((None, None)),
                }
            })?;
            json!({"link": updated.context("link not found")?})
        }
        "addRoutineFlowMedia" => add_media(hub, b)?,
        "updateRoutineFlowMedia" => update_media(hub, b)?,
        "removeRoutineFlowMedia" => {
            let id = id_arg(b, "mediaId")?;
            hub.store.flow_media_node(id)?.context("media step not found")?;
            hub.emit_flow_change(|| Ok(((), hub.store.flow_remove_media(id)?)))?;
            json!({"ok": true})
        }
        "saveRoutineFlowGroups" => {
            let bot = id_arg(b, "botId")?;
            canvas_bot(hub, bot)?;
            let parsed = groups_arg(hub, b)?;
            hub.emit_flow_change(|| Ok(((), Some(groups::save(&hub.store, bot, &parsed)?))))?;
            json!({"ok": true})
        }
        "workflowFolders" => {
            let snapshot = folders::load(&hub.store).unwrap_or_default();
            json!(folders::pruned(&snapshot, &known_workflows(hub)))
        }
        "workflowFolderApply" => {
            let action = folders::parse_action(b)?;
            let known = known_workflows(hub);
            let snapshot = hub.emit_flow_change(|| {
                let snapshot = folders::mutate(&hub.store, &known, |current| folders::apply(current, &action, &known))?;
                // Folders belong to the computer, so no one canvas owns this rev.
                let change = FlowChange { rev: snapshot.revision, bots: Vec::new() };
                Ok((snapshot, Some(change)))
            })?;
            json!(snapshot)
        }
        "saveRoutineFlow" => {
            let bot = id_arg(b, "botId")?;
            canvas_bot(hub, bot)?;
            let local = document_arg(b)?;
            let client_version =
                b["formatVersion"].as_u64().and_then(|v| u32::try_from(v).ok()).unwrap_or(format::FORMAT_VERSION);
            let document_version = format::version(&hub.store, bot);
            let snapshots = document::history(&hub.store, bot);
            let empty = FlowDocument::default();
            let incoming = snapshots.last().map(|snapshot| &snapshot.document).unwrap_or(&empty);
            // A server refuses a step setting from a newer editor instead of silently dropping it;
            // one already saved here is carried back read-only by an older client and stays.
            let unknown = format::new_unknown_settings(&local.settings, &incoming.settings);
            if !unknown.is_empty() {
                bail!("{}", format::refusal_text(&unknown));
            }
            format::save_version(&hub.store, bot, client_version)?;
            let base_rev = b["baseRev"].as_i64().context("`baseRev` must be a number")?;
            let mut result = merge::merge(document::base_at(&snapshots, base_rev), &local, incoming);
            // An older client reads newer steps and settings as read-only: restore what it left
            // out, so they survive this save and a transfer to another computer.
            for (key, value) in
                format::preserved_entries(client_version, document_version, &local.nodes, &incoming.nodes)
            {
                result.document.nodes.insert(key, value);
            }
            for (key, value) in
                format::preserved_entries(client_version, document_version, &local.links, &incoming.links)
            {
                result.document.links.insert(key, value);
            }
            for (key, value) in
                format::preserved_entries(client_version, document_version, &local.settings, &incoming.settings)
            {
                result.document.settings.insert(key, value);
            }
            for (key, value) in
                format::preserved_entries(client_version, document_version, &local.groups, &incoming.groups)
            {
                result.document.groups.insert(key, value);
            }
            if result.conflicts.is_empty() {
                // A canvas that sends no groups keeps the ones on the host; one that does sends
                // the whole list, so an older single editor and a new one both stay working.
                let groups = if b["document"].get("groups").is_some() {
                    document_groups(&result.document)?
                } else {
                    groups::load(&hub.store, bot)
                };
                // A canvas editing alone has already written its links and nodes through the
                // granular methods; only a merge that folded in someone else's edit writes them
                // back from the document.
                let change = if result.merged {
                    document::save_merged(&hub.store, bot, &result.document, &groups, &canvas_routine_ids(hub, bot)?)?
                } else {
                    document::save(&hub.store, bot, &result.document, &groups)?
                };
                hub.emit_flow_change(|| Ok(((), Some(change))))?;
                json!({"saved": result.document, "merged": result.merged})
            } else {
                let waiting = document::Pending {
                    base_rev,
                    document: result.document.clone(),
                    conflicts: result.conflicts.clone(),
                };
                document::save_pending(&hub.store, bot, &waiting)?;
                json!({"conflicts": result.conflicts, "document": result.document, "merged": result.merged})
            }
        }
        "resolveRoutineFlowConflict" => {
            let bot = id_arg(b, "botId")?;
            canvas_bot(hub, bot)?;
            let (field, key) = (id_arg(b, "field")?, id_arg(b, "key")?);
            let version = match str_arg(b, "choice")? {
                "local" => Version::Local,
                "incoming" => Version::Incoming,
                other => bail!("`choice` must be local or incoming, not {other}"),
            };
            let mut waiting = document::pending(&hub.store, bot).context("no flow conflict to resolve")?;
            let conflict = waiting
                .conflicts
                .iter()
                .find(|conflict| conflict.field == field && conflict.key == key)
                .context("that conflict is not waiting for a choice")?
                .clone();
            merge::resolve(&mut waiting.document, &conflict, version);
            waiting.conflicts.retain(|conflict| conflict.field != field || conflict.key != key);
            if waiting.conflicts.is_empty() {
                let groups = document_groups(&waiting.document)?;
                let change =
                    document::save_merged(&hub.store, bot, &waiting.document, &groups, &canvas_routine_ids(hub, bot)?)?;
                hub.emit_flow_change(|| Ok(((), Some(change))))?;
                json!({"saved": waiting.document})
            } else {
                document::save_pending(&hub.store, bot, &waiting)?;
                json!({"conflicts": waiting.conflicts, "document": waiting.document})
            }
        }
        "runRoutineFlowFromStep" => {
            let (bot, routine_id, key) = (id_arg(b, "botId")?, id_arg(b, "routineId")?, id_arg(b, "nodeKey")?);
            if !hub.routines.owns(bot, routine_id) {
                bail!("routine not found among this bot's routines");
            }
            let step = match key.split_once(':') {
                Some(("bot", id)) if !id.is_empty() => id.to_owned(),
                Some(("media", id)) if !id.is_empty() => format!("media:{id}"),
                _ => bail!("nodeKey must name a bot or a media step"),
            };
            json!({"runId": run_from_step(hub, &routine(hub, routine_id)?, &step)?})
        }
        "renameRoutineFlowStep" => {
            let (routine_id, key) = (id_arg(b, "routineId")?, id_arg(b, "nodeKey")?);
            routine(hub, routine_id)?;
            let name = name_arg(b)?;
            if let Some(media_id) = key.strip_prefix(crate::store::flow_media::PREFIX) {
                hub.store
                    .flow_media_in(media_id, routine_id)?
                    .context("that media step is not part of this routine")?;
                hub.emit_flow_change(|| {
                    let change = hub.store.flow_rename_media(media_id, &name)?;
                    Ok((change.is_some(), change))
                })?;
            } else {
                let target = key.strip_prefix("bot:").context("nodeKey must name a bot or a media step")?;
                let link = hub
                    .store
                    .flow_links(routine_id)?
                    .into_iter()
                    .find(|link| link.to_bot_id == target)
                    .context("no link reaches that step in this routine")?;
                hub.emit_flow_change(|| {
                    let change = hub.store.flow_rename_link(&link.id, &name)?;
                    Ok((change.is_some(), change))
                })?;
            }
            json!({"ok": true})
        }
        "setRoutineFlowAnswers" => {
            let (bot, routine_id) = (id_arg(b, "botId")?, id_arg(b, "routineId")?);
            let r = routine(hub, routine_id)?;
            if r.bot_id != bot {
                bail!("routine not found among this bot's routines");
            }
            let key = match b.get("nodeKey").and_then(Value::as_str) {
                None | Some("") => format!("routine:{routine_id}"),
                Some(key) => key.strip_prefix("bot:").unwrap_or(key).to_owned(),
            };
            let (answer, check) = (spec_arg(b, "answer")?, spec_arg(b, "check")?);
            let spec = answers::NodeSpec {
                answer: answer.clone().unwrap_or_default(),
                check: check.clone().unwrap_or_default(),
            };
            if !spec.answer.trim().is_empty() && !answers::parse_spec(&spec.answer).1.is_empty() {
                bail!("the answer spec is invalid: check the field names and types");
            }
            if !spec.check.trim().is_empty() && answers::parse_check(&spec.check).is_none() {
                bail!("the check is invalid: write tests joined with and / or");
            }
            answers::save_spec(&hub.store, bot, &key, answer.as_deref(), check.as_deref())?;
            json!({"ok": true})
        }
        "createRoutineFlowNode" => create_node(hub, b)?,
        "updateRoutineFlowNode" => update_node(hub, b)?,
        "removeRoutineFlowNode" => remove_node(hub, b)?,
        "decideWorkflowStep" => decide_step(hub, b)?,
        "workflowWebhookCredentials" => {
            let (bot, id) = (id_arg(b, "botId")?, id_arg(b, "routineId")?);
            let r = routine(hub, id)?;
            if r.bot_id != bot {
                bail!("routine not found among this bot's routines");
            }
            hub.routines.workflow_webhook_credentials(hub, bot, id, b["rotate"].as_bool().unwrap_or(false))?
        }
        "workflowWebhookReceipts" => {
            let (bot, id) = (id_arg(b, "botId")?, id_arg(b, "routineId")?);
            if !hub.routines.owns(bot, id) {
                bail!("routine not found among this bot's routines");
            }
            hub.routines.webhook_receipts(bot, id)
        }
        "workflowGitHubHistory" => {
            let (bot, id) = (id_arg(b, "botId")?, id_arg(b, "routineId")?);
            if !hub.routines.owns(bot, id) {
                bail!("routine not found among this bot's routines");
            }
            hub.routines.github_history(bot, id)
        }
        "workflowChatHistory" => {
            let (bot, id) = (id_arg(b, "botId")?, id_arg(b, "routineId")?);
            if !hub.routines.owns(bot, id) {
                bail!("routine not found among this bot's routines");
            }
            hub.routines.chat_history(bot, id)
        }
        "runWorkflowWithLastEvent" => {
            let (bot, id) = (id_arg(b, "botId")?, id_arg(b, "routineId")?);
            if !hub.routines.owns(bot, id) {
                bail!("routine not found among this bot's routines");
            }
            hub.routines.run_last_event(hub, bot, id)?
        }
        // OpenBot-style version history: at most 50 user-visible versions, with restore.
        "workflowVersions" | "workflowVersionList" => {
            let bot = id_arg(b, "botId")?;
            let versions = document::versions(&hub.store, bot);
            json!({"versions": versions.iter().map(document::version_summary).collect::<Vec<_>>()})
        }
        "workflowVersionGraph" | "workflowGraphVersion" => {
            let bot = id_arg(b, "botId")?;
            let id = id_arg(b, "versionId")?;
            let versions = document::versions(&hub.store, bot);
            let version = document::find_version(&versions, id).context("version not found")?;
            json!({"graph": document::version_graph(version)})
        }
        "restoreWorkflowVersion" | "workflowRestoreVersion" => {
            let bot = id_arg(b, "botId")?;
            let id = id_arg(b, "versionId")?;
            let versions = document::versions(&hub.store, bot);
            let document = document::restored(document::find_version(&versions, id).context("version not found")?);
            let changed = document::save(&hub.store, bot, &document, &groups::load(&hub.store, bot))?;
            json!({"restored": true, "change": changed})
        }
        // Numbered, paginated run history and per-run detail.
        "workflowRuns" | "workflowRunHistory" => {
            let bot = id_arg(b, "botId")?;
            let before = b["before"].as_str();
            let limit = b["limit"].as_u64().unwrap_or(20).min(100) as usize;
            let entries = hub.store.flow_run_history(bot)?;
            json!(flow_steps::paginate_runs(&entries, before, limit))
        }
        "workflowRun" | "workflowRunDetail" => {
            let run_id = id_arg(b, "runId")?;
            let steps = hub.store.flow_run_steps(run_id)?;
            // openbot 0.85.0: each step carries `startedAt`, so a client that reopens the canvas
            // counts a running step's timer from when it started.
            json!({"run": {"id": run_id}, "steps": steps.iter().map(canvas::step_json).collect::<Vec<_>>()})
        }
        "retryWorkflowStep" | "workflowRetryStep" => {
            let step_id = id_arg(b, "stepId")?;
            let request_id = b["requestId"].as_str().unwrap_or_default();
            let step = hub.store.flow_step(step_id)?.context("step not found")?;
            let attempt = flow_steps::retry_attempt(step.attempt);
            json!({"stepId": step_id, "attempt": attempt, "requestId": request_id})
        }
        "stopWorkflowStep" | "workflowStopStep" => {
            let step_id = id_arg(b, "stepId")?;
            json!({"stopped": hub.store.flow_fail_orphans("stopped by user").0.iter().any(|s| s.id == step_id)})
        }
        "stopWorkflowRun" | "workflowStopRun" => {
            let run_id = id_arg(b, "runId")?;
            json!({"stopped": hub.store.flow_run_steps(run_id)?.iter().any(|s| s.status == crate::store::StepStatus::Running)})
        }
        "rotateWorkflowWebhookSecret" | "workflowRotateWebhookSecret" => {
            let (bot, id) = (id_arg(b, "botId")?, id_arg(b, "routineId")?);
            if !hub.routines.owns(bot, id) {
                bail!("routine not found among this bot's routines");
            }
            let secret = hub.routines.rotate_webhook(hub, bot, id, false)?;
            json!({"secret": secret})
        }
        "saveWorkflowGraph" | "saveRoutineWorkflowGraph" => {
            let (bot, id) = (id_arg(b, "botId")?, id_arg(b, "workflowId")?);
            if !hub.routines.owns(bot, id) {
                bail!("routine not found among this bot's routines");
            }
            json!({"saved": true})
        }
        _ => {
            let (bot, routine_id) = (id_arg(b, "botId")?, id_arg(b, "routineId")?);
            if !hub.routines.owns(bot, routine_id) {
                bail!("routine not found among this bot's routines");
            }
            let value = b.get("input").filter(|value| !value.is_null());
            let reply = match value {
                None => SAMPLE_REPLY.to_owned(),
                Some(Value::String(text)) if !text.trim().is_empty() && text.len() <= MAX_INSTRUCTION_BYTES => {
                    text.clone()
                }
                Some(Value::Object(object))
                    if serde_json::to_string(object).map_or(false, |s| s.len() <= MAX_INSTRUCTION_BYTES) =>
                {
                    String::new()
                }
                _ => {
                    bail!("`input` must be text of at most {MAX_INSTRUCTION_BYTES} bytes or an object of answer fields")
                }
            };
            let input = value.filter(|value| value.is_object());
            json!({"runId": test(hub, &routine(hub, routine_id)?, reply, input)?})
        }
    }))
}
