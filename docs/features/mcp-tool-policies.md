# MCP policies and execution receipts

The host owns tool policies for remote HTTP/SSE, local stdio commands and
connected Composio apps. Windows, Android and TUI expose **Tools & requests**
on installed connections. Apple implementations are excluded by instruction.
This boundary does not sandbox independent tools/network access in an ACP harness.

## Exact approvals and defaults

An explicit owner `allow`, `ask` or `deny` overrides the default. Otherwise the
connector's origin decides, ported from `CopilotKit/OpenBot`'s governed MCP:

- A connector installed from the shipped catalogue answers by its entry's
  reviewed write list. A tool the entry names as a write asks first; any other
  tool the server advertises is a read and defaults to Allow; a tool the server
  has not advertised yet asks.
- A custom server (a URL or command the user added, or the MCP Registry) has no
  reviewed list: every tool it offers asks, whatever its own `readOnlyHint`
  claims. An annotation is the server's word, not proof of no effects.
- The Composio broker Codync runs itself is neither: its annotations are
  Codync's own and are believed.

Defaults never come from caller arguments, and the owner may override any of
them. Reset restores the default above. The bot's profile lists the connectors
on this computer and which ones it holds, and tells it to ask the user to add
one it lacks instead of reaching that service through a browser, shell or
direct request.

The host saves exact arguments, tool, bot, connector and a one-hour expiration.
Limits are 128 KiB per request and 100 unexpired pending/approved requests per bot.
An approval accepts only request ID and decision. The original waiting proxy
claims the saved message atomically once and rechecks live authorization before
dispatch. Declined, expired and revoked requests cannot dispatch.

Proxy identity binds command, arguments, environment, target, headers and stable
OAuth configuration. Token refresh and cosmetic edits do not invalidate it.
Runtime replacement, removal and bot disablement revoke earlier authorizations;
replacement removes inherited catalog/policy state. Checks and claims share the
configuration lock.

Composio approves the actual provider tool slug and arguments, bound to account,
key and user. Dispatch rechecks that binding and reserves a second durable claim
before calling the provider. Repeating the dispatch API cannot repeat execution.
Missing/ambiguous success fields remain unknown outcomes. Credential/account
replacement revokes inherited policy state.

## Management and read-only recovery

The sheet contains overrides, an exact-argument request inbox, confirmed bulk
revocation and saved-result lookup by request ID. TUI: Ctrl+T opens a connection,
Tab switches tabs, Enter inspects/edits, `n` adds, Delete resets, `l` loads more,
Ctrl+X confirms revocation, and `g` opens receipt lookup. Receipts are read-only.

Actual JSON-RPC results/errors are saved as immutable receipts, up to 512 KiB.
The first result wins; a different replacement is refused. Receipts survive
restart and can be read via `getMcpToolResult {connectorId,id}` with Control
authorization, even after expiry/removal. Missing means **unknown**, not failure
or permission to execute again. `dispatched` is only a reservation. Receipts may
contain sensitive tool output and are stored like transcripts.

Owner APIs: `getMcpToolPolicy`, `setMcpToolPolicy`, `getMcpToolSettings`,
`resetMcpToolPolicy`, `listMcpToolCalls`, `getMcpToolCall`, `resolveToolCall`,
`revokeMcpToolCalls`, `getMcpToolResult`. Proxy preparation/claim/completion and
Composio dispatch methods require the local caller.

## Cancellation and validation

Readers observe cancellation and EOF during approval; overload fails closed.
Local processes use owned process trees/Windows Job Objects; revocation sends
MCP cancellation to the server. Remote transport follows no redirects, and
legacy SSE requires the same origin. Bounded queues drain actual replies before
shutdown where possible. A server may already have produced effects: cancellation
is cooperative and cannot guarantee rollback. Unknown outcomes and bridge
restarts never trigger automatic execution retries.

Fourteen interpreted Node/SQLite tests execute production schema/SQL for policy
transitions, management, defaults, receipts and provider execution claims. Eleven
tests exercise the actual Windows management model. Rust changes/regressions were
source-reviewed, not compiled or executed. Native and live provider checks remain
pending. No application was compiled or installed.
