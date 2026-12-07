# `@codync/host-client`

[![npm](https://img.shields.io/npm/v/@codync/host-client)](https://www.npmjs.com/package/@codync/host-client)

The typed Node client for a Codync host's local API: conversation search, call transcripts and notes, problem
reports, event webhooks, the `/events` stream and `GET /api/openapi.json`. It is for plugins and external
automations running on the computer, beside the host. It is not a browser client: the bearer token is a local owner
credential.

```sh
npm install @codync/host-client
```

The package ships `index.mjs`, its `index.d.ts` types and this README; it is published from `sdk/javascript` in
the Codync repository under Apache-2.0. `npm test` runs the Node tests, `npm run typecheck` checks the types against
`tsconfig.json`, and CI (`.github/workflows/sdk.yml`) runs both plus `npm pack --dry-run` on every change.

```js
import { HostClient, eventKinds, verifyEventWebhook } from '@codync/host-client'

const host = new HostClient({ token, baseUrl: 'http://127.0.0.1:19222' })

await host.search('release', { botIds: [botId], limit: 20 })
const { entry } = await host.setCallNotes(botId, callEntryId, 'Ship on Friday.')
const { reports } = await host.problemReports()
const failed = reports.find((report) => report.state === 'failed')
if (failed) await host.retryProblemReport(failed.id)
// One of several webhooks per computer: a script watching approvals and finished routines.
await host.setEventWebhook({ url: 'https://example.com/hook', events: ['approval', 'routine'], secret })
const { subscriptions, kinds } = await host.eventWebhooks()
await host.deleteEventWebhook(subscriptions[0].id)
```

## Events

`subscribe` delivers catch-up after `since`, then live events. A handler must apply each event synchronously. Pass
`types` to receive only the events you use; the revision still advances past filtered events, so a reconnect never
asks for them again.

```js
const stream = host.subscribe((event) => apply(event), {
  since: lastRev,
  types: ['entry', 'artifact'],
  onError: (error) => console.error(error),
})
```

`resync` always reaches the handler: drop local state and reconnect from 0. `hello.rev` is a watermark, not an
applied event. `verifyEventWebhook` checks the exact raw body, the `X-Codync-Signature` header (`sha256=<hex>`), the
body limit, a known kind and a five-minute clock window before parsing; store processed ids to reject duplicate
deliveries. A webhook event carries metadata only, plus `state` for approvals, routines and reports and `routineId`
for a routine run: read the entity by `entityId`.

## Safety

- Loopback origins only, with no credentials, path, query or fragment in `baseUrl`.
- Calls never retry a mutation; a failed `call` throws `HostError` with the host's status and sentence.
- Event webhook bodies are metadata only. Read the entity by `entityId` through the API; never expect message text,
  paths or credentials in a delivery.
- A problem report is sent only with `consent: true`; prefer `problemReportPreview` first so the person sees it.
