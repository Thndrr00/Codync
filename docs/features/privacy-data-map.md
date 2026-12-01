# Privacy data map

Proposal 39 adds `privacyDataMap {}` to the host API. Desktop (all platforms),
iPhone, Android and TUI render the same host-owned catalog. No client scans storage.

The response has `policyUrl` and `entries`, each with `id`, `title`, `location`,
`retention`, `egress` and `manageUrl`. Management links explain existing export and
deletion flows. These are policy descriptions, not byte counts or a live inventory.
The catalog includes local work, memory history, artifacts/public links, credentials,
audit activity, accounts/devices, encrypted cloud backups, relay queues, analytics and
voice/push.

Paired callers with control scope may read it. Pairing callers and screen-only
callers are refused by the existing permission gate. No path, key, credential,
message or account identifier is included. Older hosts return unknown method;
clients show the error and offer retry. No compatibility floor changes.

Tests: host `privacy::tests` checks every category has storage, retention, egress
and a management link; iPhone `PrivacyDataMapTests`, Android `PrivacyDataMapTest`
and the desktop type keep the same shape.
