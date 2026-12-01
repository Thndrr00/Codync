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

## Clients

- **Desktop:** the outline button in the conversation chrome opens a filterable list (all, tools, artifacts,
  approvals, errors), folds each turn and jumps to it in the chat.
- **iPhone and Android:** a compact sheet groups the same turns and filters, without the jump (the chat's own
  list owns scrolling on a phone).
- **Terminal:** `O` opens the outline; `space` folds a turn, `↵` selects the bot and brings the turn's first entry
  into view, and `r` refreshes.
