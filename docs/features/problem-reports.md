# Problem reports and crash triage

**Report a problem** in Settings (iPhone, Android, desktop) opens one report, built by the host. The app shows
exactly what it carries before the person confirms; nothing leaves the computer before that. The terminal UI has no
Settings report yet; its errors already reach error tracking with the same payloads, and the host method is available
to it.

## What a report carries

| Part | Consent | Never |
| --- | --- | --- |
| What the person wrote | Always (the description) | — |
| App and host versions, platform, health, counts | Always | Device names, tokens |
| The bot, entry, turn, agent and session | When the report came from a turn or a bot | Message text, prompts, tool output |
| Recent errors | On by default; can be turned off | Error messages, file paths outside Codync |
| The end of the host log | Off by default; can be turned on | Anything the diagnostics redactor removes |
| A screenshot | Only when the person picks one (PNG/JPEG/WebP, 1 MB at most) | Automatic screen capture |

`problemReportPreview` builds this from the same choices `submitProblemReport` uses. `submitProblemReport` refuses a
report without `consent: true`. The report is sent as one `problem_report` event through the host's analytics
transport, which is its own consent and does not depend on *Share usage analytics*. It is also kept with the newest
20 reports in `support.reports` (kv), and a screenshot is saved under `<data dir>/support/` (local only:
`problemReportScreenshot`).

## In the apps

- **Desktop:** Settings → Diagnostics → **Report a problem**. The description, the two include switches, a screenshot
  picker from the computer's files, **Preview**, **Send report**, and the recent reports. The preview names what will
  be sent and can be unfolded as JSON.
- **iPhone:** Settings → **Report a problem**. A `PhotosPicker` screenshot is re-compressed to a JPEG under 512 KB,
  which fits one encrypted channel message. The preview and the recent reports show in the same sheet.
- **Android:** Settings → **Report a problem**, the same fields; `GetContent` picks a screenshot, re-compressed the
  same way.
- **Terminal:** no report sheet. A host panic or a client error still goes through `reportError`; the same host
  methods are callable from a script.

## Crash correlation

A report made from a turn passes its `botId` and `entryId`; the host resolves the entry's `turn`, `kind` and
`status`, the bot's agent and the analytics `sessionId`. The same identifiers are on the `problem_report` event, so
PostHog shows the error, the turn and the events around it together. The host also keeps the newest 20 `$exception`
payloads in memory (`analytics::errors::recent`) for the preview and the report.

## Tests

- `host/src/support.rs`: screenshot formats, platform naming, report ids, and the description bounds.
- `host/src/analytics/errors.rs`: recent payloads still carry no content.
- iPhone `AppLanguageTests`-style checks are not needed here; the sheet decodes `ProblemReportPreview` and
  `ProblemReport`.
- Android compiles the same shapes in `AppStoreSupport.kt`; the screenshot compressor is shared by the sheet.
