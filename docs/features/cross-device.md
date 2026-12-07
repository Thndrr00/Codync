# Cross-device state, offline work and notifications

Codync keeps what a person sees and does on one device consistent on every other.
The computer's store is the source of truth; clients render it and send intents.

## Synced drafts and reading position (42)

`syncState` returns one record per chat: `draft`, `draftRev`, `draftDevice`,
`lastReadSeq`, a `scrollAnchor` (`seq`, `ratio`) and the chat's `latestSeq`/`unread`.
`saveSyncedDraft {botId, draft, baseRev}` is an optimistic write: `saved: false` returns
the computer's newer copy, and `resolveOfflineConflict` lets the person keep either side.
`saveReadingPosition {botId, seq, anchor}` keeps the newest anchor; the last-read
sequence only moves forward.

Desktop, iPhone, Android and the terminal hydrate an empty composer and restore the
anchor once when a chat opens. Draft conflicts show a small bar with **Keep mine** and
**Use theirs**.

## Offline queue and reconciliation (41)

`offlineReconcile {operations}` returns one of `applied`, `pending` or `conflict` per
operation, with the computer's side in `conflict`. Clients then replay only pending
work through the normal methods:

- messages: `clientNonce` makes `send` idempotent;
- approvals: the same card and option; an answer made elsewhere is a conflict;
- routines: `saveRoutine` accepts `clientNonce`, and the host maps it to one routine id;
- drafts and reading positions: a pending write is safe to repeat.

`offlineReceipts` lists what the device's queue found. `resolveOfflineConflict` applies
a draft choice (`keepMine`/`keepTheirs`) and records it.

Desktop, iPhone and Android keep the whole queue (messages, approvals, routines, drafts
and reading positions) across a relaunch. The terminal keeps its draft and reading
position in its session and writes them as soon as the computer answers; a draft that
two devices changed opens the same **Keep mine** / **Use theirs** choice in the terminal.

