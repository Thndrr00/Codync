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

## Templates and themes

`designTemplates {}` returns `{templates, themes}`. A template names its `id`, `name`, `mode`
(`page`, `deck` or `email`), its `scenario` and the `outline` a bot follows. The catalog ships the
eight general templates plus fifteen deck variants named `deck-<theme>-<style>`: the theme picks
the palette and the style picks the structure, so the same outline can be asked for in another
look. A theme is `{id, name, background, text, accent, muted}`; the twelve themes are `swiss`,
`editorial`, `midnight`, `terminal`, `bold`, `sage`, `ocean`, `citrus`, `rose`, `mono`, `cobalt`
and `sand`. Both lists are static data in `host/src/design/templates.rs`; adding one is additive
and older clients ignore the fields they don't know.

## Image prompts

`designPrompts {}` returns `{prompts, categories}`: twenty-four attribution-free briefs in six
categories (`editorial`, `cinematic`, `product`, `portrait`, `infographic`, `3d`), four per
category. A prompt is `{id, name, category, aspect, prompt}`: `aspect` is the shape to request
(`4:5`, `16:9`, `1:1`, …) and `prompt` is the brief itself, with bracketed placeholders for what
the user replaces. The catalog is static data in `host/src/design/prompts.rs`; it names no
photographer, studio or artist, and inserting a prompt only fills a composer: the host never calls
an image provider by itself.

## Bundled design skills

Nine design skills ship with the host as plain `SKILL.md` files
(`host/src/market/design_skills/`), browsable and installable with no network: `critique`,
`handoff`, `a11y-audit`, `deck-outline`, `deck-export`, `brand-extract`, `export-code`,
`figma-to-code` and `refresh-codebase`. `export-code` turns an approved artifact into React,
Next.js or Vue components with typed props and design-system tokens; `figma-to-code` turns an
exported SVG or Figma export in the workspace into the same kinds of components, one per frame,
with the layer names preserved and every value in a token; `refresh-codebase` aligns an existing
repository to its `DESIGN.md` in small, checked commits and opens a PR with the token mapping.

## Importing a design package

`importDesignPackage {path, botId}` reads a local `.zip` of HTML, SVG or a Penpot export and
unpacks it into that bot's workspace under `design-imports/<name>/`, where `<name>` is the zip's
file name as a slug. It accepts a zip of at most 20 MB on disk and 20 MB unpacked, with at most
200 files, and refuses a package with no HTML, SVG or Penpot file (a Penpot export's
`manifest.json` or its `pages/` files). Paths that leave the folder, links, hidden files,
`node_modules` and nested archives are skipped and listed under `skipped`. The answer is
`{name, path, count, bytes, files: [{path, bytes}], skipped}`; a second import with the same name
lands in `<name>-2` instead of replacing the first. Like the bot export import, this method reads a
path on the computer, so only the computer itself may call it.

## The OpenDesign studio Codync runs

The desktop app can run an OpenDesign studio of its own (`host/src/opendesign.rs`, the n8n
pattern): the bundle beside the host (`resources/opendesign`) or a folder the person chooses,
started on a free port with `OD_API_TOKEN` from the credential vault, and stopped without
orphans. Its data lives in `userData/opendesign`. When no install is present the state is
`missing`, with one sentence and the folder the studio belongs in.

`openDesignStatus {}` returns `{enabled, state, error, url, port, path, logTail, space}`, and
`setOpenDesignService {enabled?, path?, port?, restart?}` manages it. `restart` is Update: the
daemon comes back from the files on disk, which is what an app update needs.

The window is a shell, not an embedded editor: it loads the daemon's own web UI at its root, signs
every request to that origin with the stored token, keeps navigation on it and sends other links to
the system browser. Nothing of OpenDesign is compiled into Codync's renderer, and this step packages
nothing: it opens the OpenDesign the person already runs on this computer, or the studio the host
runs when that bundle is installed (below). `designStudio` (loopback only) returns the running
studio's URL and token, so it opens signed in; `designSource` reports it as `managed: true` and the
project and file methods prefer it while it runs. With the studio off, the person's own connection
(`setDesignSource`) is used exactly as before. Settings shows Open, Stop/Start, Update, Log and
Space used.

When no OpenDesign answers (or none is connected), the window shows its own start page instead:
it polls the host, says what is missing, and links back to Settings → OpenDesign.

Bundles are built in CI and declared as `extraResources` (`build/native/opendesign` →
`resources/opendesign`, `build/native/node` → `resources/node`); the repository holds none.
Packaging, CI and acceptance are in [the studio plan](../plans/opendesign-studio.md). The studio
is a desktop engine, like n8n and Penpot; phones and the terminal keep the catalog and the picker.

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
`openDesignStatus` and `setOpenDesignService` are new methods, and `opendesign` is a new `hello` field: a client that
doesn't know them ignores them, and a host without them leaves the studio card out. `designStudio` is new too and
loopback only: a host without it leaves the window on its start page, which explains what is missing. The `themes` key
and the extra deck templates are additive: an older client lists the templates it knows and ignores the rest. No
`minApp` change is needed. `designPrompts` is additive too: a client that doesn't know it leaves
the prompt gallery out, and a host without it answers an unknown method.

## Not yet

- The OpenDesign bundle itself: the repository declares the paths and the CI build in
  [the studio plan](../plans/opendesign-studio.md) but ships no binaries yet.
- Imported systems (a folder with `DESIGN.md` and `tokens.css`, OpenDesign style).
- A system per workspace or group, inherited by its bots.
- A per-artifact override ("this one in Terminal").
- A lint that reads the system's tokens (the lint that ships checks the document, not the palette),
  and a host-side deck renderer (the `deck-export` skill converts an approved deck with an agent).
