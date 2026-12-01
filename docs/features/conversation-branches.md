# Conversation branches

A branch is a named side conversation of one bot. It has its own ACP session, its own composer draft, and its own
state, so work can continue without adding turns to the main chat. When it is done, the user brings it back as a
summary card in the main chat.

## Host

`branches` lists a bot's branches, newest first. `createBranch {botId, fromEntryId?, name, color}` opens one,
optionally from a message in the main chat, and announces it with a notice card. `updateBranch
{botId, branchId, action}` takes:

| Action | Effect |
| --- | --- |
| `rename` | Sets `name` and/or `color` (the `AVATAR_COLORS` palette) on an open branch |
| `archive` | Puts an open branch away without posting it |
| `reopen` | Opens a merged or archived branch again |
| `merge` | Posts the branch's result in the main chat and marks it `merged`; `summary` overrides the host's summary |

A branch's entries carry `threadId: "branch:<id>"`, so `send` with that `threadId` and `thread {rootId}` work like
any other side conversation. A merged or archived branch stays readable but refuses new messages until reopened.

The branch's first turn is told what it is: its name, that nothing flows back to the main chat, and the main
conversation before the branch started. Its session slot is `branch:<id>`; its entries stay out of the main chat.
The main chat's notice handles both the opening and the return, so clients can show the life of the branch inline.

## Clients

- **Desktop:** the chat's branch button opens the list, starting a branch from the newest message, with a name and
  color. Opening one shows its own transcript and composer; Bring changes back posts the summary.
- **iPhone and Android:** the conversation menu opens the branch list; a branch opens as its own thread sheet.
  The list offers Bring back, Archive and Reopen.
- **Terminal:** `B` opens the list; `n` creates, `↵` opens, `m` brings back, `a` archives and `o` reopens. The
  branch's own overlay has a one-line composer; `Ctrl+J` adds a newline.

Branches are limited to 50 open per bot. Names are made unique (`Review`, `Review (2)`) and are 1–60 characters.
