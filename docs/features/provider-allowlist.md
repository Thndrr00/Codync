# Provider allowlist (local model, image and audio providers)

A provider endpoint the user points Codync at — today the image provider (`setImageProvider`) and the audio
provider (`setAudioProvider`) — may run on the computer itself or on its LAN (`http://127.0.0.1:11434/v1`,
`http://192.168.1.20:8000/v1`). Reaching a private or loopback address is a narrower permission than reaching a
public one, so it is granted per exact host, never for a whole range: `egress.allowlist` in this host's kv, set from
Settings on the computer.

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
- `providerPresets {}` → `{presets: [{id, name, url, models, notes?}]}`: the short list Settings offers (OpenAI,
  Atlas Cloud, Azure OpenAI, Google Gemini, Ollama, LM Studio, vLLM). A preset is a filled-in form, not a
  permission: reaching its host still follows this list.
- `testProvider {url, key?}` → `{ok, status, models?, error?}`. It GETs `{url}/models` with the key the person just
  typed, for at most 8 seconds, under `Policy::Provider`. It is local-only (a key is entered at the computer), and
  a redirect to another host is never followed. `models` is omitted when the answer isn't JSON.

The image and audio provider calls, voice's provider calls and `testProvider` all use `security::client`, so they share
one policy and one redirect rule.

Entries are exact hostnames or IP addresses: trimmed and lowercased, an IPv4 address in canonical form, an IPv6
address in brackets (`[fd00::1]`). Wildcards, CIDR ranges, schemes, paths and ports are refused, as are spaces and
control characters; duplicates are dropped and the list holds at most 50. A corrupt store entry is dropped on read
rather than honored. Every change is recorded in the audit log ("The provider allowlist changed", with the hosts).

A provider URL on the local network that is not listed fails with one sentence saying to add its host to the
security allowlist.
