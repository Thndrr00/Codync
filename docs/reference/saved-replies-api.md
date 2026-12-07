# Saved replies API

All methods require Control scope and a visible, non-deleted `botId`. Replies live on
this computer; a global reply is shared by its bots, not by other computers.

- `savedReplies {botId}` returns `{replies: [{id, botId, name, text}]}`. A null reply
  `botId` means global. Only global replies and this bot's replies are returned.
- `saveReply {botId, id?, scope: "bot"|"global", name, text}` creates a reply, or
  replaces the named `id`. The response is the same list. IDs survive edits. An ID
  belonging to another bot is refused. Names are unique in a scope ignoring case.
- `deleteReply {botId, id}` removes a reply available to this bot and returns the
  list. Clients only remove it after a successful response.
- `expandSavedReply {botId, text}` returns `{text, variables}`: `text` with every known
  variable filled for this chat and computer right now, and the `variables` that were
  filled (`[{name, value}]`), once each in the order they first appear. It stores
  nothing; a client uses it to preview a reply and to insert its expanded text.

Name: 1–80 characters after trimming. Text: nonblank, at most 65,536 UTF-8 bytes,
preserved exactly. At most 200 replies per computer. Validation/storage errors use
the normal API error envelope with a sentence explaining what to correct. Existing
invalid saved data is reported, never replaced by an empty list. No agent turn runs.

## Variables

A reply's text may hold a placeholder in double braces; `expandSavedReply` fills the
ones this host knows and leaves every other exactly as typed (so a bot's own
`{{topic}}` reaches it intact):

| Variable | Filled with |
| --- | --- |
| `{{bot}}` | The bot's name for this chat |
| `{{computer}}` | This computer's host name |
| `{{date}}` | Today's date, `YYYY-MM-DD`, local time |
| `{{time}}` | The current time, `HH:MM`, local time |
| `{{datetime}}` | Both, `YYYY-MM-DD HH:MM`, local time |

The expansion is at most 64 KB; a reply that grows past it is refused rather than
truncated. A client that sends a reply without asking for expansion inserts the text
as saved, so an older host still works; the pickers on every client now insert the
expanded text and offer a preview of it.

This additive API needs no compatibility-floor change. An older host returns unknown
method; clients show the failure and a retry action rather than pretending the list
is empty, and fall back to the unexpanded text when only `expandSavedReply` is
missing. Writes are not queued offline.
