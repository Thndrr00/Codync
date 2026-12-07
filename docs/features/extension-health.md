# Extension health

One place on each computer answers what its extensions are doing: MCP connectors and their tools,
the credential vault's references, plugins waiting for review, and the ACP adapters behind every
agent. The host owns all four panels; desktop, iPhone, Android and the terminal render the same
answers.

- **Desktop:** **Settings → Health** (the Extensions health page) has the complete panels, including
  Test all for the connectors, each adapter workaround with its issue links, its refresh, and the
  failure history.
- **iPhone / Android:** **Computer management → Extensions health** shows connectors with Test, Test
  all, Enable/Disable and Reinstall; vault references with Test, Rotate and their expiry; the plugin
  review queue with its risk badge, Review, the side-by-side file comparison, Approve and Revoke; and
  a compact summary of each adapter with its issue links and a refresh.
- **Terminal:** the actions menu's **Extension health** opens the same page. Arrows select a row,
  `t` tests, `T` tests all connectors, `x` turns a connector on or off, `i` reinstalls, `o` rotates,
  `e` sets an expiry, `A` refreshes the adapters, `a` approves, `v` revokes and `r` reloads.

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
- `lastTest` is when an explicit test last ran and whether it passed, with `attempts`: how many tries
  it took.
- `auth` is `signedIn`, `signedOut` or `none`.

Actions:

- `connectorTest {id}` runs the same `initialize` + `tools/list` handshake an install checks, records
  the result and returns `{status, toolCount, test}`. A failed attempt is retried twice with backoff
  (1 s, then 3 s) before it counts, so a slow server or a sign-in that just started isn't reported as
  broken; `attempts` in the record says how many tries it took. A server that can't start, times out or
  rejects setup after the retries is an error sentence, never a silent success.
- `connectorTestAll {}` tests every installed connector in turn, each with its own retries, and returns
  `{tested, passed, failed, results}`. One that fails doesn't stop the rest. The desktop, iPhone and
  Android pages and the terminal's `T` call the same action.
- `setConnectorEnabled {id, enabled}` turns it on or off for every bot, leaving its credentials and
  observed tools in place. The answer is the refreshed `connectorHealth` list.
- `reinstallConnector {id}` refreshes a Registry-backed connector's package (or a Composio
  connection), keeps its credentials and then tests it. Credentials are never printed; a refresh
  that still doesn't answer reports both facts.

The existing `connectorVerify` remains for the install flow; the health center uses
`connectorTest` so the UI has one name.

## Credential vault

`credentialVault {}` → `{items, count, due, soonDays}`. Each item is a reference, never a value:
`{id, label, service, serviceName, kind, slot, connectorId?, field?, updatedAt, fingerprint,
rotatable, requiresValue, testable, expiry}`.

- A vault record's id is `vault:<slot>`. Encrypted records only are listed; a record that doesn't
  decrypt is an error sentence rather than an empty entry.
- A connector field's id is `connector:<connector-id>:<field>` and points at the encrypted connector
  record. Local servers list environment names; hosted servers list header names.
- `updatedAt` and `fingerprint` come from `vault.meta.<slot>`, written on every save. The fingerprint
  is a short digest, never the value.
- `expiry` is `null` until the person sets one, then `{expiresAt, state, daysLeft, note}`: `state` is
  `expired`, `soon` (inside `soonDays`, 14) or `fine`. `due` counts the references expired or due
  soon; nothing about the value changes.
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

`credentialSetExpiry {id, expiresAt?, note?}` sets the date a credential stops working (`expiresAt`
in milliseconds, kept at noon of that day by the clients), or clears it with `expiresAt: null`.
`credentialReminders {}` → `{items, expired, soon, soonDays}` lists the references expired or due
soon. A daily host loop records one audit line per due credential (once a day each), so the reminder
shows in `credentialAudit` and the activity list without a second history.

`credentialAudit {}` → `{lines}`: the local security log's credential lines, newest first. Rotations,
tests and reminders are recorded by the same audit log as pairings and permission changes; a line
names the slot or connector field, never a value.

## Plugin review

`pluginReviewQueue {}` → `{items, count}` lists every installed plugin that is neither approved nor
revoked, with its permissions, file count and `risk`. `pluginReview {id, version}` adds the files with
a digest, the full permissions, `risk` and, when an earlier approved version exists, the diff since
it. `pluginDiff {id, from, to}` compares any two installed versions, including their `risk`.

`risk` is the approval's footprint in plain terms: `{level, reasons}`. A skill is `low` (it adds
instruction folders every bot reads); a `scenario` or `bundle` is `medium` (it creates bots, teams and
a group) or `high` (it also installs routines that run on their own schedule); a capability outside the
manifest's known set is `high`. The desktop, iPhone and Android pages show it as a badge in the queue
and the review, so a payload's reach reads at a glance.

`pluginFilePair {id, path, from?, to}` reads the same file from two installed versions — `from` when
given, else the newest approved version before `to` — for a side-by-side comparison: `{id, path, from,
to, left, right}`, each side `{size, text, truncated?, binary?}` or `null` when the file isn't in that
version. It never reads outside the plugin folder; text over 256 KB and binary files come back without
their text.

The queue cannot be skipped: staging always records `approved: false`, and `approvePlugin` is the
only operation that installs a payload. It re-reads the folder, checks its digest and only then
records approval. A bot has no method that stages or approves a plugin; the owner reviews it in a
client. Approve or revoke from the queue with the existing `approvePlugin` and `revokePlugin`.

See [Plugins](plugins.md) for the manifest, quarantine and install rules.

## ACP adapters

`acpAdapters {}` → `{adapters, checked, workaroundsPath, upstreamIssues}`. Each adapter is
`{id, name, description, version, installed, available, signedIn, health, workarounds,
upstreamIssues, failures}`.

- `version` is the ACP registry's pinned version when the registry knows the adapter.
- `health` is `ready`, `signedOut`, `unavailable` or `missing`, with one sentence.
- `workarounds` mirrors [ACP adapter workarounds](../reference/acp-adapter-workarounds.md): the
  defect, Codync's patch, the upstream issue (`upstream` as the row labels it, `links` the addresses
  it stands for) and the condition that removes the row.
- `upstreamIssues` is the subset of workaround rows with an issue or PR address, each
  `{label, url, links}`. At the top level, `upstreamIssues` lists every address once, with the
  adapters it belongs to (`{url, adapters}`), so a reviewer opens the real page instead of searching
  the table.
- `failures` is the adapter's bots' most recent error notices (at most eight), with the bot, time and
  a shortened message. It reads the existing chat history, so there is no second failure log.

`acpAdapters {refresh: true}` re-detects the CLIs and fetches the ACP registry (keeping the cached copy
when the fetch fails) before reading the panel, so the version it shows is the one an agent would
start. The desktop, iPhone and Android pages and the terminal's `A` call it; `refreshBackends` still
re-detects only the CLIs. The workarounds table is checked on every release; keep this panel's static
rows and the reference page in the same change.
