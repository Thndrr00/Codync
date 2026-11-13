# Design systems

A design system is the brand contract a bot follows when it makes anything visual: an HTML artifact, a deck, an
email, an image brief. The host owns the catalog and turns the one a bot picked into a compact brief in that bot's
profile, so every client shows the same choices and the agent needs no client to know about design.

A bot without one is told nothing extra. Its artifacts are still made, just without a shared look.

## The catalog

Five systems ship with the host (`host/src/design/catalog.rs`). They are Codync's own; no third-party brand assets
are bundled.

| Id | Name | Looks like | For |
| --- | --- | --- | --- |
| `neutral` | Neutral Modern | Black and white, system type, gray surfaces | Product work; the safe default |
| `editorial` | Warm Editorial | Warm paper, display serif headings, generous margins | Reports, stories, long reading |
| `terminal` | Terminal | Monospace, dark, dense, aligned columns | Dashboards, logs, technical readouts |
| `bold` | Bold Display | Huge type, hard edges, one saturated accent | Launches, pitches, covers |
| `product` | Soft Product | Tinted surfaces, soft shadows, blue action color | Dashboards, settings, data |

`designSystems {}` returns `{systems: [{id, name, description, swatch: {background, surface, text, accent}}]}`.
The brief itself stays on the host and is never sent to clients.

## Picking one

`updateBot {id, designSystem}` saves the id on the bot (`BotConfig::design_system`). `designSystem: null` clears it.
An unknown id, or an empty string, is refused when the bot is saved (`hub/validate.rs`), whoever saves it: a client,
a managing bot or the host.

There is no new table: the choice lives with the bot, travels in every bot payload and survives updates.

## What the agent hears

`chat::context::render` adds the system's brief after the skills block, as its own section, only when the bot has one:

```
Design system: Terminal (terminal). Follow it for anything visual you make …
Palette: background #0b0b0b; surface #141414; text #e8e8e8; …
Type: ui-monospace (…), 13px/1.5; headings uppercase …
```

The brief covers palette, type, shape, layout and rules, in about a kilobyte. It is part of the frozen prompt
snapshot, so the prompt cache stays warm; changing the system is an identity change, announced once on the next
message as part of `<agent_profile_update>` and folded into the snapshot at the next compaction. A session already
running therefore picks it up without a restart.

Limits: a brief is at most 8 KiB (`design::MAX_BRIEF`). The ids are fixed by the host; an older host reading a bot
saved by a newer one ignores an id it doesn't know instead of failing the turn.

## Clients

The picker belongs in every client: one row in the bot's settings with a swatch and the name, fetched with
`designSystems` and saved with `updateBot`; clearing it is an explicit "None" choice. The host's `hello` version gates
the control, like the Library's.

Implementation status: the host (catalog, validation, profile brief, profile update, API) and all four clients
implement the picker. iPhone and Android still need their builds and emulator checks (they were written on Windows,
without Xcode or an emulator); their model decoding and draft plumbing are covered by unit tests.

## Compatibility

Additive. `designSystems` is a new method; bots saved before it have no `designSystem` and behave exactly as before.
No `minApp` change is needed.

## Not yet

- Imported systems (a folder with `DESIGN.md` and `tokens.css`, OpenDesign style).
- A system per workspace or group, inherited by its bots.
- A per-artifact override ("this one in Terminal").
- Export, decks and a lint that reads the system's tokens (the lint that ships checks the document, not the palette).
