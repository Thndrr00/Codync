# OpenBot (CopilotKit) 1.0 → Codync: status

Reference: `github.com/CopilotKit/OpenBot` (MIT app), latest tag v1.1.1, plus the
nightly `nightly-labs/openbot` 0.65.0 for the earlier F cards. This page tracks what came over and
what is deliberately left out; it is not a roadmap promise.

## In Codync

| OpenBot capability | Codync home |
| --- | --- |
| AG-UI agents (server and provider) | `host/src/agui`, backend `agui` |
| Private AG-UI endpoints by name: exact host or host:port, URL and wildcard entries refused, cloud addresses never allowed, checked on save and on every run | `host/src/agui/allowlist.rs`, Settings > Allowed agent endpoints |
| A2A between computers | `host/src/a2a`, network letters |
| Channels: Slack, Teams, Signal, Matrix, Discord, Telegram, WhatsApp | `host/src/{slack,teams,signal,matrix,discord,telegram,whatsapp}` |
| Native channel approvals (Block Kit, Adaptive Cards, components, keyboards, numbered) | `host/src/channels/render.rs` |
| Policy: named CEL rules, Cedar accepted through a bridge, deny before allow, fail closed, presets, what-if | `host/src/policy` |
| Governed MCP: the reviewed catalogue decides which tools are writes; a custom server's own read-only hint is never believed; a bot is told which connectors exist and which it holds | `host/src/mcp/classification.rs`, `host/src/market/mod.rs` |
| API failures as RFC 9457 problem details, keeping the sentence older clients show | `host/src/api/problem.rs` |
| Idempotent writes: an `Idempotency-Key` header, or `ik` in a channel envelope, makes a repeated API write replay its first answer for 24 hours | `host/src/api/idempotency.rs`, `host/src/store/idempotency.rs` |
| People, roles, device binding, member-scoped MCP | `host/src/people.rs` |
| Invites, sessions and member sign-in, including Google, Microsoft or Okta over OpenID Connect | `host/src/members.rs`, `host/src/members/signin` |
| Routine safeguards: 15-minute floor, 20 enabled, pause after 10 failures | `host/src/routines/guardrails.rs` |
| Component gallery and playground | `host/src/components` |
| Declarative blocks (A2UI-style) | `host/src/declarative` |
| Tenant packages as ready-made bots (`agents.yaml`, `agents/`) | `tools/import-openbot-tenant.mjs`, `host/src/market/openbot/tenant.rs` |
| View state and named actions | `host/src/views` |
| Dictation threads, local voice server, Supertonic, xAI, Groq | `host/src/voice` |
| Commit co-author trailer | `host/src/chat/commit_coauthor.rs` |
| Docker/Compose deployment | `Dockerfile`, `docker-compose.yml` |
| Offline mocks (provider, MCP, A2A, AG-UI) | `host/src/testing` |
| Computer activity trail and human takeover: `computer.help_requested`, `computer.control_taken`, `computer.control_released`; bot actions refused while a person drives | `host/src/computer/control.rs`, `host/src/chat/takeover.rs`, `host/src/store/computer_activity.rs` |
| Bot shell environment limited to PATH, locale, TERM and proxies | `host/src/shell.rs` |
| Skills are instructions, not capabilities: a personal skill attaches only to bots of its author's person, deployment skills are the owner's or an admin's, and a bot holding `skill-creator` drafts one that is saved only when the person presses Save on its card (Discard saves nothing) | `host/src/chat/skill_writer.rs`, `host/src/market/skills.rs` |

Earlier F cards (0.58–0.65) are recorded in `docs/guides/openbot-gap-census.md`.

## Added after the first pass

- Member accounts with invite links or company email, a Control-scoped
  session tied to a person, and revocation.
- Member sign-in with Google, Microsoft or Okta over OpenID Connect, with the
  first administrator from a configured email list, offered by the desktop app
  and the web client ([provider setup](../reference/sign-in-providers.md)).
- A browser web client in `web/app/app` with a loopback bridge.
- Per-bot Docker containers with gVisor when available and a local
  fallback, plus Automatic Learning with approval before saving a fact.
- The computer activity trail and the takeover words in the iPhone's screen
  viewer: the same bounded rows, newest first, as the desktop computer panel,
  and the same "who drives" sentences with Take control and Hand back.

## Out of scope, with reasons

- **Hosted servers and paid plans**: OpenBot sells hosting; Codync has its own cloud and computers.
  The local mini-app limit (`F11.16`) is a guardrail, not a plan.
- **CopilotKit Intelligence**: separately licensed; Codync's memory, beliefs and routines are its own.
- **Full Kubernetes/Helm workspace**: Codync's host is one binary; the Docker image is the supported
  self-hosting path.
- **Native model runtime**: a local OpenAI-compatible voice server covers dictation/TTS.

## Validation

No builds, tests, typechecks or end-to-end runs have been executed on this branch by instruction
("no compiles"). Before merge: `cargo fmt/clippy/test`, desktop `npm run typecheck && npm test`, the
Gradle checks, the iPhone package tests, the app walkthroughs, and the manual `cloud/` deploys.
