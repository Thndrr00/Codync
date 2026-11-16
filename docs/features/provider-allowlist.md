# Provider allowlist (local model and image providers)

A provider endpoint the user points Codync at — today the image provider (`setImageProvider`) — may run on the
computer itself or on its LAN (`http://127.0.0.1:11434/v1`, `http://192.168.1.20:8000/v1`). Reaching a private or
loopback address is a narrower permission than reaching a public one, so it is granted per exact host, never for a
whole range: `egress.allowlist` in this host's kv, set from Settings on the computer.

`host/src/security.rs` owns the list, `host/src/egress.rs` enforces it with `Policy::Provider`:

- A **public** address is reachable like any other public HTTPS host.
- A **loopback, private, CGNAT or unique-local** address is reachable only when the URL's host is one of the listed
  hosts (case-insensitive, IPv6 in brackets). Plain HTTP is allowed only to those addresses, as before.
- Link-local and reserved addresses (cloud metadata) are never reachable, listed or not.
- `Policy::Provider` is handed only to the provider's own endpoint. A download a provider names (a generated image's
  `url`) stays `Policy::Public`, so the allowlist can never widen an arbitrary download.

## API

- `securityAllowlist {}` → `{hosts: [string], max: 50}`.
- `setSecurityAllowlist {hosts: [string]}` → the same shape. Both are local-only: a paired phone can't widen what
  this computer reaches.

Entries are exact hostnames or IP addresses: trimmed and lowercased, an IPv4 address in canonical form, an IPv6
address in brackets (`[fd00::1]`). Wildcards, CIDR ranges, schemes, paths and ports are refused, as are spaces and
control characters; duplicates are dropped and the list holds at most 50. A corrupt store entry is dropped on read
rather than honored. Every change is recorded in the audit log ("The provider allowlist changed", with the hosts).

A provider URL on the local network that is not listed fails with one sentence saying to add its host to the
security allowlist.
