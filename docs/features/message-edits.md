# Editing a message

A message the user wrote can be edited after it was sent. Every earlier version is kept, so a change can be compared
and undone. Only the user's own messages in this chat or a branch of it can be edited: a bot's reply is the agent's
word, and an approval card or notice isn't text.

## The host

- `editMessage {botId, entryId, text}` replaces the text and records the version it had. The last 30 versions of each
  message are kept in this computer's kv store (`message.edits.<entry>`), the text as it was before the first edit
  included. A message whose turn already ran keeps `editedFrom`, the text the agent answered, so the transcript says
  what the reply was to; `editedAt` is when the last edit was saved. The agent is not asked again: editing corrects the
  record, it does not start a new turn.
- `messageEdits {botId, entryId}` lists the versions, newest first, without their text: `version`, `at`, `chars` and
  whether it is the `current` one.
- `messageEditDiff {botId, entryId, from, to}` answers the line diff between two versions (`-` removed, `+` added,
  two spaces kept). Past 4 million line pairs it shows the whole text as replaced.
- `restoreMessage {botId, entryId, version}` saves an old version's text as the newest one, so the history keeps both.

The edits reach every device as the message's new `rev`, like a reaction. A refused edit (a bot's message, an empty
text, no change) changes nothing.

## Clients

- **Desktop:** a message's menu has **Edit**; the sheet shows the text, its history with **Compare** and **Restore**,
  and the diff in monospace. An edited message says ** (edited)**.
- **iPhone and Android:** the same menu entry and sheet; **Compare** shows the diff, **Restore** saves it.
- **Terminal:** pick a message and press `E`; `Tab` edits the text, `d` shows a version's diff, `r` restores it.

Additive: no `minApp` or `minHost` change. An older host has no `editMessage`, so the menu entry only appears where
the host answers it.
