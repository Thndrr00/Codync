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
one sentence wherever it runs.