The terminal also keeps a small queue of its own (`tui-offline-<host>.json`, beside the
drafts) for the work it writes while the computer is away: a routine it saves and a draft
it edits. On the next connect it sends them to `offlineReconcile`; an applied one goes, a
pending routine replays through `saveRoutine` with its `clientNonce` (so the host maps it
to one routine) and a pending draft through `saveSyncedDraft`, and a conflict opens
**Saved offline** (the action list's row, or automatically on reconnect): the terminal's
side beside the computer's, with **Save as a new routine** / **Keep the computer's** for a
routine and **Keep mine** / **Use theirs** for a draft. Saving a routine as new asks for a
name the computer doesn't already have.

## Global search (43)

`globalSearch {query}` returns bots, messages, artifacts, workspace files, routines and
settings, each with an action (`openBot`, `openMessage`, `openArtifact`, `openFile`,
`openRoutine`, `openSettings`). The desktop `⌘K`/`Ctrl+K` palette, the iPhone and
Android "Search everything" sheet, and the terminal's `Ctrl+P` palette share the same
host rows. An empty query lists the roster, routines and settings; files are walked with
a bounded depth and skip dependency/build folders. Every action opens its chat, message,
artifact or routine; the terminal shows a file's path (it has no desktop to open it in)
and sends settings rows it cannot host to the app that can.

## Notification rules and quiet hours (44)

`notificationRules`/`setNotificationRules` own the document: a time zone, global quiet
hours, `digest: off|daily` with an hour, and rules matched by bot, event
(`all`, `done`, `needsInput`, `failed`, `paused`), channel (`push`, `inApp`, `off`) and
an optional rule-specific window. The most specific enabled rule wins before the push
is sealed. Quiet hours and a daily digest hold alerts in `sync.digest.v1`; the host sends
one summary when the window opens (or once a day at the chosen hour). A rule's own
window holds its lines as well as the global quiet hours. `notificationDigest` previews
what waits and `flushNotificationDigest` sends it now. The summary also reaches
connected desktop and terminal clients as a `notificationDigest` event. Desktop
evaluates the same document before it raises an individual system card, so a bot set to
**In app only** or **Off** never reaches the system card.

Every client edits the same document: Settings → Notifications on desktop and iPhone,
Computers → Notification rules on Android, and the terminal's action list →
**Notification rules**. The terminal sheet changes the bot, event, channel, quiet
windows, enabled state and the daily summary with the arrow keys, and saves with `s`.
The time zone is picked from the same IANA list the routine editor uses in every client
(desktop `TimeZonePicker.tsx`, Android `ZonePicker.kt`, the iPhone `TimeZonePicker` sheet,
the terminal's typed zone), as are the summary's hour and the quiet windows.

## Per-device notification overrides (51)

The same document carries `deviceRules`: one entry per device key (the key its push
tickets are bound to), with a name, a `channel` (`push`, `inApp`, `off`, or empty to keep
the shared value), its own quiet window (both ends null keeps the shared one) and a
`digest` (`off`, `daily`, or empty). `setDeviceNotificationRule`/`clearDeviceNotificationRule`
save or forget one; `notificationRules` returns a `devices` list (the devices with a push
ticket plus any that only carry an override) so each client names its target.

The host applies the override per recipient in `remote::push`: an alert is sealed only for
the devices whose `delivery_for` says **Push**, a device that holds it by its own window
gets it in the next summary, and a silenced device is left out of the summary. A shared
rule set to **Off** (or **In app only**) still keeps every device quiet: an override can
only narrow what the shared rules allow. The host's tests cover a phone silenced while a
tablet holds its own lunch window, the rule-off precedence, and the summary skipping only
the device that opted out. Desktop, iPhone, Android and the terminal show one row per
device that edits the same four values, and a **Follow the shared rules** action clears it.

## The daily summary's preview (53)

`notificationDigest` (and the `pending` list `notificationRules` returns) is what the next
summary will carry. Each client previews it the way the host builds it: the title names one
bot with its count or says "N updates from your bots", and the newest three lines follow
(`digestPreviewLines` on desktop, `DigestPreview` in `codync-android-core`, `DigestPreviewView`
in the terminal's `notifications_preview.rs`). Their tests share the same cases as the host's
`digest_summary`, so a desktop, phone or terminal preview can't drift from the push.


## Push actions, Live Activities and widgets (45)

Approvals travel in the sealed push payload. An alert that carries an approval
(`needsInputApproval`) offers **Approve**, **Reject** and a text **Reply** on iOS, and Approve
and Reject answer the card's own `allow_once` and `reject_once` options; a question or a
takeover (`needsInput`) has no option to answer, so it offers only **Reply** and **Review
request**. Android answers the same two one-shot options and replies inline (with device unlock
where required); an option that would save a rule (`allow_always`, `reject_always`) opens the
card instead. A done, failed or paused alert offers only **Open**, and so does a digest: it is
its own entry, never replaces a bot's alert, and opens the bot list rather than replying to
whichever bot happened to be first.

The host names the category, not the client: `notify_with` sends `needsInputApproval` when the
sealed payload holds an approval and `needsInput` when it holds a question or a takeover, so
one kind of alert never shows a button that would do nothing.

A routine's Live Activity moves with each tool the run starts and fills at the end. The
relay passes the routine flag and its bounded step (no routine name or task text), and
ordinary status pushes and activity re-registration preserve them. The iPhone shows the
bar on the Lock Screen and Dynamic Island, with "Step 2 of 4" as the caption and a
**Stop Routine** button that cancels the run without opening the app.
Android's Live update and ongoing notification use the same step, and its
ongoing notification carries a **Cancel routine** action; its **Routines** widget lists
the next runs too, and touch and hold it, then **Edit widget**, follows one bot or all of
them. The Android State tab's gallery previews the same card. Desktop raises a system
notification with approval buttons when a bot starts needing the person while the window
is hidden; it lists each routine run with a **Stop run** action in the routines list.

`cancelRoutineRun {botId, runId}` stops one run: a queued run is cancelled at once, and a
run whose turn already started stops through the bot's Stop and ends as a cancellation, so
its pipeline links skip and it is never retried automatically. The host marks the run
`cancelled: true` and keeps the person's reason (`Cancelled by you`). Its `step` (index,
total, label) is what the Live Activity's per-step bar and caption read.

## Tests and limits

The host unit tests cover quiet windows, rule specificity, digest summaries and held digest
lines, per-device overrides and the summary a device opts out of, offline receipts, queued
drafts, draft conflicts, search terms and Live Activity payloads. The relay checks that
routine steps are passed through and that private task text is rejected. Android unit tests
cover digest actions, the summary preview and the routine widget's bot filter; the iPhone
package tests cover notification actions and the Live Activity progress payload. Client
tests cover notification rules, the per-device override and the summary preview
(`sync.test.ts` and `notification-preview.test.ts` run in the desktop's `npm test`). The
terminal writes drafts, reading anchors and draft conflicts through the same host methods,
edits notification rules, their per-device overrides and the summary preview through the
same `notificationRules` document as the other clients, and its own tests cover the
offline queue's draft coalescing, the conflict's reason, and the per-device override and
summary preview sheets.
