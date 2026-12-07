# Conversation outline

`conversationOutline {botId, threadId?}` maps a conversation by turn. It reads the transcript the host already
stores (including trace entries), so it costs no new event stream and works for a main chat or a side
conversation (a document, Slack thread or branch).

Each turn returns:

- `turn`, `title`, `entryId` (its first entry) and `lastEntryId`;
- `startedAt`, `endedAt`, `durationMs`, and a `status` of `done`, `working`, `queued` or `error`;
- `userMessages`, `agentReplies`, `tools` (`kind`, `title`, `status`), `artifacts` (`id`, `title`), `approvals`,
  `pendingApprovals` and `errors`.

`totals` sums the turns, time, tools, artifacts, approvals and errors. Time comes from entry timestamps inside
each turn; tools and artifacts come from the entries and artifact cards the turn wrote. An error is a failed tool
or an error notice; a queued turn that has no final reply stays `queued`, and a user turn with no answer yet is
`working`.

## Search and jump

Every client lets a person search the turns and jump to one; the search and the jump read the same fields in
every client so they narrow and land the same way.

- The **search** is one case-insensitive term matched against a turn's title, a tool's kind or title, an
  artifact's title, or one of its errors. An empty search keeps every turn. It is a client-side filter over the
  turns the host already sent, not a host method, so it works the same offline.
- The **jump** places the turn's first entry (`entryId`) in view in the chat; a client with a scrolling chat list
  folds the outline away and shows the entry. This reuses whatever a client already uses to open a message from
  search: `focus_entry` in the terminal, `entryOpen` on iPhone, `focusEntry` on Android.

## Clients

- **Desktop:** the outline button in the conversation chrome opens a filterable list (all, tools, artifacts,
  approvals, errors) with a search field; it folds each turn and jumps to it in the chat.
- **iPhone and Android:** a compact sheet groups the same turns and filters, with a search field; tapping a turn
  closes the sheet and places that turn's first entry in the chat.
- **Terminal:** `O` opens the outline; `/` opens a search (`esc` closes it, `↵` jumps to the first match),
  `space` folds a turn, `↵` selects the bot and brings the turn's first entry into view, and `r` refreshes.
