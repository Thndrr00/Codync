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

## Global search (43)

`globalSearch {query}` returns bots, messages, artifacts, workspace files, routines and
settings, each with an action (`openBot`, `openMessage`, `openArtifact`, `openFile`,
`openRoutine`, `openSettings`). The desktop `⌘K`/`Ctrl+K` palette, the iPhone and
Android "Search everything" sheet, and the terminal share the same host rows. An empty
query lists the roster, routines and settings; files are walked with a bounded depth and
skip dependency/build folders.

## Notification rules and quiet hours (44)

`notificationRules`/`setNotificationRules` own the document: a time zone, global quiet
hours, `digest: off|daily` with an hour, and rules matched by bot, event
(`all`, `done`, `needsInput`, `failed`, `paused`), channel (`push`, `inApp`, `off`) and
an optional rule-specific window. The most specific enabled rule wins before the push
is sealed. Quiet hours and a daily digest hold alerts in `sync.digest.v1`; the host sends
one summary when the window opens (or once a day at the chosen hour). `notificationDigest`
previews what waits and `flushNotificationDigest` sends it now.

## Push actions, Live Activities and widgets (45)

Approvals travel in the sealed push payload. iOS adds **Approve**, **Reject** and a text
**Reply** to the notification; Android already answers approvals and replies inline
(with device unlock where required). A digest notification offers only **Open**.

A routine's Live Activity moves with each tool the run starts and fills at the end.
Ordinary status pushes preserve the routine flag and progress. The iPhone adds a
Routines widget (the next runs from the shared snapshot) and a progress bar on the
Live Activity; Android keeps its approval cards in the Overview widget. Desktop raises a
system notification with approval buttons when a bot starts needing the person while
the window is hidden.

## Tests and limits

Host unit tests cover quiet windows, rule specificity, digest summaries, offline
receipts, draft conflicts, search terms and Live Activity payloads. Client tests cover
notification rules and the offline queue. The terminal writes drafts and reading anchors
through the same host methods; its palette and notification-rule sheet remain app-only.
