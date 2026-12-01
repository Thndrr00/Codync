# Security center

Proposal 36. The host answers `securityCenter {}` with everything a person needs to judge who can
reach this computer; desktop (macOS, Linux, Windows), iPhone, Android and the terminal UI render it.

## What it reports

- `signKey`, `boxKey`: this computer's public signing and encryption keys (`remote/identity.rs`), to
  compare with what a phone shows when pairing.
- `devices`: every authorized device (`store/devices.rs`) with its public key, name, platform,
  `source` (`local` QR pairing or `account`), `scopes`, `createdAt`, `lastSeenAt`, `leaseUntil`,
  whether it is `connected` now, `isCurrent` (the caller) and `canRevoke`.
- `alerts` per device, worked out by the host: new in the last 24 hours, account lease expired,
  not seen for 90 days. They are heuristics, not intrusion detection.
- `activity`: the audit log (`audit.rs`), action and time only, at most 500 events and 90 days.
- `revocationNotice`, `activityNotice`: the copy every client shows next to them.

Account IDs, grant IDs, push tickets and audit details (which may hold names or peers) are never
included.

## Revoking

`revokeSecurityDevice { key }` goes through the same path as `revokeDevice` (disconnects the device,
drops its push and Live Activity tickets, revokes its cloud grant when it came through the account)
and is recorded in the audit log. This computer (`Caller::Local`: desktop app, terminal UI) may revoke
any device; a phone may revoke only itself (`canRevoke` is true only on its own row), anything else
is `Forbidden`.

## Clients

- Desktop: **Settings → Computers**, the Security center and Security activity cards
  (`SecurityCenterSection.tsx`; replaced the older authorized-devices list).
- iPhone / Android: **Manage computers → Security center** on the computer's card.
- Terminal UI: `^k` → **Security center** (`tab` device, `x` revoke, `y` confirm, `r` refresh).

Older hosts answer "unknown method"; clients show the error with a retry. Additive: no
`minApp`/`minHost` change.

Tests: `api::security_center` (phone sees only its own revoke, no account ID leaks, local revocation
removes tickets), iPhone `SecurityCenterTests`, Android `SecurityCenterTest`.
