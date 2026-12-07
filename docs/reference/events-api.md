# Events, search and event webhooks API

The same loopback API as the [design and artifact API](design-api.md): `POST /api/<method>` with
this computer's bearer token, loopback callers only. `GET /api/openapi.json` documents these
methods, the `/events` stream and the event webhook (OpenAPI 3.1 `webhooks`), merged from
`host/src/api/openapi_events.rs` into the design document. Phones never call it; they reach the host
through the end-to-end channel.

## Event stream

`GET /events?since=<rev>` is server-sent events. The first event is `hello` (its `rev` is a
watermark, not an applied event), then every event after `since` in rev order, then live events.
Each mutation carries the global `rev`; clients upsert by id, remember the highest `rev` they
applied and reconnect with it. `resync` means: drop local state and reconnect from 0. Never skip an
event you can't decode.

## Conversation search

`searchMessages` takes `{query, botIds, scope?: "all" | "main" | "threads", beforeSeq?, limit?}`
(limit 1–50, default 30) and answers `{results: [{id, botId, threadId, seq, text, createdAt}],
next}`. It matches the user's messages, final replies, call titles, call transcripts, call summaries,
action items, the user's call notes and owner-confirmed call decisions; `text` is an excerpt around
the first match. Pass `next` as `beforeSeq` for the next page.

Calls and reports share the same endpoint:

- `callEntries {botId, callId}` → `{entries}`, the newest 500 messages the call carried.
- `setCallNotes {botId, entryId, notes}` → `{entry}`; an empty `notes` removes them. The entry must be a call's
  line, and notes are at most 4,000 characters.
- `problemReportPreview {description, includeErrors?, includeLog?, screenshot?, botId?, entryId?, platform?,
  appVersion?}` → the exact report the person is about to send, including the diagnostics snapshot.
- `submitProblemReport` takes the same body plus `consent: true` and answers `{report}`; without consent it is
  refused. The report is saved first and `state` is `sent` only after the channel accepted it; a failed one is
  `failed` and retried by the host. `retryProblemReport {id}` tries a failed report again now.
  `problemReports` lists the newest 20 kept on the computer.

## Event webhooks

Each computer keeps **several** signed webhooks, one address and set of event kinds apiece. Only
this computer may read or change them (`eventWebhooks`, `setEventWebhook` and `deleteEventWebhook`
are local-only; a paired device gets 403). The desktop app manages them under
**Settings → Diagnostics → Event webhooks**, and the terminal under its Event webhooks screen.

- `eventWebhooks` → `{subscriptions: [{id, url, events, secret: boolean, lastDelivery}], kinds,
  url, events, secret, lastDelivery}`. `kinds` lists every kind a subscription may select, so a
  client never hard-codes the catalogue. The `url`/`events`/`secret`/`lastDelivery` fields repeat
  the **first** subscription, so a client that knew a single webhook keeps working.
- `setEventWebhook {id?, url, events, secret?}` saves one. Leave `id` out to add a subscription;
  pass it to edit that one. `events` is any of `bot`, `entry`, `artifact`, `routine`, `approval`
  and `report`. HTTPS, or plain HTTP on this computer; no credentials or fragment in the URL, and
  two subscriptions can't share an address. The secret (32–256 bytes) is required for a new one and
  is kept in the encrypted vault; leave it out to keep the saved one. An empty `url` removes the
  subscription it names (or the first), with its secret and receipt. At most eight per computer.
- `deleteEventWebhook {id}` removes one and its secret.

The body is metadata only, never message text, paths or credentials:

```json
{"version":1,"id":"<uuid>","event":"entry","at":1767225600000,"rev":4182,"entityId":"<entry id>","botId":"<bot id>"}
```

`event` is one of:

- `entry`: a message settles (the user's message, a final reply, a call line or confirmed call
  decisions); streaming updates, tool steps and internal entries are never sent.
- `bot` and `artifact`: the bot or artifact changed.
- `approval`: an approval card is posted (`state` `pending`) or answered (`state` `answered`);
  `entityId` is the card, and the card's own prompt never leaves the computer.
- `routine`: a routine run ends. `entityId` is the run, `routineId` names its routine, and `state`
  is the run's status (`succeeded`, `failed`, `interrupted`, `cancelled`).
- `report`: a problem report changes state (`sending`, `sent`, `failed`), so a support automation
  sees it without the report's text.

`X-Codync-Signature: sha256=<hex HMAC-SHA256 of the raw body>` uses that subscription's secret.
Delivery is live and best effort: three attempts (1 s, then 2 s backoff), a five-second timeout, no
redirects; a 4xx other than 408 or 429 stops the retries. Removing or changing a subscription stops
its outstanding retries. Each subscription keeps its own `lastDelivery` (id, kind, rev, attempts,
state and HTTP status, never the response body). A receiver that missed events reconciles with
`/events?since=<rev>`, and drops an `id` it already processed. The host tests delivery against a
local HTTP receiver: the exact signed bytes, the retry after two 5xx answers, the backoff between
attempts, and the single attempt a 400 ends.


## JavaScript SDK

`sdk/javascript` (`@codync/host-client`, published to npm, Node 22.12+) wraps the same API:

```js
import { HostClient, verifyEventWebhook } from '@codync/host-client'
const host = new HostClient({ token })            // loopback origins only
const { results } = await host.call('searchMessages', { query: 'release', botIds: ['bot-id'] })
const stream = host.subscribe((event) => apply(event), { since: lastRev })
const event = verifyEventWebhook(rawBody, request.headers['x-codync-signature'], secret)
```

`HostClient` refuses non-loopback origins and URLs with credentials, never retries a call, and
keeps the `since` cursor across reconnects. Its typed methods cover search, call transcripts and
notes, problem reports (including `retryProblemReport`), and the event webhooks
(`eventWebhooks`, `setEventWebhook` and `deleteEventWebhook`, one of several subscriptions at a
time); `subscribe(..., {types})` filters the event names without losing the revision cursor.
`eventKinds` lists `bot`, `entry`, `artifact`, `routine`, `approval` and `report`, the kinds a
subscription may select. `verifyEventWebhook` checks the signature over the exact bytes, the body
size, a five-minute clock window and a known event kind. `npm test` runs its Node tests, `npm run
typecheck` checks `index.d.ts` against `tsconfig.json` (CI runs both), and `npm pack --dry-run`
shows the published files. The package README has examples for plugins and external automations.

## Compatibility

All of it is additive: an older host answers 404 for these methods, and no `minApp` or `minHost`
change is needed.
