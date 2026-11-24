# Plan: keeping the OpenDesign studio current

Date: 2026-11-24 · Desktop only, like the studio itself. The iPhone, Android and terminal clients
show the design catalog and the bot's design-system picker; they never run or update a studio.

Codync runs an OpenDesign studio it does not write. Upstream moves faster than this host ships, so
two things are pinned separately: the **build** (which studio runs) and the **contract** (which
answers this host's adapters read). This page is how both move, what a check proves, and how a
build stops being the one that runs.

Related: [the studio plan](opendesign-studio.md) (service, packaging, acceptance) and
[design systems](../features/design-systems.md#the-opendesign-studio-codync-runs) (what bots see).

## Channels

The updater's policy is `openDesignUpdatePolicy {}`:
`{channel, minorPin, auto, installed, latest, available, notes, asset, phase, error, checkedAt}`.
`setOpenDesignUpdatePolicy {channel?, minorPin?, auto?}` changes only the keys it is given.

| Channel | Accepts | For |
| --- | --- | --- |
| `stable` (default) | Final releases only | Everyone; a preview never reaches a daily driver |
| `prerelease` | Finals and pre-releases | Testing an upstream fix or a new plane before it ships |

`auto` runs the check once a day (a minute after host start, then every ten minutes it is due) and
installs a **patch or minor** on the installed major, inside the pin, without asking. It never
installs a major. A failed check is logged and tried again the next day; the studio that was running
stays.

Releases come from `https://api.github.com/repos/nexu-io/open-design/releases` (overridable with
`OD_RELEASE_API` for a mirror or a test) through `egress::Policy::Public`: https only, no loopback.
The asset is the daemon archive for this OS and architecture (`opendesign-daemon-*` or `od-*` as
`.zip`/`.tar.gz`/`.tgz`), and a release without a matching entry in its checksum file is never
installed.

## The pin

There are three installs, in the order the host prefers them:

1. **Bundled**: `resources/opendesign` beside the host, built by CI from a pinned upstream tag or
   commit. It is the build the app release was tested with, so it wins over a chosen folder.
2. **Pinned local**: `~/.codync/opendesign/versions/<version>`, with
   `~/.codync/opendesign/current` pointing at the one chosen (`rollbackOpenDesign`, or the update
   that just passed its smoke test). `current` wins over a bundle, because the person asked for that
   build.
3. **Chosen**: the folder in Settings → OpenDesign. It is the fallback when no bundle is present, and
   the only install on a Homebrew/Linux host that ships the host without the studio.

The **contract pin** is `host/src/design/contract_tests.rs`. Its recorded answers are what the
parsers accept; a build that changes one without updating the sample fails here first, before a
person does.

## Check, apply, smoke, rollback

| Step | API / file | What it proves |
| --- | --- | --- |
| Check | `openDesignUpdateCheck {}` | The newest release the channel and pin accept, its asset name, size and whether a checksum exists; notes for the card. Nothing is downloaded. Best-effort and repeatable. |
| Apply | `openDesignUpdateApply {version}` | Downloads the asset (kept under `~/.codync/opendesign/downloads/<version>/`), verifies its SHA-256, unpacks `.zip`/`.tar.gz` with no links, no traversal, at most 20 000 files and 512 MB unpacked, then smoke-tests. |
| Smoke | a temporary data folder, `OD_API_TOKEN` from the vault, a free port | The candidate's `package.json` names the expected version, its entry point exists, the daemon starts, and `/api/health` answers within a minute. The test's data folder is removed. |
| Switch | `switch_current` | Only after smoke passes: the new build moves into `versions/<version>`, `current` is renamed over atomically, settings point at it, and the studio restarts. The previous `current` target is kept in memory for the length of the install. |
| Rollback | `rollbackOpenDesign {version}` (Settings → **Rollback**) | Any other build in `versions/` with an entry point; switches `current`, stores it as the install folder and restarts. Every phase is also visible in `state()["update"]` and the `opendesign` event. |

Failure is a no-op on the running build: a checksum mismatch, an unpack that hits a cap, a candidate
that reports another version, dies, or never answers health leaves `current` and the settings as they
were, and the update view carries one sentence (`phase: "failed"`, `error`). `setOpenDesignService
{restart: true}` (Update) remains the way to restart from the files already on disk after an app
update replaced the bundle.

## Capability detection

The studio a person connects may be older than the one Codync ships, so `studioCapabilities {}`
asks the daemon what it can do before an adapter uses a route. It probes the configured loopback
address through the egress client (`Policy::UserChosen`), five seconds per probe, all side by side,
and caches the answer for 60 seconds (`{refresh: true}` asks again). Nothing is ever an error: a
studio that is off, or that answers something unreadable, reports `"unknown"`.

```json
{
  "configured": true,
  "url": "http://127.0.0.1:7456",
  "checkedAt": 1764000000000,
  "version": "0.13.0",
  "health": true,
  "skills": true,
  "templates": true,
  "designSystems": true,
  "plugins": true,
  "projects": true,
  "files": true,
  "mcp": {"path": "/api/mcp", "initialized": true},
  "comments": false,
  "writeFiles": true
}
```

Each capability is `true`, `false`, or the string `"unknown"`.

| Capability | Probe | Adapter that gates on it |
| --- | --- | --- |
| `version` | `GET /api/health`, `version` or `appVersion`; else the managed install's `package.json` | Clients show it; an update card explains what changes |
| `health` | `GET /api/health` is 2xx | Every adapter's first failure is already its own sentence |
| `skills` | `GET /api/skills` carries a `skills` list | Reported for the skills catalog; no adapter imports them yet |
| `templates` | `GET /api/design-templates` carries `templates`, else `GET /api/templates` | Reported for the render-template catalog |
| `designSystems` | `GET /api/design-systems` carries `systems` | `importStudioSystem` |
| `plugins` | `GET /api/plugins` carries `plugins` | Reported for the plugin catalog |
| `projects` | `GET /api/projects` carries `projects` | `designProjects`, `list_design_projects` |
| `files` | `GET /api/projects/<first>/files` answers; 404 with a project is `"unknown"` (an older build may have no listing route) | `designProjectFiles`, `readDesignFile`, `importFromStudio`, `importStudioSystem` |
| `mcp` | JSON-RPC `initialize` on `/api/mcp`, else `/mcp`; `path` is the one that answered | Connector registration; `writeFiles` |
| `comments` | `GET /api/comments` carries `comments` | Reported; no adapter reads studio comments yet |
| `writeFiles` | the MCP `tools/list` names at least one of `write_file`, `delete_file`, `delete_project` | `open-design`'s policy catalog |

`false` degrades an adapter in one sentence: *"This OpenDesign studio doesn't offer a project list;
update it in Settings → OpenDesign, or use a file instead."* `"unknown"` passes: a probe that could
not run must not block a route that may answer on its own. A `false` is remembered after the first
probe; a studio restart or a changed source clears the cache.

## The write tools

The studio's MCP server names its file writers `write_file`, `delete_file` and `delete_project`.
MCP has no call that enables a subset of tools, so "requesting" them is reading the `tools/list` the
daemon really serves and recording the writers in `open-design`'s tool catalog. Only names the
server lists are recorded; a build that renames one is never guessed at, and the renamed tool still
appears under Tools & requests with its own name.

Every recorded writer is `ask` by default, and a `readOnlyHint` annotation can never auto-approve it.
A blanket write-capable policy does not either: until the owner explicitly allows one tool,
every call to it waits for an approval card. `publishToStudio` is not this path: it writes one HTML
file inside the data folder Codync owns, and requires that folder, not MCP.

## What one upstream release adopts

Read the release notes and diff the contract before touching the pin:

| Upstream change | What Codync adopts |
| --- | --- |
| A new field in an answer (`/api/projects`, a health key) | Nothing to code: parsers ignore it. Add the field to the recorded sample when it becomes useful. |
| A new route or a new plane | Add a probe to `studioCapabilities`, one adapter that checks it, and a recorded sample. A client hides the row until the capability is `true`. |
| A new tool | Not adopted until `tools/list` shows it and its arguments are read. A writer goes in `WRITE_TOOLS` only then; a reader may join `READ_ONLY_TOOLS`. |
| A renamed or removed field a parser needs | Update the parser and the recorded sample in the same change; the missing-field test must still end in one sentence. |
| A renamed/removed route | Keep the old path as a fallback while the pinned build and the person's own daemon differ, then drop it on the next pin. |
| A breaking change in MCP transport, token scope or data layout | Do not adopt it in a patch. Pin the last compatible release, write the adapter, and ship it as its own release with a `minHost`/`minApp` check if the phone can see the difference. |
| Security fix | Patch bump on `stable` and `auto` installs it once the smoke test passes; no adapter change. |

The pin is one tag or commit per app release (CI builds the bundle), and the contract samples move
with it. A pin never moves on its own: the daily check installs a **built** release only when the
person's policy allows it.

## Contract-test matrix

`host/src/design/contract_tests.rs` holds recorded JSON the parser must accept. It runs with
`cargo test` in `host/`.

| Sample | Shape recorded | Test proves |
| --- | --- | --- |
| `HEALTH` | `/api/health`: `status`, `version`, `database`, `uptime` | `version_of` reads `0.13.0`; a build without a version is not refused |
| `SKILLS` | `{skills: [{id, name, description}]}` | The capability accepts the list |
| `DESIGN_SYSTEMS` | `{systems: [{id, name, manifest, version}]}` | The capability accepts the list; the import reads `design-systems/<id>/manifest.json` |
| `PLUGINS` | `{plugins: [{id, name, version, kind}]}` | The capability accepts the list |
| `PROJECTS` | `{projects: [{id, name, updatedAt}]}` | The capability accepts the list; `first_project` names the id the file probe uses |
| `TOOLS` | the MCP `tools/list`: `write_file`, `delete_file`, `delete_project`, `read_file`, `preview_render` | The writers are the three recorded names; a reader is not one, and a renamed writer (`save_file`) doesn't borrow the name check |
| `MANIFEST` | `name`, `description`, `colors` (swatch plus `border`), `typography`, `shape`, `rules`, one unknown `plane` field | The pair maps to `Custom`: normalized swatch, `color-border`, `font-heading`, `radius-md`, `shadow-sm`; the unknown field is ignored; the brief carries palette and rules |
| `TOKENS` | `:root { --color-*; --radius-md }` | The sheet fills the colors a manifest leaves out |
| missing field | the manifest without `name`, without `colors.accent`, with `"brand blue"`, and a manifest that isn't an object | Each refuses with one sentence naming the field, never an empty system |

When a new build changes an answer, change the sample, the parser and this row together; a failing
sample is the intended early warning.
