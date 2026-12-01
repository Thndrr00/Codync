# Attention inbox

`attentionInbox` is the one list of everything on a computer that waits on the user, from every visible bot:
open approvals, unanswered question and takeover cards, bots stopped by an error, failed routine runs that need
a decision, and artifacts in review. `attentionAction` answers many items at once.

## What an item is

| Kind | Source | Batch actions |
| --- | --- | --- |
| `approval` | A pending permission card with `allow_once` and `reject_once` choices | approve, reject, snooze |
| `question` | A waiting `ask_questions` or takeover card | snooze |
| `failure` | A bot whose runtime status is `error` | snooze |
| `routine` | A failed, retryable routine run that the host is not already retrying | retry, snooze |
| `review` | A published artifact whose approval is `in_review` | approve (approves it), reject (sends it to draft), snooze |

Opening an item is the client's own navigation. `key` is stable across refreshes: `approval:<entry>`,
`question:<entry>`, `failure:<bot>`, `routine:<run>` and `review:<bot>:<artifact>`.

`attentionInbox` takes `kinds`, `botIds`, `minAgeMs` and `snoozed`. It answers the filtered `items` plus `counts`
by kind, `total` (all awake items before the filter, the roster badge) and `snoozed`. Snoozes belong to the
authenticated device, so a phone can hide an item its desktop still shows. The host keeps at most 500 snoozes
per device.

`attentionAction` takes `action` and up to 100 `keys`; `snooze` also takes future `until` (ms). Each item
succeeds or fails on its own in `results`.

## Clients

- **Desktop:** the roster's tray button opens the inbox across every computer shown; the badge sums each
  computer's `total`.
- **iPhone and Android:** the roster's tray button opens the same list, filters and batch bar.
- **Terminal:** `W` opens it; `f` changes type, `b` bot, `a` age, `s` shows snoozed, and `y`/`n`/`t`/`z`/`Z`/`w`
  run the batch actions.

The host gathers reviews through `reviewItems` with `approval: "in_review"`. Approving uses
`setArtifactApproval` with `approved`; rejecting sends the artifact back to `draft`, which leaves this inbox.
