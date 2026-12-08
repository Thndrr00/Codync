# OpenBot marketplace content

The agents and skills under this folder are imported from the OpenBot marketplace
(Apache License 2.0, Copyright 2026 Synthetify Labs sp. z o.o.). Codync keeps the text and adds the
fields its own catalog uses. The import script is `tools/import-openbot-catalog.mjs`.

Connector listings are a different upstream catalogue, from `CopilotKit/OpenBot`: see
`host/src/market/copilotkit/NOTICE.md`.

`tenant.json` is a team's tenant package (`agents.yaml` and `agents/`) imported from
`CopilotKit/OpenBot` (MIT, Copyright 2025 CopilotKit) by `tools/import-openbot-tenant.mjs`; the
example profiles come from its `examples/fintech`. See `THIRD-PARTY-NOTICES.md`.

Individual skills carry their own upstream source and licence:

- `secure-code-guidance`, `repository-threat-model`: openai/skills (Apache-2.0).
- `distinctive-frontend-design`, `internal-communications`, `decision-quality-check`: anthropics/skills.
- `pstack-*`: pstack by Lauren Tan, MIT License. The licence and notice sit beside
  `skills/pstack-poteto-mode`.

The full Apache License is in `LICENSE-APACHE-2.0.txt`.
