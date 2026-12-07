# Routines

A routine can also pass its result on to other bots: see [routine flows](routine-flows.md).

Routines belong to an agent bot and are usually created by talking to it ("I want
a routine that…"); the host gives the [lead bot](lead-bot.md) one of its own, *Check in*. Every agent receives the built-in `routines` MCP server. The Details page
of the bot's details (the desktop's details panel; the phones' details sheet, which tapping the
chat's title or a routine's notice opens) shows a compact list
(name, schedule, on/off switch). **+** opens the form for doing it by hand;
requests to the bot are typed directly in the chat. A row opens
the same form filled in, with delete and test run beside Save; the row's switch
pauses and resumes. Run results appear in the chat. The form is name, instruction, a **When to run** type (Schedule or Webhook, the two
Claude Code routines also offer besides GitHub events) and a run timeout. A schedule
picks how often it repeats (Hourly, Daily, Weekdays, Weekly, or Custom for a cron
written as five fields), the time and day, and an IANA time zone chosen from a list
filtered as you type (the device's own zone by default); the host compiles the
cron, checks it and shows the summary and next run. One-off times, intervals, events and multiple
triggers are left to the bot: editing such a routine shows its current triggers as
the selected type and keeps them until Schedule or Webhook replaces them. The TUI (`n` form with a typed When: `daily 09:00`, `weekdays 09:00`,
`weekly mon 09:00`, `hourly :30`, `every 2h`, a cron or `webhook`, optionally ending
in a time zone that Tab completes) offers the same actions.
A saved webhook routine's form shows its public URL and key (copy, reveal, replace
with confirmation; TUI `w` copies a curl command and `W` replaces the
key). Creation/update notices open the routine. **List / Calendar** on desktop, iPhone and Android
shows the next seven days grouped by day, with each clock occurrence and the run that stood for it;
two different routines at the same minute are marked with how many overlap. The terminal's routines
sheet opens the same read-only calendar with `v`.

## Routine tools

**Tools** (desktop, iPhone and Android; `p` in the terminal's routines sheet) is one host-built page
shared by every client. It covers the load planner, pipelines, the webhook inspector, templates and
run comparison in five sections; the host decides every action and the clients send it back.

### Load planner

The planner looks at the next seven days of the bot's calendar and at the runs already active. It
estimates each routine's duration from the median of its finished runs (five minutes when there is no
history, clamped to between one minute and one day) and reports a next run that would overlap:

- another run on the same bot;
- two or more runs at once on bots using the same agent and model;
- a provider usage window at 90% or more whose reset is still ahead.

Each proposal names the current and proposed next run and why. **Apply all reschedules** sends the
whole batch in one `applyPlan`, checking every routine's `updatedAt` first so a stale plan can't
overwrite an edit; later occurrences keep their saved schedule. A batch takes 1 to 100 routines, each
listed once, and applies whole or not at all: if one routine is stale, running or no longer the
bot's, none of the batch changes. The plan itself carries at most those 100 proposals and says when
it left more for the next one, so the page never offers a batch the host would refuse. A plan shows
**What changes** before it is applied: one `−` line with each routine's current next run and one `+`
line with the proposed one, tinted like a run comparison. **Undo the reschedules** puts the last
applied batch back, each routine's next run and bot included, and stays on the page until another
change edits one of those routines: then the undo refuses ("a routine changed since the plan")
rather than overwrite the edit, and the batch must be planned again. **Move a
routine** changes its bot and future runs in the same way, and refuses while the routine is running,
while a Routine Flow link would be left on the old bot, or when the destination isn't an agent bot.
The planner never moves a run that has already started.

### Pipelines between routines

