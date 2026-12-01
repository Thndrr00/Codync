# Extension health

One place on each computer answers what its extensions are doing: MCP connectors and their tools,
the credential vault's references, plugins waiting for review, and the ACP adapters behind every
agent. The host owns all four panels; desktop, iPhone, Android and the terminal render the same
answers.

- **Desktop:** **Settings → Health** (the Extensions health page) has the complete panels, including
  every adapter workaround and the failure history.
- **iPhone / Android:** **Computer management → Extensions health** shows connectors with Test,
  Enable/Disable and Reinstall; vault references with Test and Rotate; the plugin review queue with
  Review, Approve and Revoke; and a compact summary of each adapter.
- **Terminal:** the actions menu's **Extension health** opens the same page. Arrows select a row,
  `t` tests, `x` turns a connector on or off, `i` reinstalls, `o` rotates, `a` approves, `v` revokes
  and `r` reloads.

A host that predates a panel answers an unknown method; its client hides that panel rather than
showing an empty or made-up state.

## Connector health

`connectorHealth {}` → `{items}`. One item per installed MCP server and connected Composio app:
`{id, name, description, kind, auth, url, keys, enabled, bots, tools, toolCount, lastFailure,
lastTest}`.

- `tools` is the observed catalog with each tool's `{tool, mode, explicit}`. `mode` is the policy the
  next call gets (`allow`, `ask`, `deny`).
- `enabled` is true when at least one bot has the connector on; `bots` names them.
- `lastFailure` is the host's classified last failure (`auth`, `unreachable` or `tool`) with its
  message and time. A successful check clears it.
- `lastTest` is when an explicit test last ran and whether it passed.
- `auth` is `signedIn`, `signedOut` or `none`.

Actions:

- `connectorTest {id}` runs the same `initialize` + `tools/list` handshake an install checks, records
  the result and returns `{status, toolCount, test}`. A server that can't start, times out or rejects
  setup is an error sentence, never a silent success.
- `setConnectorEnabled {id, enabled}` turns it on or off for every bot, leaving its credentials and
  observed tools in place. The answer is the refreshed `connectorHealth` list.
- `reinstallConnector {id}` refreshes a Registry-backed connector's package (or a Composio
  connection), keeps its credentials and then tests it. Credentials are never printed; a refresh
  that still doesn't answer reports both facts.

The existing `connectorVerify` remains for the install flow; the health center uses
`connectorTest` so the UI has one name.

## Credential vault

`credentialVault {}` → `{items, count}`. Each item is a reference, never a value:
`{id, label, service, serviceName, kind, slot, connectorId?, field?, updatedAt, fingerprint,
rotatable, requiresValue, testable}`.

- A vault record's id is `vault:<slot>`. Encrypted records only are listed; a record that doesn't
  decrypt is an error sentence rather than an empty entry.
- A connector field's id is `connector:<connector-id>:<field>` and points at the encrypted connector
  record. Local servers list environment names; hosted servers list header names.
- `updatedAt` and `fingerprint` come from `vault.meta.<slot>`, written on every save. The fingerprint
  is a short digest, never the value.
- `service`/`serviceName` link the reference to what uses it: n8n, OpenDesign, ComfyUI, Linear,
  Notion, Figma, GitHub, Discord, Slack, Telegram, Composio, company sign-in or the connector itself.

`credentialRotate {id, value?}` replaces a value. A provider key needs `value` (the new key from that
provider); Codync-owned secrets (`opendesign.token`, the design webhook secret, the SCIM token) are
generated when no value is given. Rotating the OpenDesign token restarts a running studio so its
daemon picks up the new token. Connector fields are replaced inside the connector record and every
bot that uses it refreshes its tools.

`credentialTest {id}` decrypts the record and, for OpenDesign, Linear, Notion and Figma, asks the
service whether it accepts the value. Other records report that the encrypted record opens. The
answer is `{ok, message, toolCount?, testedAt}`.

`credentialAudit {}` → `{lines}`: the local security log's credential lines, newest first. Rotations
and tests are recorded by the same audit log as pairings and permission changes; a line names the
slot or connector field, never a value.

## Plugin review

`pluginReviewQueue {}` → `{items, count}` lists every installed plugin that is neither approved nor
revoked, with its permissions and file count. `pluginReview {id, version}` adds the files with a
digest, the full permissions and, when an earlier approved version exists, the diff since it.
`pluginDiff {id, from, to}` compares any two installed versions.

The queue cannot be skipped: staging always records `approved: false`, and `approvePlugin` is the
only operation that installs a payload. It re-reads the folder, checks its digest and only then
records approval. A bot has no method that stages or approves a plugin; the owner reviews it in a
client. Approve or revoke from the queue with the existing `approvePlugin` and `revokePlugin`.

See [Plugins](plugins.md) for the manifest, quarantine and install rules.

## ACP adapters

`acpAdapters {}` → `{adapters, checked, workaroundsPath}`. Each adapter is
`{id, name, description, version, installed, available, signedIn, health, workarounds,
upstreamIssues, failures}`.

- `version` is the ACP registry's pinned version when the registry knows the adapter.
- `health` is `ready`, `signedOut`, `unavailable` or `missing`, with one sentence.
- `workarounds` mirrors [ACP adapter workarounds](../reference/acp-adapter-workarounds.md): the
  defect, Codync's patch, the upstream issue (if any) and the condition that removes the row.
- `upstreamIssues` is the subset of workaround rows with an issue or PR address.
- `failures` is the adapter's bots' most recent error notices (at most eight), with the bot, time and
  a shortened message. It reads the existing chat history, so there is no second failure log.

`refreshBackends` still re-detects the CLIs; the desktop and terminal call it before reading the
panel again. The workarounds table is checked on every release; keep this panel's static rows and
the reference page in the same change.
