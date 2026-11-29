# Routine flows

A routine can pass its result on. When the routine's bot answers, a **link** hands that answer to
another bot, with an instruction of its own ("summarize this", "translate it"), and that bot's
answer can go on to a third. A flow lives *inside one routine*: the routine's own bot starts it,
and each bot that takes part in a run leaves a **step**. The host runs it (`host/src/routines/flow/`);
the clients only show it and send intents. The design is ported from Openstark's routine flows
(`routine-flows-v1`) with Codync's vocabulary (bot, not agent); no code was copied.

Flows are built by talking to the bot ("when the digest is ready, give it to Ada to translate"),
from the graphical canvas of the desktop and phone apps, or in the terminal UI (`f` on a routine).

## Model

| Thing | Fields |
|---|---|
| **Link** | `id`, `routineId`, `fromBotId`, `toBotId`, `name` (≤ 200 chars, empty = no name), `instruction` (≤ 8000 bytes, may be empty), `model` (`null` = the target bot's own), `modelOptions` (that model's settings, e.g. `effort`), `createdAt` (ms) |
| **Step** | `id`, `runId`, `botId`, `deliveryId` (the bot request that carried the input; `null` for the routine's own bot), `input`, `output` (`null` until it replies), `status`, `error`, `files` (the pictures or clips a media step made), `createdAt`, `updatedAt` |
| **Step status** | `queued` (message posted, agent has not taken it), `running`, `succeeded`, `failed`, `skipped`, `cancelled` |
| **Media step** | `id`, `routineId`, `name` (≤ 200 chars, empty = no name), `kind` (`image`/`video`), `model`, `prompt`, `aspect`, `batch` (1–4, default 1), `duration`, `resolution`, `voice`, `transparent`, `createdAt`, `updatedAt`; node key `media:<id>` (see [media](media.md#routine-flow-steps)) |
| **Position** | `nodeKey` (`routine:<id>`, `bot:<id>` or `media:<id>`), `x`, `y` (numbers, at most ±1 000 000) |
| **Group** | `id`, `name` (≤ 120 chars), `members` (node keys, each in at most one group), `collapsed` (folded into a stack card), `x`, `y` (card position) — drawing only, never changes what runs |

A **canvas** belongs to a bot and holds every routine it owns or that passes through it, the links of
those routines, where the nodes sit, the bots **placed** on it before any link reaches them, and the
**groups** of nodes drawn together. Groups are ported from OpenBot 0.74.0 but use Codync's model:
a group bundles canvas nodes, it is not a workflow of its own.

## Grouping nodes

Select several nodes (click with Ctrl/Cmd or Shift held to add them), press **Group** (Ctrl/Cmd+G) and
give the group a name. A group has **one port per distinct output kind** of its members — a bot's
*Reply*, a picture step's *Picture*, a clip step's *Clip*. A line drawn from one of those ports
reaches every member of that kind. Links from several members to the same node are drawn as **one line
with a count**, not a tangle of lines. Drag a group card to move its members with it.

Press **Collapse group** (or double-click its card) to fold the members into a **stack card** that
previews the pictures it holds; double-click the card to open it again. **Ungroup** (Shift+Ctrl/Cmd+G)
ends the group but leaves every node and link in place — a group never changes what a routine runs.
Pasting or dropping two or more files on the canvas makes one picture step per file, all in a single
new group. An older host or canvas with no groups simply shows the nodes ungrouped.

On the desktop each open workflow is a **tab** in the flow view's title bar, ported from OpenBot nightly's workflow tab mode. Tabs reuse the shared `TabStrip`: click to open, double-click to rename the workflow inline, drag to reorder, and middle-click or the tab's menu to close it, its siblings or every tab to its right. The open tab list and order live in the device pref `openWorkflowTabs` (workflow ids only); a tab whose bot is working, or whose canvas has a step running, shows its running state.

The **All workflows** menu lists every workflow with its folder and can make, rename or delete a folder and move a workflow into a folder or out of it. Folders belong to the computer, not the device (the host owns them): `workflowFolders` reads `{revision, folders: [{id, name}], placement: {workflowId: folderId}}` and `workflowFolderApply` takes one `{action}` body — `create` (`id`, `name`, optional `workflowIds`), `rename` (`folderId`, `name`), `delete` (`folderId`) or `place` (`workflowIds`, `folderId: null` takes a workflow out of its folder). An older host without these methods simply shows every workflow unfiled. A tab's workflow id is its bot id (one canvas per bot); the host files **routine ids**, so the menu lists each routine with the bot whose tab opens it. Folders are navigation only — a flow's links and steps never change.

The host keeps that snapshot in one bounded kv blob (`workflowFolders`) stamped with the global rev, so every computer client reads the same tree and catches up when it moves. It enforces at most 200 folders with unique names of at most 80 characters, 10,000 placements and 1,000 workflows in one action, checks ids, names and action keys strictly, and drops the placement of any workflow deleted from the routine registry on load and before an apply. A `create` may file its `workflowIds` as it makes the folder, `place` moves several workflows at once (a `null` folder files them in "All workflows"), and a `delete` removes that folder's placements too. The optional `folders` field of `routineFlowCanvas` is omitted on an older canvas with no folder blob.

A video step's **Length** menu lists the lengths its model declares. When the model declares more
than one, **Custom** opens a slider over the range those lengths span (the smallest to the largest,
one second per step), so the step can make a clip of exactly that length. The value is saved with the
step; a host that doesn't know Custom keeps the short list.

A picture or clip step's **Batch** (1–4) makes that many results in one run. It is saved on the media
node with the other settings (`batch` on `updateRoutineFlowMedia`); only 1–4 count, and an older host
that omits it makes one. When the host sends a price (`batchCredits.credits` on the model, or `price`
on its `mediaModels` answer), the Run button shows price × batch and the number of results; a
subscription model with no price shows no amount. The result area shows up to four results from the
host's per-result states: pending ones keep spinning with their progress, failed ones show the host's
own error and a **Retry** button priced for one result, and the finished files share one set of
thumbnails whose prev/next arrows walk every result. The states are optional on the wire, so an older
step with one status and one file list still shows as a single result.

The model button follows the host's availability flag: when a saved model is marked unavailable, its
button keeps the model's name and shows "Model not available", a run reaching it stops with the host's
error ("The model of this step is not available"), and the picker lists only available models while
the saved one stays visible with its marker so it can be replaced. The media switch-all change needs
no other UI beyond this flag.

## Collaborative edits

When two people edit the same canvas, the host merges their changes field by field instead of letting the last save win: a save carries the revision the person started from, the host finds that document in a short stamped history (`routineflow.docs.<botId>`), and a pure three-way merge (`host/src/routines/flow/merge.rs`) folds the nodes, links, step settings and groups together. An entry only one person changed is always kept; two different versions of one entry — or a change against a removal — are reported as conflicts with both versions, and `saveRoutineFlow` stores the merge as pending until `resolveRoutineFlowConflict` is called once per choice with `local` or `incoming` (the merged groups are written to the canvas in the same transaction). A person editing alone sees no difference, an edit that folded in quietly shows "someone else edited this", and an older canvas whose revision is no longer in the history is saved as-is with no base. A merged save also writes the merged positions, links and media steps back to the runnable flow, so the next canvas reload shows them under the same rev as the groups. A conflict nobody chooses within
seven days is dropped on the next load along with its snapshots, so an abandoned merge cannot hold a canvas
to a stale base; resolving a conflict saves it again and restarts that window. Saving the canvas's groups
reports `routine_flow_grouped` (no document data) — see [analytics events](../reference/analytics-events.md).

## Format version, pause and portability

Workflows carry a **format version** (`formatVersion` on the canvas, currently 1). An older client
reads a newer workflow as read-only and never changes its steps or settings; when it saves, the host
restores the settings it left out, so they survive that save and a transfer between computers. A
save that introduces a setting this host does not know is refused with an "update required" message
instead of being silently dropped (`host/src/routines/flow/format.rs`).

A workflow can be **paused** (`pauseRoutineWorkflow` / `resumeRoutineWorkflow`). While paused no
schedule, webhook, chat mention or GitHub event starts its flow, an occurrence that came due is
skipped, and the canvas card shows `paused: true` with a Resume action in the clients. A person can
still test it or run it from a step; those manual starts are never blocked. Pausing also cancels a
flow already running. `duplicateRoutineWorkflow` copies the routine, its links, media steps, answer
specs and output template into a new **paused** copy, so the copy cannot fire from the original's
triggers before it is ready. The pure decisions live in `host/src/routines/flow/pause.rs`.

One workflow can be written to an **`openbot.workflow` file** and read back on this or another
computer (`exportRoutineWorkflow` / `importRoutineWorkflow`, `host/src/routines/flow/portable.rs`).
The file holds the steps, notes, asset files and the schedule's time zone. Agents and channels go
in **by name**: an import requires a chosen id for each name (`names`), and connections and media
accounts are absent because they belong to a computer and must be reconnected. A workflow with a
secret in a step is not exported and the refused steps are named; a file with a secret is refused on
import too. A file from a newer editor is refused with "update required" and the step kinds this
version does not know. An imported workflow always starts paused; importing over an existing
routine (`replaceRoutineId`) keeps settings that were saved locally but left out of the file.

Trigger fields and output templates complete the step path: a schedule publishes `weekday` and
`local_date`, GitHub publishes all 24 typed fields of OpenBot's `ipc-workflow-trigger-fields.ts`
(`repository`, `actor`, `action`, `number`, `pull_request`, `url`, `title`, `body`, `author`,
`state`, `labels`, `label`, `assignee`, `reviewer`, `comment_*`, `review_*`, `check_conclusion`,
`check_app`, `head_branch`), and Discord/Telegram/Slack publish `text`, `author`, `author_id`,
`message_id`, `channel`/`chat`, their ids, `server`/`workspace` and `thread_id` (`trigger_fields.rs`).
They are checked answer values, so a condition
such as `author = ana` works in a check step with no model before it, and the fields fill `{{name}}`
in a step's instruction. An output step can send its own message in place of its input; `{{name}}`
in the message, `title`, `labels` and `person` takes a field from an earlier step or the trigger,
and the rendered title is what a notification shows (`output_template.rs`, `setRoutineFlowOutput`,
`workflowOutputNotification`). These fields are optional on the wire and in storage, so an older
host or client keeps working unchanged. When a run reaches such a Notification output — or waits on
the user before a retry — the host sends a phone alert through the same push path as any other
result: the pure `workflow_push(text, kind)` decision trims and bounds the card text into the sealed
alert body (`host/src/routines/flow/output_template.rs`, `host/src/routines/runner.rs`, OpenBot
0.78.0). Analytics only ever sees the alert kind, never the card text.

## Event triggers (OpenBot 0.70.0)

The host owns the trigger decisions; pure functions in `host/src/routines/events.rs` are shared by
the editor, the receive paths and their tests.

- **GitHub.** A trigger saves one of OpenBot's 12 events (`issue.opened`, `issue.closed`,
  `issue.labeled`, `pr.opened`, `pr.updated`, `pr.reviewRequested`, `pr.reviewSubmitted`,
  `pr.checksFailed`, `pr.merged`, `comment`, `mention`, `assigned`) or `*`, with the four filters
  `notBot`, `firstTime`, `title` and `branch` beside Codync's older `repo`/`sender`/`conclusion`.
  The signed GitHub webhook already handled by `routines::hooks` is the ingress: `hooks::event`
  normalizes it, and `github_aliases` maps both the raw GitHub spelling and the canonical one onto
  the same delivery, so workflows saved by older clients keep firing. `github_trigger` decides
  whether an event and its filters match; `delivery_reason` adds the skip reasons `filter`, `self`,
  `chain`, `offline` and `refused` in that order. A chain is three runs on the same item in ten
  minutes. Every delivery is recorded in a bounded history of 50 rows on the routine card
  (`githubDeliveries`): the item, time, outcome (`started`/`waiting`/`skipped`), reason and run id,
  never the event body. `runWorkflowWithLastEvent` replays the last normalized event into a new run.
- **Discord, Telegram and Slack.** The generic `Trigger::Event` receive path matches a mention by
  connection (guild/workspace/chat), channel (empty means any), Discord author roles (empty means
  any) and a text filter. `chat_trigger_match` is the pure decision; Telegram and Discord group
  mentions, Slack `app_mention` and private Telegram mentions all call `receive_chat_event`. Slack
  has no author filter because the host has no people catalog. A channel-limited Discord trigger
  does not start for a mention in a thread of that channel: the ingress names the thread, not the
  parent. The matched mention starts one run per trigger with a stable delivery id; if every node
  that matched skipped (busy, paused or refused) the host adds the platform's failed reaction
  (❌ Discord, 👎 Telegram, `:x:` Slack). `chatDeliveries` shows the bounded history; message text is
  never stored there or sent to analytics.
- **Workflow webhook.** A workflow with a webhook trigger has its own URL and secret. Rotation is
  `workflowWebhookCredentials` with `rotate: true`: the new secret is returned once, the old one
  stops working at once, and the canvas never projects it (`webhook.hasSecret` is enough). Rotation
  reuses `Routines::credentials`, and `workflow_webhook` reuses the host's bearer/HMAC and Standard
  Webhooks verification (`hooks::authorized`, `sender_secret_ok`, `hooks::event`) rather than a
  second signature implementation. Signed deliveries are deduplicated by id with seven-day
  receipts (`workflowWebhookReceipts`), stored without the body. A body over 64 KiB is refused
  before a receipt is written. A workflow webhook has no test event; use `testRoutineFlow` instead.

Codync has no cloud relay route for GitHub, so a local delivery is always treated as online: the
`offline` reason is part of the pure decision and history contract but is not emitted by this host.
Workflows that a mention starts still hand that mention to the bound bot's own conversation; OpenBot
suppresses that conversation, which needs changes outside this slice (chat routing and history), so
it is deliberately left alone here.

## Workflow node kinds

Besides bots and picture/clip steps, a canvas can hold the workflow nodes of OpenBot 0.70.0. Each
is a bounded map of fields kept beside the flow (`host/src/routines/flow/nodes.rs`) and named by a
node key such as `llm:<id>`; the decisions that read them are pure and tested before an API or the
engine calls them.

- A **model step** (`llm`) runs a model with no bot of its own: `provider`, `model`, `effort`,
  `prompt`, `system` and a `answer` field spec. The host runs it through the same bot request path a
  hand-off uses, with the model and effort of the step, and checks the reply against its answer spec.
- A **condition** (`condition`) has a `check` and two routed outputs. Its edges carry `branch:
  "yes"` or `"no"` (`FlowLink.branch`); a run follows only the matching branch and records which
  one it took on the step. An edge from any other kind with a branch is refused on save.
- An **approval** (`approval`) pauses a run and posts a permission card in the owner's chat. The
  host method `decideWorkflowStep` takes `{stepId, approved}`; approval settles the card and wakes
  the waiting engine, which records the decision and continues the flow. The card shape is the one
  every client already uses for an approval.
- An **output** (`output`) carries a `target` (`notify`, `channel`, `file`, `github`, `discord`,
  `telegram`, `slack`, `chat-channel`) and an `action` (`comment`, `label`, `assign`, `review`,
  `close`, `react`, `post`, `reply`), with `emoji` for a reaction, `reason` for a close, `item`
  (`event`/`input`) and `labelsFrom` (`agent`/`list`). Notification, chat-channel and file targets
  are delivered by the host through its existing notice, output and shared-file paths; a connector
  target names the connector and is not claimed as sent. The pure `output_action` decision checks
  every value, and `setRoutineFlowOutput` accepts the same fields for the workflow's output step.
- **Annotations** (`text`, `prompt`, `note`, `shape`) are drawing only. They keep their position,
  `size` (width, height, font) and lock on the canvas but never become links or steps.
- An **asset** (`asset: {fileId}`) finds a shared file in the owner's chat and hands its name and
  file path to the next step on a text, image or file port.
- A **trigger node** (`trigger`) is projected on the canvas from the routine's triggers with their
  `event`, `filters`, `connectionId`, `placeId`, `roles`, `text` and `answer`, plus live
  `state.nextDueAt` and `state.webhookUrl`. The host owns the schedule; a saved node can only
  overlay the fields, never the state.
- An **image step** can add an exact `width`/`height` (64–4096), `firstFrame`/`lastFrame` step links,
  a `background` (`solid`/`transparent`), provider `options`, a `mode` and its `frames`,
  `references`, `videos` and `audios`. The pure `image_inputs` decision bounds them when the step is
  saved; a frame link is resolved to the file a finished step published before the model is asked.

The node methods are `createRoutineFlowNode`, `updateRoutineFlowNode`,
`removeRoutineFlowNode` and `decideWorkflowStep`. A merged canvas save keeps these nodes in one
bounded kv blob per routine, so they survive a collaborative edit and a transfer.

## Running a flow

A routine's card on the canvas shows **Run** while it has no run in flight and **Stop** while one is
queued or running: the host puts the live run's id in the routine's `running` field
(`Routines::list`), and Stop cancels the bot's turn, which is the run's turn. Ported from `OpenBot`
0.71.0, where Stop takes the place of Run now in the canvas top bar.

1. The routine's run ends (`Routines::complete`). A reply other than `(pass)` becomes the root step
   (`output` = the reply, `botId` = the routine's bot). A failed, interrupted or cancelled run records
   the root step that way and **skips** every bot the flow reaches.
2. Level by level (depth 1, 2, …) each bot of the flow gets a request through the **same road as
   `ask_bot`** (`chat/team/flow.rs`): the bot's actor queue, an exchange notice in its chat ("Routine flow ·
   name · from Ada"), the assignment ledger and the reply. The prompt carries the replies of the bots linked to
   it and the links' instructions. A flow needs no turn of the sending bot (the host sends it).
3. A bot with several inputs (a join) waits for all of them and gets them in one request. If some inputs
   failed, it runs with the ones that replied; if none replied, its step is `skipped`. A bot that replies
   `(pass)` succeeds with no output, so what hangs below it is skipped.
4. Each step has the **routine's run timeout**. A step that fails leaves its bot's step `failed` with the
   error, and everything that only depended on it is `skipped`.

Rules the host enforces:

- **No cycles**: connecting refuses a link that would close a loop, and running checks again (a loop in
  stored links skips the whole flow and logs an error).
- **Depth**: at most 5 hops from the routine's own bot; set `CODYNC_ROUTINE_FLOW_MAX_DEPTH` (1 to 16) in the
  host's environment to change it. Connecting counts what already hangs below the new link; running skips bots
  deeper than the limit.
- **Targets**: only a bot that takes requests like any other: not a group, not a terminal session
  (`external::is_external`), not hidden or deleted. The same check applies when connecting, when placing a bot and when running.
- **Media steps** are link ends like bots: a picture can be handed on, and a bot's reply can be handed
  to a step. A step's settings are checked against its model before it runs (frame, length, resolution,
  voice, transparency, and the backend that makes the kind). A step whose model id starts with
  `sunra-` runs through the installed, signed-in Sunra connector instead of an agent: the host spends
  that sign-in's credits, polls the job, and keeps the file like any other media step. Without the
  connector the step fails with a sign-in message; flows that use other models are unchanged. A
  `batch` of N makes N results through that same provider path, bounded at 4, and each result's
  status is saved on the step (`pending`, `succeeded`, `failed`) so a client can show progress and
  a Retry for a failed one; at most four files are kept. A model not in the catalog the service can
  make now stops the step with "The model of this step is not available" before any provider call,
  so it uses no credits. See
  [media](media.md#sunra) for the model list, credits and transfer rules.
- **Connecting rules** (`graph.rs`): not to itself, never into the routine's own bot, only from a bot the flow
  already reaches, no duplicate link between the same two bots, no loop, no deeper than the limit.
- **A link applies to runs that began after it was made.**
- **Idempotent**: a bot has at most one step per run (`UNIQUE(run_id, bot_id)`), so running the same run again
  adds no steps and sends nothing twice. Only the newest 50 runs of a routine keep their steps.
- **Cancelling**: deleting the routine, deleting the bot, disconnecting a link or the owner bot's *Stop* cancels the
  routine's running flows. The step in flight ends `cancelled` and the rest are skipped.
- **Restart**: steps still `running` when the host starts fail with "The host restarted while this step was running",
  and the bots of a cut-short flow that never got a step are `skipped` (`recover.rs`). The flow is not resumed.
- **Disconnecting** a link does not remove links that hang below it; they stay but are not reached until the
  flow reaches them again.

A step's menu can start a **run from this step**: the host begins a new run there, recording the stored answers
and settings of the steps before it (and reusing picture answers as given) instead of asking those bots again; it
re-runs only the chosen step and what hangs below it. Each step now also keeps the prompt, model, options and
inputs it actually ran with, so **Settings** shows what made a result and **Use these settings** puts them back
into the link or picture step for a rerun (older runs simply show no saved settings). A bot step shows its agent's
model as text — set a model on the link for a different one, or add a picture/clip step for generated media — and
pictures connected to a step are handed on with an instruction to use them as given, or to stop with a clear
message if the model cannot read pictures. A schedule trigger adds its run time in UTC and its zone to the steps
that follow so a model can compute a time window. Duplicating a picture step keeps its settings and the links
that fed it, and selects and raises the copy; an empty canvas shows a sample workflow and **New workflow**.

## Reading and naming steps

Select a step and click its title to give it a **name** (Enter or blur saves, Escape cancels). The name is
stored on the link that reaches a bot step, or on the media node itself, with `#[serde(default)]`: an older
flow has no name and reads as unnamed. It shows on the card, in the run status list, in canvas search and in
`list_routine_flow`, and it is used when a step is named in the text handed to the next bot. An empty name falls
back to the step type. On the desktop this is a small inline editor on the card; the host method
`renameRoutineFlowStep` is the only writer.

While a bot step runs, its card shows the bot's live **activity**, the step before it and how many steps are
done. These come from the bot's status/activity and the run's step statuses already sent to clients — no new
polling — and the card reserves a fixed height so changing text never resizes it. Selecting a picture or clip
step opens a **composer** under its card with the description, the pictures connected to it, the model, its
settings and **Run** in one place; it reuses the inspector's shared controls and the saved step settings.

A card's output **port** keeps a soft tint of what its visible line carries — text, a picture or a file — using
the theme's own semantic colour tokens; a port with no line stays grey. A step's result shows the **newest file**
as soon as a run ends; round thumbnails (with a thin ring coloured from the result and a blurred backing) walk
the older files of that step, and the arrows do the same. A new run starts on its newest file again,
so a file clicked earlier is never left showing as the current result. A result still being made shows a spinner,
not an empty result.

Other fixes from the same nightly apply to the desktop canvas: files pasted or dropped into a flow land in the
middle of the visible canvas instead of a far-off saved position; the empty-workflow message floats over a live
canvas rather than replacing it, so drawing, pan and paste clicks pass through; and a click on the canvas moves
focus there, so Backspace deletes the selected steps instead of acting on the title-bar tab. Opening another
workflow shows a spinner until its canvas arrives, so an open canvas is never mistaken for an empty one.

## Host API

All methods use the usual authenticated API (`POST /api/<method>`) and the E2E channel with a device that has the
`control` scope: the same access as `routines`. Changes are `rev`-stamped and reach every client through events.
Request bodies are JSON objects; ids are 1 to 200 characters; unknown or invalid input answers `400` with
`{"error": "..."}`.

| Method | Body | Answer |
|---|---|---|
| `routineFlowCanvas` | `botId` | Canvas (below) |
| `saveRoutineFlowPosition` | `botId`, `nodeKey`, `x`, `y` (node must exist) | `{"ok": true}` |
| `removeRoutineFlowPosition` | `botId`, `nodeKey` (a `bot:` key also unplaces the bot) | `{"ok": true}` |
| `placeRoutineFlowBot` | `botId`, `placedBotId`, `x`, `y` | `{"ok": true}` |
| `connectRoutineFlow` | `routineId`, `fromBotId`, `toBotId`, optional `instruction` | `{"link": Link}` |
| `disconnectRoutineFlow` | `linkId` | `{"ok": true}` |
| `updateRoutineFlowLink` | `linkId`, `instruction`, optional `model` and `modelOptions` (absent keeps, `null`/`{}` clears) | `{"link": Link}` |
| `addRoutineFlowMedia` | `routineId`, `kind` (`image`/`video`) | `{"media": MediaStep}` |
| `updateRoutineFlowMedia` | `mediaId` and any of `prompt`, `model`, `aspect`, `batch` (1–4), `duration`, `resolution`, `voice`, `transparent` | `{"media": MediaStep}` |
| `removeRoutineFlowMedia` | `mediaId` | `{"ok": true}` |
| `saveRoutineFlowGroups` | `botId`, `groups` (the whole list of Groups; every member must name an existing node) | `{"ok": true}` |
| `saveRoutineFlow` | `botId`, `baseRev`, `document` (`nodes`, `links`, `settings`, `groups` as id → version maps, optional `rev`) | `{"saved": document, "merged": bool}` or `{"conflicts": [...], "document": merged}` |
| `resolveRoutineFlowConflict` | `botId`, `field`, `key`, `choice` (`local`/`incoming`) | `{"saved": document}` or the remaining `{"conflicts": [...], "document": merged}` |
| `testRoutineFlow` | `botId` (the routine's owner), `routineId`, optional `input` | `{"runId": "flow-test-…"}` |
| `runRoutineFlowFromStep` | `botId`, `routineId`, `nodeKey` (`bot:` or `media:`) | `{"runId": "flow-step-…"}` |
| `renameRoutineFlowStep` | `botId`, `routineId`, `nodeKey` (`bot:` or `media:`), `name` (≤ 200 chars, empty clears) | `{"ok": true}` |
| `workflowFolders` | — | `{revision, folders: [{id, name}], placement: {workflowId: folderId}}` |
| `workflowFolderApply` | `action` (`create` with `id`/`name`/optional `workflowIds`; `rename` with `folderId`/`name`; `delete` with `folderId`; `place` with `workflowIds`/`folderId`, `null` = out of folder) | the new snapshot |
| `setRoutineFlowAnswers` | `nodeKey` (`''` = trigger), `answer` and `check` text | `{"ok": true}` |
| `setRoutineFlowPaused` | `routineId`, `paused` | `{"ok": true}` (the older host's `pauseRoutineWorkflow` / `resumeRoutineWorkflow` take `botId`, `routineId`) |
| `exportRoutineFlow` | `routineId` | `{"name": "…", "content": "…"}` (the file) or `{"secrets": ["…"]}` (steps to change first); the older host's `exportRoutineWorkflow` also takes `botId` and answers `fileName`, base64 `file`, `workflow` |
| `importRoutineFlow` | `{"action": "apply", "name", "content", "agents": {name: id}, "channels": {name: id}}` | `{"ok": true}`; the older host's `importRoutineWorkflow` takes `botId`, `name`, `file` and one `names` map of names to ids |
| `pauseRoutineWorkflow` / `resumeRoutineWorkflow` | `botId`, `routineId` | `{"routineId": "…", "paused": bool}` |
| `duplicateRoutineWorkflow` | `botId`, `routineId`, optional `name` | `{"routineId": "…", "paused": true}` |
| `exportRoutineWorkflow` | `botId`, `routineId` | `{"fileName": "openbot.workflow", "formatVersion": 1, "file": base64, "workflow": …}` |
| `importRoutineWorkflow` | `botId`, `file` (base64 or JSON), `names` (name → id), optional `name`, `replaceRoutineId` | `{"routineId": "…", "paused": true, "names": …, "assets": [name…]}` |
| `setRoutineFlowOutput` | `botId`, `routineId`, optional `message`, `title`, `labels`, `person` (each ≤ 2000 chars) | `{"output": OutputTemplate}` |
| `workflowOutputNotification` | `botId`, `routineId`, optional `input`, `fields` (name → text) | `{"message": "…", "title": "…", "labels": [], "person": null}` |
| `workflowWebhookCredentials` | `botId`, `routineId`, `rotate` (optional bool) | `{url, localUrl, connected, needsAccount, hasSecret, usesSenderSecret, key}`; `key` is null unless `rotate` is true |
| `workflowWebhookReceipts` | `botId`, `routineId` | `{"receipts": [{deliveryId, receivedAt, reason}]}` (seven days, no bodies) |
| `workflowGitHubHistory` | `botId`, `routineId` | `{"deliveries": [{id, event, item, receivedAt, outcome, reason, runId}]}` (newest 50) |
| `workflowChatHistory` | `botId`, `routineId` | `{"deliveries": [{source, connection, channel, messageId, receivedAt, outcome, reason, runId}]}` (no message text) |
| `runWorkflowWithLastEvent` | `botId`, `routineId` | `{"run": Run}` replaying the newest GitHub or chat event |

`testRoutineFlow` doesn't run the routine: it starts the flow as if the routine's bot had just replied with `input`
(a sample sentence by default), so a link can be tried without spending a run. Its steps carry the returned
`runId`. Run the routine itself with `runRoutine`.

**Canvas** (`routineFlowCanvas`):

```json
{
  "botId": "…", "rev": 123, "formatVersion": 1,
  "routines": [{
    "routine": { "id": "…", "botId": "…", "name": "…", "instruction": "…", "triggers": [], "enabled": true,
                 "timeoutSeconds": 3600, "lastError": null, "triggerDescriptions": [], "nextRunAt": 1730000000000,
                 "createdAt": 0, "updatedAt": 0 },
    "recentRuns": [ /* the newest 10 routine runs, newest first, as in `routines` */ ],
    "upcomingRuns": [1730000000000],
    "steps": [ { /* … */, "files": [ { "id": "…", "name": "…", "size": 0, "sha256": "…" } ] } ],
    "stepSettings": { /* step id → the settings and inputs it ran with; absent for older runs */ },
    "paused": false,
    "output": { "message": null, "title": null, "labels": null, "person": null },
    "triggerFields": [ { "name": "title", "step": "", "icon": "bolt", "type": "text", "values": [] } ],
    "githubDeliveries": [ { "id": "…", "event": "issue.opened", "item": { "repository": "o/r", "number": 7, "pullRequest": false, "title": "Hi" }, "receivedAt": 0, "outcome": "started", "reason": null, "runId": "…" } ],
    "chatDeliveries": [ { "source": "slack", "connection": "T1", "channel": "C1", "messageId": "1712.0004", "receivedAt": 0, "outcome": "skipped", "reason": "busy", "runId": null } ],
    "webhook": { "url": null, "localUrl": "http://127.0.0.1:…/hooks/routines/…", "connected": false, "hasSecret": false, "usesSenderSecret": false }
  }],
  "links": [ { "id": "…", "routineId": "…", "fromBotId": "…", "toBotId": "…", "name": "", "instruction": "", "model": null, "modelOptions": {}, "createdAt": 0 } ],
  "mediaNodes": [ { "id": "…", "routineId": "…", "name": "", "kind": "image", "model": "gpt-image", "prompt": "…", "aspect": "1:1", "batch": 1, "duration": 6, "resolution": "480p", "voice": null, "transparent": false, "createdAt": 0, "updatedAt": 0 } ],
  "positions": [ { "nodeKey": "routine:…", "x": 0.0, "y": 0.0 } ],
  "placedBotIds": ["…"],
  "groups": [ { "id": "g1", "name": "Pictures", "members": ["media:…", "media:…"], "collapsed": false, "x": 0.0, "y": 0.0 } ]
}
```

`upcomingRuns` are the next fire times in the next 7 days (at most 400; empty for a paused routine — see
`paused` — or for a webhook or watch routine). All times are Unix milliseconds.

**Event**: `{"type": "routineFlow", "rev": N, "botIds": ["…"]}` — the canvases of these bots changed (a link, a
step, a position, a placement); fetch `routineFlowCanvas` again. The event carries no data on purpose: a client
that doesn't know it can't be broken by a new field, and one that does always reloads. Catch-up (`/events?since=`)
holds one such event for every bot whose canvas changed after `since`, in rev order. Clients must never skip it.

## Bot tools

The built-in `routines` MCP server has three more tools, scoped to the bot's own routines:
`link_routine_bots` (`routineId`, `toBotId`, optional `fromBotId` and `instruction`), `unlink_routine_bots` (`linkId`,
or `routineId` + `toBotId`) and `list_routine_flow` (optional `routineId`), whose links and media steps carry each
step's `name` so an agent reading the flow sees the names. The server's instructions tell the bot when to use them
(see [Routines](routines.md#conversational-setup-and-tools)). An agent with its own automation tool (OpenCode) is
told to call `automation_intent` with a timed or repeated request and, when it is a schedule, save a Codync routine
so the work is visible in Routines; listing, pausing or deleting old automations still goes through the automation
tools (`host/src/routines/mcp.rs`, OpenBot 0.78.0).

## Storage

SQLite tables `routine_flow_links`, `routine_flow_steps`, `routine_flow_positions` and `routine_flow_placed`
(`host/src/store/flows.rs`, `flow_steps.rs`), with indexes by routine, owner bot, target bot and step status.
A bot's groups live in the kv blob (`routineflow.groups.<botId>`, written and validated by
`host/src/routines/flow/groups.rs`), so an older canvas without the field reads as ungrouped.
Routines themselves live in the `routines.v1` JSON blob, so the cascade is explicit: deleting a routine
(`flow::forget_routine`) or a bot (`flow::forget_bot`, also at startup for deleted bots) removes its links,
steps, positions and placements in one transaction. Each change stamps a global `rev` and records it per bot in
`kv routineflow.rev.<botId>`.

## Compatibility

Only methods, an event type and fields were added: `minApp` and `minHost` do not change, and older apps and hosts
ignore the new method names and `routineFlow` events (the TUI and apps skip unknown event types by design).

## Screens

In each client, a bot's routines screen has a **List | Flow** selector. Flow shows the canvas of that bot: routine, bot and media nodes, a fixed dashed edge from each routine to its own bot, link edges, saved positions (nodes never moved sit in automatic columns by depth), and each bot's latest step status (icon and words, never colour alone). A **list** of the same flow is the keyboard and screen-reader equivalent (and the phone's default with TalkBack on or on narrow screens). Both open the same inspector: a routine (pause/resume, test, add a picture or clip step, latest steps, run history), a bot (hand its reply on to…, remove if placed by hand), a media step (description, model, frame and a video's length, resolution and voice, transparency, save, remove, hand its file on to…, which also hands on to bots) or a link (instruction, model and its options, disconnect). States: loading, no routines, not connected, no runs yet, error with retry, offline (read-only) and a host without the methods (the canvas says to update Codync there). The desktop rail's **Bot canvas** button opens the selected bot's flow in the same large sheet.

- **Desktop** (`apps/desktop/src/renderer/views/routines/flow/`, model `lib/routine-flow.ts`, state `store/routine-flow-store.ts`): hand-written pan/zoom/drag; connect by dragging from a bot's dot onto another bot, or from the inspector. Choosing **Flow** opens the canvas in a large sheet (the details column is too narrow for a graph); the same canvas can be reopened from its expand button. A routine card shows the next seven days as seven tick columns and its newest runs as status dots, with a play button that tests the flow (disabled until a bot is linked). Multi-select and Ctrl/Cmd+G group nodes (one port per output kind, counted lines, a collapse/expand stack card, Shift+Ctrl/Cmd+G to ungroup); a video step's Length menu has a Custom slider over the model's declared range. Groups are desktop-only drawing state: the phone and terminal clients keep showing the ungrouped nodes and links.
- **Android** (`RoutineFlow*.kt`, model `core/RoutineFlow.kt`): pan, pinch and node dragging; connect from the bot's detail sheet; the same week strip, run dots and play button on a routine card.
- **Terminal** (`f` on a routine): the chain as rows; same words (Running, Succeeded, Failed, Skipped, Cancelled).
- **iPhone**: not built yet, so routine flows and their media steps are read and edited on the other clients.

The clients pre-check the connect rules (`connectProblem`, same wording as the host) and the host stays the authority.

## Trying it

See [Testing routine flows](../guides/routine-flows-testing.md).

## Typed step answers

A step can declare the fields it answers with and the next step can name them in its instruction or test them
in a check. Set them with `setRoutineFlowAnswers` (`answer` / `check` text, `nodeKey` omitted for the trigger),
with the `answer` / `check` arguments of `link_routine_bots`, or with the canvas's `answerSpecs`. An answer line is
`name: type`; `int` and `integer` mean whole numbers, `number` accepts a JSON number or decimal text (not `0x10`),
`list` needs a JSON list, `yes/no` takes a flag, and a choice is `one of high, low`. A trailing `?` makes a field
optional. Examples: `count: int; tags: list; priority: one of high, low; note?: text` (one line or `;` per field). A check joins tests with
`and` / `or` (`count > 2 and priority = high`), and an instruction can use `{{count}}`. These rules are ported from
OpenBot nightly's workflow answers.

- Values are strict: a reply with no JSON object, a wrong-cased or unknown field name or a wrong type is a problem.
  An agent step gets one more turn with the problem; the JSON-object fallback still works. A webhook body refuses a
  field name that differs from a declared one in case, but lets other sender keys through. A list reaches the next
  step as JSON; an approval-style answer is shown as plain `name: value` text. An apostrophe in a word (`it's`) no
  longer hides the `and` / `or` after it.
- Steps fail closed: using a field whose only supplier failed, was stopped or was skipped fails with a clear error;
  so does a `{{name}}` or check field that no earlier step gives. A check on a missing value is false, also for `!=`.
  The fields and the webhook rules are frozen when a run starts, so a later edit cannot change a retry's checks.
- Starting a flow with a JSON input checks it against the trigger's answer fields and refuses a wrong or missing
  field; a start with no input is unchanged. "Run from this step" refuses to reuse an answer from a step that
  failed or stopped most recently.
- The canvas shows `answerProblems` for a field not supplied on every path into a step (the other condition branch,
  another trigger, the first pass of a loop) and for two steps that can give one field in the same run. Mark the
  field optional or give it on every path; new links that make a field ambiguous are refused. Older saved flows run
  as before.
- An agent in a step with answer fields is asked to call the `workflow_answer` tool with `{"answer": {...}}`. The
  tool checks the answer before it returns so the agent can correct it in the same turn, and keeps a valid answer
  for the step. A Claude model step is given the exact JSON schema of its answer, so it needs fewer retries.

The validators live in `host/src/routines/flow/answers.rs` and `answer_paths.rs` and are called from the engine's
step/run/answer path, the flow API and the flow tools.

## Loop rounds, queued steps and result rows (OpenBot 0.77.0)

- **One run per round.** A workflow loop runs each of its steps once per round. The pure decisions in
  `answer_paths.rs` hold back a later step's previous-round answer until it has run again in this round,
  so a step that reads both an earlier and a later step cannot run too soon and then a second time. The
  engine calls them on the graph of every real step; tests use a synthetic loop graph. Stored flows are
  still acyclic, so a run here is a single round.
- **Queued.** An agent step is stored `queued` while its message is posted, and becomes `running` only
  when the hand-off reaches the agent's queue. A message that never starts is settled or failed like a
  running one; a media step starts `running` because it makes its own file. The desktop canvas and
  inspector show **Queued** with the existing status styling; other clients keep their current labels
  until they port the new status.
- **Run one step** refuses a predecessor's stored answer when that predecessor failed or was stopped
  most recently, and answers with "Run that step again first" (`stale_seed_problem`, wired into
  `runRoutineFlowFromStep`).
- **Result rows.** A step with answer fields shows each field on its own row with real line breaks instead
  of one line of raw JSON with `\n` in it (`answerResultRows` in `lib/routine-flow.ts`). **Copy result**
  still copies the raw JSON.

## Typed field editing on the desktop

A step's prompt, task, question, message, instruction or image description shows each `{{name}}` as a chip.
Backspace removes the whole chip; a chip the host reports a problem on uses the warning colour and explains the
problem on hover. The saved text is still `{{name}}`, so copy, paste and older hosts are unchanged. Typing `{{`
(or a single `{`) opens a one-line field list of what earlier steps and the trigger give: the step's icon, bold
typed letters, prefix matches first, the field's choices or type, and "No matches" when nothing agrees. Arrow keys
move, Enter or Tab inserts, and Insert field opens the same list with the giving step on every row. After a single
`{`, Enter stays a new line until a letter or an arrow is used, so JSON and code stay easy to type. The step's
Answer fields and Check controls live in its toolbar, in a popover; Answer fields shows one row per field (type
glyph, name, values, "Add field", remove on hover) and keeps the host's `name: type` text, including lines the rows
cannot show.

The editor refuses a setting value the host's `nodeRegistry` does not know and shows the allowed values. A step
setting from a newer version (a name the registry has never seen, or a canvas `formatVersion` above this client's)
makes the whole workflow read-only, so a save cannot change that step; a manual run still works.

## Pause, duplicate and portable workflows

The workflow menu offers **Pause**/**Resume**, **Duplicate**, **Export** and **Import workflow**. A paused workflow
starts from no schedule, webhook, mention or GitHub event, but a manual run still works; the canvas shows **Paused**
with a **Resume** button, and Duplicate makes a paused copy. Export writes the steps, notes, files, answer/check
specs and output message to an `openbot.workflow` file; a step holding a secret blocks export until it is changed,
and the message names those steps. Connections and media accounts are not in the file. Import asks which local
agent or channel each name in the file means (matched by name first, "Choose later" otherwise), lists what must be
connected again, and adds the copy paused. The interface reads the file's names on this computer and calls the host
with the chosen ids; a secret is never written to a file.

## Connection circles and renames

Connection hit targets stay usable when the canvas is zoomed out: `lib/v79.ts`'s `portScale` is applied
as a CSS variable on the flow layer, full size from 50% zoom and double below 25%. A duplicate size
helper was dropped in favor of the one already wired to the canvas. A rename opens the name dialog with
the current name selected, while a new name starts empty (`lib/rename-field.ts`, rendered by the
shared `NameDialog`); typing immediately replaces the old name.

The host also projects the saved document as `workflowGraph`: every stored node (including llm,
condition, approval, output and annotation kinds), its position, size and lock, plus typed links and
strokes. Unknown kinds arrive as locked placeholders, so a newer workflow is still drawn and never
rewritten by an older client. The canvas reads this graph directly; the runnable tables stay the
host's own.
