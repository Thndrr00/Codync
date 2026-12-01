# Problem reports and crash triage

**Report a problem** in Settings (iPhone, Android, desktop and the terminal's action list) opens one
report, built by the host. The app shows exactly what it carries before the person confirms; nothing
leaves the computer before that.

## What a report carries

| Part | Consent | Never |
| --- | --- | --- |
| What the person wrote | Always (the description) | — |
| App and host versions, platform, health, counts | Always | Device names, tokens |
| The bot, entry, turn, agent and session | When the report came from a turn or a bot | Message text, prompts, tool output |
| Recent errors | On by default; can be turned off | Error messages, file paths outside Codync |
| The diagnostics snapshot (and the end of the host log when included) | The snapshot always; the log only when turned on | Anything the diagnostics redactor removes |
| A screenshot | Only when the person picks one (PNG/JPEG/WebP, 1 MB at most) | Automatic screen capture |

`problemReportPreview` builds this from the same choices `submitProblemReport` uses. `submitProblemReport`
refuses a report without `consent: true`. The report is sent as one `problem_report` event through the
host's analytics transport, which is its own consent and does not depend on *Share usage analytics*.

The event carries the previewed parts themselves, not just their names: the full diagnostics snapshot,
the recent error payloads and, when the person attached one, the screenshot bytes as base64 alongside
its format and size. Only the description, versions, identifiers and those consented sections are sent;
message text, prompts and file paths never are.

## Delivery, persistence and retry

A report is saved on the computer **before** the first delivery, as `support.reports` (kv), newest 20:

- `sending` while the host is trying;
- `sent` only after the report channel accepted it, with `deliveredAt`;
- `failed` when it did not, with `attempts`, `lastError` and `nextAttemptAt`.

A failed report keeps the exact payload the person previewed (payloads are stripped from what
`problemReports` returns to the apps). The host tries again after 1 minute, 5 minutes, 15 minutes, 1 hour
and 6 hours; after six attempts it stays `failed` with no next attempt. The retry loop starts with the
host, so a report survives a restart, and a host that stopped mid-delivery (`sending`) retries on its next
start. `retryProblemReport {id}` tries a failed report again immediately. Each attempt reuses the report's
event id, so a lost response cannot count the same report twice.

The apps never say "sent" from their own optimism: they show the state the host returned, and a failed
report gets **Retry** in the recent list. The description, switches and screenshot are cleared only once
the host has the report, whether it was delivered or is waiting.

## In the apps

- **Desktop:** Settings → Diagnostics → **Report a problem**. The description, the two include switches, a
  screenshot picker, **Preview**, **Send report**, the delivery state and the recent reports with
  **Retry**. The preview names what will be sent and can be unfolded as JSON.
- **iPhone:** Settings → **Report a problem**. A `PhotosPicker` screenshot is re-compressed to a JPEG under
  512 KB, which fits one encrypted channel message. The preview, the state and the recent reports show in
  the same sheet.
- **Android:** Settings → **Report a problem**, the same fields; `GetContent` picks a screenshot,
  re-compressed the same way.
- **Terminal:** Actions → **Report a problem…**. The description, the two switches, a screenshot path the
  terminal reads, **Preview**, **Send** and the reports with their state; `r` tries a failed report again
  now. It sends the same host methods and the same payload as the apps.

## Crash correlation

A report made from a turn passes its `botId` and `entryId`; the host resolves the entry's `turn`, `kind`
and `status`, the bot's agent and the analytics `sessionId`. The same identifiers are on the
`problem_report` event, so PostHog shows the error, the turn and the events around it together.

The phones also carry the last chat and turn they showed into **crashes**, which are captured by
MetricKit (iPhone) and the uncaught-exception handler (Android) before any app code can run again. The
`$exception` event includes `bot_id`, `entry_id` and `turn` (identifiers only, never text), so a crash
that arrives on the next launch joins the same turn as the host's events. The host keeps the newest 20
`$exception` payloads in memory (`analytics::errors::recent`) for the preview and the report.

## Tests

- `host/src/support.rs`: screenshot formats, platform naming, report ids, the description bounds, the
  payload's screenshot and diagnostics, and the retry state machine.
- `host/src/analytics/errors.rs`: recent payloads still carry no content.
- iPhone `ProblemReport` decoding, `CrashContext` identifiers and the sheet's state labels.
- Android `AppStoreSupport.kt` parses the same fields; `CrashReports.properties` stays free of messages.
- Desktop `turn-usage`-style pure checks cover the state labels; the renderer test suite keeps the
  settings section compiling.
