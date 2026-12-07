# Third-party notices

Codync's own license is in `LICENSE` and `NOTICE`. Where a file adapts or ports code from another project, the file's
header names it, and the project's notice is kept here.

## Mercury Agent

Used in: `host/src/agent/blocklist.rs` (the list of forbidden shell commands, ported from
`src/capabilities/shell/blocklist.ts`, with changes: literal-star semantics for the root patterns, extra variants, and
chain and wrapper handling).

Source: https://github.com/cosmicstack-labs/mercury-agent

MIT License

Copyright (c) 2026 Cosmic Stack

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit
persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

## CopilotKit OpenBot

Used in: `host/src/market/copilotkit/apps.json` (the reviewed connector catalogue, ported from
`server/src/plugins/catalogue.ts`), `host/src/market/copilotkit/install.rs` (the per-app bridge, in
design from `server/src/plugins/`) and `host/src/market/guide/key_guides.json` (the connection
guides, the plain field labels and the "needs a key" wording, from `server/src/plugins/key-guides.ts`,
`server/src/plugins/app-names.ts` and `app/src/lib/enablement-notes.ts`, with the copy changed to
name Composio as the broker and without the approvals clause). `host/src/agent/bot/governance.rs`
(the credential inspection behind a tool call's caution) is a port of the server's
`content-governance.ts`. `host/src/api/idempotency.rs` and `host/src/store/idempotency.rs`
(idempotent writes keyed by `Idempotency-Key`, 24 hours, from `api/openapi/common.yaml`).
`host/src/agui/allowlist.rs` (private agent endpoints by name, from `AGENT_ENDPOINT_ALLOWED_HOSTS`:
exact host or host:port, URL and wildcard entries refused, and cloud credential addresses never
allowed). `tools/import-openbot-tenant.mjs`,
`host/src/market/openbot/tenant.json` and `host/src/market/openbot/tenant.rs` (the tenant package's
`agents.yaml`/`agents/` bot format, its `built-in`, `remote-ag-ui` and `remote-mastra` kinds, and the
example package's two built-in prompts, from `docs/configuration.md` and `examples/fintech/`; the
YAML reader is rewritten and reads no environment values). `host/src/whatsapp/outgoing.rs` (the
words a pending card accepts on WhatsApp, from `src/backend/messaging/whatsapp/whatsapp-events.ts`).

Source: https://github.com/CopilotKit/OpenBot

MIT License

Copyright (c) 2025 CopilotKit

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit
persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

## Rakazo

Used in: `apps/desktop/src/shared/agent-import.ts` and `host/src/chat/memory/agent_import.rs` (importing the folder of an
OpenClaw or Hermes agent: the file lists of each format, the credential shapes, Hermes' `§` memory separator and bundled
skill manifest, OpenClaw's identity parsing). Ported in design from `packages/core/src/agent-import/`; the code is
rewritten, not copied, and changed from the original: one small module, no archive reader, no Rakazo contracts; the
Rust side re-implements the credential shapes without regular expressions.

Source: Rakazo, `packages/core/src/agent-import/`

Licensed under the Apache License, Version 2.0 (https://www.apache.org/licenses/LICENSE-2.0). The original has no NOTICE
file; this entry is the attribution. Unless required by applicable law or agreed to in writing, software distributed under
the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND.