A routine can start up to ten others when one of its runs ends. These links live on the routine
(`pipeline`) and are separate from a [Routine Flow](routine-flows.md)'s bot-to-bot hand-offs; a
routine may have both. Each link chooses a condition:
**when it succeeds**, **when it fails**, **when it ends either way**, or **when its reply contains**
a phrase. The next run receives the upstream reply (up to 16,000 characters) and the artifacts it
touched as trigger data. A step that failed before doing anything can be retried up to five times,
one minute apart, before its own links fire; a failed try with tries left does not skip or start the
next step. A step that already acted isn't retried automatically.

A link that doesn't fire records a cancelled run saying why (the condition wasn't met, the routine is
paused, or it was already running). That skip cascades: nothing after it starts. **Cancel pipeline**
on any active or queued run cancels its pending steps; a step already running finishes, its links then
skip, and no automatic retry is queued for it. Links that would make a loop are refused when they are
created, and a chain stops at 16 steps. Cross-bot links are allowed: the next routine runs on its own
bot. The pipeline page lists the recent pipeline runs with their upstream routine and any skip
reason, and numbers each routine's links in the order they fire: **Move … up** and **Move … down**
change that order without touching a link's condition or retries (a step's own outcome and retries
stay with it). The order decides which link is created and recorded first when a run ends; the next
steps still start together.

### Webhook inspector and replay

The newest 100 webhook calls across the computer are kept with their routine, source (delivery or
replay), time, headers, body, response and duration. `Authorization`, `Cookie` and signature headers
are stored as `[redacted]` and are never replayed. A body is kept whole up to 16 KB; a longer or
non-text body is shown cut and can't be replayed. **Replay with the same key** reuses the delivery
id, so a delivery already handled returns its first run; **Replay with a new key** sends a fresh
`Idempotency-Key` and queues a new run. Replay skips the key check because the host already
authenticated the original call and the user asked for it; the replayed call is recorded too. When a
replay answers differently from the last call of the same routine with the same body, the page adds
**What the replay answered differently**: the two responses line by line, `−` the earlier answer and
`+` the replay's. It reads only the kept calls, so a redacted header never reaches the comparison.
A call can only be replayed while its routine is still the bot's whose inspector shows it, so a
routine that moved to another bot can't be run from the page that kept the old call. Calls to
unknown routine ids are not kept, so probing can't fill the log.

### Templates

Five recipes install as ordinary routines: morning brief, test watch, dependency check, weekly
summary and cleanup report. Each takes the time (`HH:MM`), the bot to install on, an absolute folder
and an optional model; the folder and model are filled into the template's instruction and the time
becomes a cron in the computer's time zone (weekdays, Mondays, Fridays or Sundays where the recipe
says so). The page groups them by what they're for — Status and summaries, Tests and dependencies,
Tidying up — and **Find a template** narrows the list by any part of a name or its summary, or to one
group. Only the matching recipes are listed, each once under its group, with **Preview next runs**
(the next three times it would run and the filled instruction, before anything is saved) and
**Install**, which creates the routine through the same `saveRoutine` path as the editor, so the
calendar, planner and pipelines see it immediately. **More recipes in Extensions** opens the
marketplace, where ready-made bots and agents arrive with their own routines. A routine's `model`
runs its turns on that model instead of the bot's and drops the bot's model options.

### Run comparison

The comparison page lists the bot's finished runs and shows two side by side: status, start, duration,
tokens and cost, the artifacts each run created or changed (with their version) and the kept reply
(up to 20,000 characters). **What changed** names the numbers and artifacts that moved and marks the
reply's changed lines (`−` for the first run, `+` for the second), folding unchanged stretches. A run
without a reported cost says so. **Export all runs** writes every finished run on the page (up to 200)
as **CSV**, one row per run with its id, routine, status, start and end, duration, tokens, cost,
artifacts and reply length, or as **JSON** with the same fields; a spreadsheet's formula characters
in a run id or artifact name are neutralized, as in the activity export. The export shows on the page
and is saved by each client in its own way (a Save dialog on the desktop, the share sheet on iPhone
and Android, `S` to a temporary file in the terminal). **Restore** asks first: its confirmation
names what it will do, and only **Restore the output** then posts an older run's reply in the
routine's chat as "Restored output of …" and sends it to the routine's outputs again; it does not
rerun the task or rewrite history.


