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

## Push actions, Live Activities and widgets (45)

Approvals travel in the sealed push payload. An alert that carries an approval
(`needsInputApproval`) offers **Approve**, **Reject** and a text **Reply** on iOS, and Approve
and Reject answer the card's own `allow_once` and `reject_once` options; a question or a
takeover (`needsInput`) has no option to answer, so it offers only **Reply** and **Review
request**. Android answers the same two one-shot options and replies inline (with device unlock
where required); an option that would save a rule (`allow_always`, `reject_always`) opens the
card instead. A done, failed or paused alert, and a digest, offer only **Open**.

The host names the category, not the client: `notify_with` sends `needsInputApproval` when the
sealed payload holds an approval and `needsInput` when it holds a question or a takeover, so
one kind of alert never shows a button that would do nothing.

A routine's Live Activity moves with each tool the run starts and fills at the end.
Ordinary status pushes preserve the routine flag and progress. The iPhone adds a
Routines widget and a progress bar on the Live Activity; Android's Routines widget
lists the next runs too, and its Overview widget keeps the approval cards. Desktop
raises a system notification with approval buttons when a bot starts needing the person
while the window is hidden.

## Tests and limits

Host unit tests cover quiet windows, rule specificity, digest summaries and held digest
lines, offline receipts, queued drafts, draft conflicts, search terms and Live Activity
payloads. Client tests cover notification rules and the offline queue (`offline-queue.test.ts`
runs in the desktop's `npm test`). The terminal writes drafts, reading anchors and draft
conflicts through the same host methods; notification rules are edited in the desktop,
iPhone and Android apps, and the computer applies one shared document to every client.
