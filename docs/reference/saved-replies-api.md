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

Name: 1–80 characters after trimming. Text: nonblank, at most 65,536 UTF-8 bytes,
preserved exactly. At most 200 replies per computer. Validation/storage errors use
the normal API error envelope with a sentence explaining what to correct. Existing
invalid saved data is reported, never replaced by an empty list. No agent turn runs.

This additive API needs no compatibility-floor change. An older host returns unknown
method; clients show the failure and a retry action rather than pretending the list
is empty. Writes are not queued offline.