## Apple setup interface

The editor keeps task fields first, then a When to run type menu and its settings.
Inputs use the shared palette with a visible filled surface. New recurring schedules
default to Daily at 09:00 in the device's time zone; Custom takes a typed cron. The
host describes the schedule and shows the next run. Run timeout is under an animated Run settings
expansion. A fixed footer keeps Create routine / Save changes and inline errors
visible while the form scrolls.
The layout uses the same light/dark tokens, type family and custom controls as the
rest of Codync, with Reduce Motion support.

## Conversational setup and tools

Every agent receives the `routines` MCP server automatically; no marketplace
installation is needed. Its tools are `list_routines`, `save_routine`,
`set_routine_enabled`, `delete_routine`, `run_routine` and `routine_webhook`, plus three that build a
[routine flow](routine-flows.md): `link_routine_bots`, `unlink_routine_bots` and `list_routine_flow`.
They reach only the bot's own routines, so every bot test-runs its own with
`run_routine`, also when another bot asks it to (such as a
[team manager](bot-collaboration.md#team-management)). A bot never
runs another bot's routine: `run_routine` with an id that isn't its own fails
with a hint to ask that bot with `message_bot` instead.
The same setup guidance is included in newly rendered agent context and MCP
initialization instructions.

For chat setup, the bot should resolve the task, trigger and timezone from the
conversation, asking only about missing or ambiguous details. It should check the
task's required tools, sign-ins and files, list existing routines to avoid
accidental duplication, then save and report the returned configuration and next
occurrence. A saved webhook whose external sender is not connected must be
reported as awaiting connection. Testing runs the actual instruction, so creating
a schedule alone should not trigger an unsolicited test execution.

A deterministic ACP fixture exercises the actual advertised MCP subprocess:
initialize, discover the tools, reject an invalid schedule, create, read,
edit, pause/resume, fetch webhook credentials, delete, refuse a routine that
isn't the bot's, and execute a test run.
This verifies tool wiring and persisted behavior; it does not guarantee how every
provider model will interpret an ambiguous natural-language request.

## Triggers

A routine has an OR list of triggers:

- `interval`: `seconds` (1 second through 365 days).
- `once`: `at` (Unix milliseconds, in the future when created).
- `cron`: a five-field `expression` and IANA `timeZone`, including DST.
- `webhook`: every authenticated JSON delivery runs the routine.
- `event`: `source`, `event` (`*` matches all), and optional exact-match `filters`.
  `messageContains` matches a substring of `text`. Source names are `slack`,
  `github`, `origin`, `microsoftTeams`, `linear`, `sentry`, `pagerduty`, and `email`.
- `watch`: `kind` (`files` or `url`), `target` and `everyMinutes` (1 to 10080).
  Every `everyMinutes`, the host fingerprints the target without calling the model
  (`routines/watch.rs`).
  - A file or folder, relative to the bot's folder: the fingerprint covers names,
    sizes and modification times. The target may be a symlink; links inside aren't
    followed. A folder may hold up to 2000 entries, and `.git` and `node_modules`
    aren't looked into. A missing target is a state of its own, so a file appearing
    or going away is a change.
  - A URL: the body of a public HTTPS page (egress `Public`, 30 s, 4 MB). An answer
    other than success counts as a failed check, not a change.
  - The first check only records a baseline. After that, a changed fingerprint queues
    a run with the event `{source: "watch", kind, target}`; while a run waits, later
    changes fold into it.
  - Three failed checks in a row pause the routine: pending runs are cancelled, and
    `lastError` plus an error notice in the chat say why. Resuming it resets the
    count. Changing a routine's triggers starts new baselines.
  - Bots create watches through `save_routine`. The forms show them by their
    description and keep them, as with events. Saving a form left on "keep" uses the
    host's stored triggers, so an older app that doesn't know watch triggers can still
    save a watch routine's other fields. A page whose body changes on every load (a
    clock, an ad) fires on every check.

For example, Sunday at 14:20 in Taipei is `20 14 * * 0` with `Asia/Taipei`.
The host computes and displays the next occurrence. Calendar parsing uses
[Croner](https://docs.rs/croner/3.0.1/croner/), with chrono-tz for named zones.

## Execution

The host checks deadlines every second, even with no client connected. Definitions,
next deadlines and run records are saved in SQLite (`routines.v1`). Due triggers
are coalesced into one run per routine; only one routine per bot is dispatched at a
time. Bot actors serialize routine work with ordinary conversation work.

A run talks in the bot's chat: a "Routine · <name>" notice, then the run's trace and
its reply, which is the result, all in the turn the notice takes when the run begins (a
message sent meanwhile gets the next one). It runs in a fresh agent session of its own
(`routines::session_slot`, kept in kv `lane.session.<bot>@<bot>/routine-<run>` so a
restart can resume it, and forgotten once the run's outcome is saved). When the run ends, the agent stops if nothing else has a
session open (it ran just for the run; not on Windows, see
[agent processes](../architecture/conversation-runtime.md)); otherwise only the run's
session closes (agents that can close sessions). Either way a frequent schedule
doesn't keep a set of MCP servers alive per run. A successful run alerts with its
reply through normal encrypted push delivery; a failed or interrupted one leaves a
"Routine could not finish" notice. Returning `(pass)` or no text completes silently.
Replying to a run's result goes to the bot's main session, with the result quoted. A test run can run a paused routine. Pausing or
deleting cancels pending runs; work already running can finish. Deleting a bot
cancels its pending work. Missed intervals coalesce rather than replaying a backlog.

Pending runs survive a restart. The actor claims a run only when it reaches the
front of its queue, using the latest saved instruction. Runs interrupted during
execution become `recovering` and load their existing agent session. If the
provider cannot load it, they become `interrupted` instead of replaying the task
in a new session (the retry rules below still apply). Session recovery cannot
guarantee exactly-once external side effects; inspect the transcript before retrying
an interrupted action.

### Failed runs (`routines/retry.rs`)

A failed or interrupted run is tried again only when that can't repeat work. The
host checks the run's turn for a tool call whose ACP kind isn't `read`, `search`,
`fetch` or `think` (an unknown kind counts as acting; `store::acted_in_turn`).

- **Nothing acted** (a rate limit, an agent that didn't start, a session it couldn't
  reload): a new run with the same event waits 1, 5, then
  15 minutes (`attempt`, `notBefore`). The failure's notice is an info line ending in
  "Trying again in N minutes." with no alert; the routines list shows "Retrying at …"
  (TUI: `retry <when>`). A scheduled fire or a test run while it waits runs it at once,
  and a scheduled run that fails while the next fire is already queued has that fire
  as its retry ("Trying again now."). A waiting retry doesn't make the routine busy
  (deliveries queue as usual) and the bot's Stop leaves it; pausing or deleting the
  routine cancels it. A paused routine (unless it was a test run) isn't retried
  automatically.
- **It acted, hit its time limit (it could hold the bot that long again; this includes an
  agent whose session setup ran past it), or the three
  retries failed**: the failure notice (error style, alert)
  carries `retry: true` and the run keeps its event (`retryable`). The notice's retry
  button (TUI: `F`, or `F` on a picked notice) calls `retryRoutineRun`, which runs the
  work again with that event, also for a paused test run, and takes the button off.
  Only a routine's latest such failure keeps its event (an older one's button goes),
  so failed webhook payloads can't pile up; deleting the routine (or its bot) drops the
  event and the button. Retrying while the routine has an active run is refused
  (busy); a paused routine is refused until it's resumed.

Each run has a timeout (default one hour, configurable from 1 to 86400 seconds).
A hung agent is terminated so subsequent work can proceed. When the time limit cuts
session setup short, an agent that can load sessions is stopped too, so a session it was
still opening can't stay open unknown to the host; one that can't keeps running with the
sessions it has. A run's outcome is
saved before it is reported, and a failure notice has a stable transcript ID, so a
restart never reports it twice. Failed reporting retries without rerunning the agent.
The latest 1000 terminal runs are retained globally, plus active, unpublished and retryable runs;
the panel returns the latest 200 runs per bot. Deduplication lasts while the
corresponding run record is retained.

Intervals retain their original cadence; missed deadlines coalesce into one
pending wake, including when a prior run is still active. Enabled time schedules
keep the computer from idle sleep. Explicit sleep, closing the lid and powering
off still suspend local execution. The host uses an exclusive data-directory lock
to prevent two daemons from firing the same schedules. Shutdown stops scheduling
before stopping actors.

## Webhook delivery

Every webhook routine has a key and two addresses (`routineWebhook`): the public
`{cloud}/v1/hooks/{computerId}/{routineId}` through the Codync cloud (null while the
cloud is off) and the local `http://127.0.0.1:<port>/hooks/routines/<id>`. Both run
the same checks (`host/src/routines/hooks.rs`); the protocol is
[spec §7.8](../reference/remote-relay.md).

- **Authentication**: `Authorization: Bearer <key>`, or `X-Hub-Signature-256` (an
  HMAC-SHA256 of the body with the key). For GitHub: payload URL = the public URL,
  content type `application/json`, secret = the key. `routineWebhook` with
  `rotate: true` replaces the key; the old one stops working at once, including in
  the cloud.
- **Events**: a JSON object is the event as-is; a GitHub delivery becomes
  `{source:"github", event:"<event>.<action>", repo, sender, text, url, payload}`
  (GitHub `ping` succeeds without running); other bodies become `{text}`. Event
  triggers filter on these fields, for example:

```json
{"source":"github","event":"pull_request.opened","repo":"owner/repo","text":"A PR opened"}
```

- **Delivery**: `X-Delivery-Id`, `X-GitHub-Delivery` or `Idempotency-Key`
  deduplicates retries against retained run records. Bodies are limited to 64 KB.
  A paused routine refuses (`409`); a non-matching event is accepted and ignored.
  While the routine has a run under way or queued (a retry waiting for its time
  doesn't count), the local endpoint answers `409` and the cloud
  queue retries later (30 s doubling to 15 min).
- **Offline**: the cloud keeps public deliveries for up to 72 hours and hands them
  over one at a time once the host is back; the host acknowledges each.
- **Trust**: deliveries are not end-to-end encrypted. The cloud terminates HTTPS,
  sees the content and stores the key to check signatures. The host checks the key
  again before anything runs.

Codync does not create provider subscriptions: the user (or the bot, with the user)
pastes the URL and key into the sending service. Do not describe an event routine as
connected before a real delivery has arrived.

## API

All normal methods use the existing authenticated host API / authorized E2E channel:

| Method | Body |
|---|---|
| `routines` | `botId` |
| `routineCalendar` | `botId`, `from`, `to` in Unix ms (at most 60 days): the runs in the window, the definitions, and the clock occurrences still to come |
| `routineWorkbench` | `botId`, optional `action` (`load`, `show`, `applyPlan`, `undoPlan`, `moveRoutine`, `connect`, `disconnect`, `moveLinkUp`, `moveLinkDown`, `cancelPipeline`, `replay`, `searchTemplates`, `previewTemplate`, `installTemplate`, `compare`, `exportRuns`, `restoreOutput`), `values`; returns the host-built cards for the selected `section` (`planner`, `pipelines`, `webhooks`, `templates`, `compare`). An `applyPlan` remembers what it replaced for `undoPlan`; `exportRuns` takes `format` (`csv` or `json`) and returns a `pre` card with a `filename`; `restoreOutput` without `confirm: "true"` returns a card asking first |
| `routineSchedule` | `triggers` + preferred `timeZone` to load, or `draft` to preview; returns hydrated form, validated triggers, summary, warning, next run |
| `saveRoutine` | `botId`, optional `id`, `name`, `instruction`, `schedule` form or `triggers`, optional `enabled`, `timeoutSeconds` |
| `setRoutineEnabled` | `botId`, `id`, `enabled` |
| `deleteRoutine` | `botId`, `id` |
| `runRoutine` | `botId`, `id` (a waiting retry runs now instead) |
| `retryRoutineRun` | `botId`, `runId` of a failed run whose notice offers a retry; returns the new `run` |
| `routineWebhook` | `botId`, `id`, optional `rotate`; returns `url` (public or null), `localUrl`, `key`, `connected` |
| `routineFlowCanvas` and seven more | A routine's flow of bot-to-bot hand-offs: canvas, node positions, connect, disconnect, test. See [routine flows](routine-flows.md#host-api). |

The local-only `routineCall` backs the MCP tools. Each MCP instance is scoped to
its bot. Phone and desktop panels refresh while visible; definitions do not currently
participate in offline client caches. Run transcript entries use normal rev/SSE.

## Reference and parity

Observed on the installed Grok Bot on 2026-09-26: a routine list in conversation
details, instruction and trigger details, pause/resume, delete, and chat-based
editing. Creation produces a linked transcript card. The shipped renderer also
contains test-run and webhook credential controls, interval/one-shot/cron schedule
formatting and multiple provider trigger types.

The local reconstruction at
`/Users/libokai/mycode/nimplex/sandbox/grok-bot-architecture-2026-09-15` contains a
partial automation fire consumer with event matching, durable wake delivery and
completion reporting. Most automation modules it imports are absent. Its renderer
and private cloud are not source-complete references.

Remaining differences from the reference: provider subscription provisioning,
cloud execution while the host is offline (deliveries wait in the cloud instead), and
inactivity auto-pause. The Apple UI
uses Codync's shared native controls. This is not a verified complete one-to-one
reconstruction of every Grok Bot routine behavior.

## Validation

`host/tests/routines_e2e.rs` starts isolated hosts and deterministic ACP agents,
checks real scheduled execution, webhook credentials, delivery deduplication,
pause/delete/edit while queued, crash recovery in the same session, unsupported
session recovery, hung-agent timeout, recurring work after failure, single-host
ownership, silent completion, and the advertised routine MCP server (including key
rotation). `host/tests/routine_retry_e2e.rs` checks a webhook run that failed before
acting waiting 1 minute with its event (and running at once on a test run), and one
that acted waiting for `retryRoutineRun`, which reuses the event once.
`host/tests/routine_unread_e2e.rs` checks that a routine result counts one unread in the
main chat, that `markRead` clears it once the run has released its session, and that a
follow-up reply counts once again when it is final. Unit tests cover
the retry ladder, a queued scheduled fire standing in for the retry, paused routines,
keeping only the latest failure's event, the user retry's busy/paused refusals and
deleting the routine (`routines/retry.rs`), waiting retries vs. Stop, the tick and a
scheduled fire (`routines/runner.rs`), timezone calculation, invalid schedules, event filters,
persistence, pause/resume, bot ownership, bearer/HMAC checks, GitHub event mapping and
the relay's hook registration, acks and retries. Routine tools add unit tests for the duration
estimate, the 1–100 change cap, stale plans, a batch that applies whole or not at all and moves to
agent bots only, its diff and the one undo that an edit since cancels (`routines/planner.rs`), link
conditions, retries, skips, loop refusal, cascade cancellation and moving a step in its order
(`routines/pipeline.rs`), webhook redaction, record/recent per bot, replay with the same
or a new key, a replay refused once the routine belongs to another bot, and a replay's response
diff that never reads a secret (`routines/webhook_log.rs`),
template parameters, search and categories, next runs and installing as an ordinary routine
(`routines/templates.rs`), and
the run diff, changed numbers, bounded output, artifact tracking, tokens and cost, restoring a
reply into the chat or its thread, the CSV/JSON comparison export and its formula-safe cells
(`routines/compare.rs`). `cloud/test/hooks.test.ts` covers the
edge checks, queue limits, deduplication, ordering, retry and expiry; the cloud e2e
(`npm run e2e`, step 5b) delivers through a real Worker and host, including a signed
GitHub delivery queued while the host was down. Swift tests cover the wire model and
transcript links.

## Public webhook ingress without a fixed IP

Research checked on 2026-09-26: [OpenClaw](https://docs.openclaw.ai/cli/webhooks)
uses Tailscale Funnel and the [Hermes webhook adapter](https://github.com/NousResearch/hermes-agent/blob/main/website/docs/user-guide/messaging/webhooks.md)
needs a reachable server URL. Codync instead reuses the host's outbound relay socket
(above): no fixed IP, open port or per-user tunnel, and deliveries survive the
computer being off. A user's own Cloudflare Tunnel to the local endpoint also works
but needs their own account, domain and `cloudflared`, and drops deliveries while the
computer is off.

## Usability comparison (2026-09-27)

The installed Grok Bot was inspected through Computer Use. Its sidebar emphasizes
the routine name and a human-readable schedule (for example, Every Sunday at
2:20 PM). Details expose Instruction, When to run, Pause, Edit and Delete. The
conversation contains a linked creation notice; an existing edit draft refers to
the routine by name. No reference routine was run, paused or deleted during this
comparison.

Codync retains that compact sidebar and the chat-based setup path, while providing
a direct editor: a light Repeat choice with the time and day for the common
schedules, and Custom for a cron typed as written. Existing duration intervals keep their cadence until
explicitly replaced. Editing hydrates the original expression, timezone and interval
exactly; compound and provider-event triggers retain a lossless Keep existing
triggers fallback. Expired one-shot timestamps are preserved when editing other fields.

Saved definitions appear immediately. Paused schedules omit next-run deadlines.
List rows and details expose queued/running/recovery/failure states.
Edit with bot includes the routine ID in a draft without sending it.

## Cron scheduling contract

All newly configured recurring schedules in the editors use `cron` and run through
the host's existing Croner scheduler. The editors send the Repeat choice as
`calendarStyle` (`hourly`, `daily`, `weekdays`, `weekly`) with the hour, minute and
weekday, or `custom` with the typed expression, and the host compiles it. A loaded
schedule in a style the editors don't offer (every few minutes, several days,
monthly) opens as Custom with its cron unchanged; switching to Custom starts from
the cron the host compiled (empty while the host is still checking the last change).
Cron generation, parsing, validation, timezone checks, descriptions and next-run
calculation all live in `host/src/routines/editor.rs` and `schedule.rs`. The Swift
draft is only a Codable form DTO. The editor debounces preview requests, discards
stale responses, shows host errors and disables Save until the current draft is
validated. Save sends the form to the host, which independently compiles and
validates it again. Both direct trigger API calls and Bot MCP calls use the same
host scheduler. Run timeout text is also parsed and validated by the host.
The built-in agent instructions also select cron for recurring clock schedules.

Existing elapsed-duration intervals remain readable/editable without silently
changing their execution times. An interval anchored to creation time cannot be
converted to a wall-clock cron without changing its cadence. One-time schedules
retain their absolute timestamp: five-field cron has no year or run-count guard.
Webhook/event triggers remain event-driven. These paths are intentionally not
misrepresented as cron. The host must still be running and awake.

Rust regression tests cover default cron creation, preset round trips, arbitrary
minute selection, timezone validation, custom expression preservation, existing
interval and expired one-shot preservation, and next occurrences across month
boundaries. An isolated HTTP integration test previews, saves and reloads the same
form and verifies direct saves reject invalid drafts. Swift tests cover wire DTO
decoding and millisecond date binding; there is no Swift cron implementation.
