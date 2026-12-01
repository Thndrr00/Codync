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

Validation: host catalog tests and the Android decode test are written.
Builds, test execution and app E2E were explicitly prohibited for this task.
