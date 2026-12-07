# Host HTTP API: calls and failures

Every client reaches the host with `POST /api/<method>` and one JSON body. A
caller is this computer's bearer token (loopback only) or a member's session
token, which acts as that person's device. The method groups live in
`host/src/api/`; `dispatch` in `host/src/api/mod.rs` applies permissions,
person scoping, audit and analytics before the method runs.

A failed call answers with its HTTP status and an RFC 9457 problem detail as
`application/problem+json`:

```json
{
  "type": "about:blank",
  "title": "Forbidden",
  "status": 403,
  "detail": "this device isn't allowed on that computer anymore",
  "error": "this device isn't allowed on that computer anymore"
}
```

`detail` is the sentence the person sees. `error` repeats it for clients that
predate problem details, so both kinds of client read the same text. The
builder is `host/src/api/problem.rs`; `error_status` in `host/src/api/mod.rs`
still decides the status for a given error.

Calls over the encrypted channel (phones, relay) carry the same status and
sentence as `err: {status, message}` in the channel's reply, so a client shows
one sentence wherever it runs. A channel write sends its key as `ik` in the
envelope next to `m` and `b`; the host enforces the same rule below and strips
the field before the method runs.

## Idempotent writes

A write a person starts once (a chat message, a new bot or group, an app
install, an approval answer, a routine run or save) may send an
`Idempotency-Key` header with a value the client makes for that action, at most
128 bytes:

```
POST /api/send
Idempotency-Key: 9b2f0c5e-2c1d-4a7e-9b52-7a1f3c0d8e11
```

The host runs the method once per `(caller, method, key)`. Repeating the same
body with the same key within 24 hours answers with the first successful
answer and does not run the method again, so an automatic retry can send the
same key without doing the work twice. The same key with a different body is
refused with `409` and "That Idempotency-Key was used for a different request.
Send a new key."; one already running answers `409` as well. A failed call is
not kept, so a retry with the same key runs it again. Keys and their answers
expire after 24 hours, and the host keeps the newest 2,000.

A request without the header behaves exactly as before. The check runs around
`dispatch` in `host/src/api/http.rs` and in `host/src/remote/channel.rs`, so no
method knows about it; the table and its cleanup live in
`host/src/store/idempotency.rs`. A chat message may use its `clientNonce` as the
key, which its own retry already reuses.
