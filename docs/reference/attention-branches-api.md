# Attention, branches, outline and roster views API

All calls are `POST /api/<method>` with the usual bearer/device checks. They are additive; no existing field or
method changed.

## `attentionInbox`

```json
{"kinds":["approval"],"botIds":["b1"],"minAgeMs":3600000,"snoozed":false}
```

Every part is optional. The answer:

```json
{
  "items": [{"key":"approval:e1","kind":"approval","botId":"b1","botName":"Builder","title":"Run tests",
             "detail":"…","since":1730000000000,"entryId":"e1","threadId":null,"snoozedUntil":null,
             "actions":["approve","reject","snooze"]}],
  "counts": {"approval": 1},
  "total": 1,
  "snoozed": 0
}
```

`total` is the awake count before the filter: it is the roster badge. Snoozes are kept for the authenticated
device. Review keys are `review:<bot>:<artifact>`; approving sets the artifact to `approved`, rejecting to
`draft`.

## `attentionAction`

```json
{"action":"approve","keys":["approval:e1","review:b1:a1"]}
```

`action` is `approve`, `reject`, `snooze`, `wake` or `retry`; `snooze` also needs a future `until` in milliseconds.
1–100 keys. The answer holds `{"key","ok","error?"}` per key.

## `branches`, `createBranch`, `updateBranch`

`branches {botId}` answers `{"branches":[…]}`. A branch is:

```json
{"id":"…","botId":"b1","name":"Parser","color":"blue","state":"open","parentEntryId":"e1",
 "parentSeq":42,"parentText":"…","createdAt":1,"updatedAt":2,"mergedAt":null,"summary":""}
```

`state` is `open`, `working`, `waiting`, `merged` or `archived`.

`createBranch {botId, fromEntryId?, name, color}` answers `{"branch":…}` and posts an opening notice in the main
chat. `updateBranch {botId, branchId, action, name?, color?, summary?}` takes `rename`, `archive`, `reopen` or
`merge`; `merge` answers the merged branch and posts its result in the main chat.

A branch's messages use `send {botId, text, threadId: "branch:<id>"}` and `thread {botId, rootId}`. Only an open
branch accepts new messages; all states stay readable.

## `conversationOutline`

```json
{"botId":"b1","threadId":null}
```

`threadId` addresses a branch or another side conversation. The answer:

```json
{
  "turns": [{"turn":3,"title":"Fix the parser","entryId":"e3","lastEntryId":"e9","startedAt":1,"endedAt":2,
             "durationMs":1000,"status":"done","userMessages":1,"agentReplies":1,
             "tools":[{"kind":"execute","title":"cargo test","status":"completed"}],
             "artifacts":[{"id":"a1","title":"Report"}],"approvals":0,"pendingApprovals":0,"errors":[]}],
  "totals": {"turns":1,"durationMs":1000,"tools":1,"artifacts":1,"approvals":0,"errors":0}
}
```

## `rosterViews`, `saveRosterView`, `deleteRosterView`

`rosterViews` answers `{"views":[…]}`. A view:

```json
{"id":"v1","name":"My reviewers","filter":"attention","model":"opus","section":"Work",
 "computerId":null,"count":2}
```

`filter` is `all`, `unread`, `attention`, `working` or `pinned`. `saveRosterView {view}` adds or replaces by id;
`deleteRosterView {id}` removes one. Views are per authenticated device and capped at 20. A client that shows
several computers saves one id to each, so its merged list is one row whose `count`s add up; the terminal UI
uses the same methods for the host it runs on.

### Across several computers

Each computer keeps the authenticated device's list on its own (`roster-views.v1:<device>` in its `kv`), so a
client that shows several computers saves the *same* `id` to all of them and merges the rows by `id`, adding
their `count`s. When one computer refuses a save, the client keeps that `id` and retries with it, so a retry
updates the computers it already reached instead of adding a second row. Deleting sends the same `id` to every
computer; a computer without it is a no-op. The sync tests are `apps/desktop/src/renderer/lib/roster-views.test.ts`
(save on two computers keeps one id; delete removes it everywhere; a failed save's retry keeps its id) and the
host's `host/src/store/roster_views.rs` tests (a device's views stay private; replace by id; corrupt data is
reported, not replaced).

