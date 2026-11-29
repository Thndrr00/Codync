# Plan: keeping the OpenDesign studio current

Date: 2026-11-27 · Desktop only, like the studio itself. The iPhone, Android and terminal clients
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
installed. When a release ships only a desktop installer (`.dmg`, `.exe`, `.AppImage`), the check
reports it with `asset.manual: true`: the card links to the installer and Apply refuses with one
sentence instead of unpacking it.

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
| Backup | `opendesign-backups/<time>-<version>.zip` beside `opendesign/` | After smoke passes, the studio is stopped and its data folder is zipped with relative paths, no symlinks, at most 50 000 files and 2 GB. `versions/`, `downloads/` and `current` at the root are left out: a backup keeps projects and the database, not the builds. The five newest backups are kept; a failed backup leaves the running build and its data untouched. |
| Switch | `switch_current` | Only after smoke passes and the backup is complete: the new build moves into `versions/<version>`, `current` is renamed over atomically, settings point at it, and the studio restarts. The previous `current` target is kept in memory for the length of the install. |
| Rollback | `rollbackOpenDesign {version}` (Settings → **Rollback**) | Any other build in `versions/` with an entry point; switches `current`, stores it as the install folder and restarts. Every phase is also visible in `state()["update"]` and the `opendesign` event. |

The same zip can be written on demand: `backupOpenDesign {}` refuses while the studio runs, then
writes `opendesign-backups/<time>-manual.zip`, and `openDesignBackups {}` lists the kept zips newest
first with size and time. Settings shows both in its **Backups** card.

Failure is a no-op on the running build: a checksum mismatch, an unpack that hits a cap, a candidate
that reports another version, dies, or never answers health leaves `current` and the settings as they
were, and the update view carries one sentence (`phase: "failed"`, `error`). `setOpenDesignService
{restart: true}` (Update) remains the way to restart from the files already on disk after an app
update replaced the bundle.

The upstream 0.27 releases publish desktop installers (`.dmg`, `.exe`), not the daemon archive
(`opendesign-daemon-*` / `od-*` as `.zip`/`.tar.gz`) this updater verifies and switches to. The check
now reports the installer as a manual download, so the card can send the person to the release;
`openDesignUpdateApply` refuses it with a sentence. The bundled or pinned build stays until a daemon
archive is published or the person installs the desktop app and points Settings → OpenDesign at it;
packaging the daemon archive in CI is what makes `auto` install 0.27.

## Capability detection

The studio a person connects may be older than the one Codync ships, so `studioCapabilities {}`
asks the daemon what it can do before an adapter uses a route. It probes the configured loopback
address through the egress client (`Policy::UserChosen`), five seconds per probe, side by side (the
project plane needs a second round), and caches the answer for 60 seconds (`{refresh: true}` asks
again). Nothing is ever an error: a studio that is off, or that answers something unreadable,
reports `"unknown"`.

```json
{
  "configured": true,
  "url": "http://127.0.0.1:7456",
  "checkedAt": 1764000000000,
  "version": "0.27.2",
  "health": true,
  "skills": true,
  "templates": true,
  "designSystems": true,
  "plugins": true,
  "projects": true,
  "files": true,
  "export": true,
  "versions": true,
  "media": true,
  "mcp": {"path": null, "initialized": true, "transport": "stdio"},
  "comments": false,
  "commentsNote": "OpenDesign keeps comments in a project's conversation; Codync doesn't read them.",
  "writeFiles": "unknown"
}
```

Each capability is `true`, `false`, or the string `"unknown"`.

| Capability | Probe | Adapter that gates on it |
| --- | --- | --- |
| `version` | `GET /api/health`, `version` or `appVersion`; else the managed install's `package.json` | Clients show it; an update card explains what changes |
| `health` | `GET /api/health` is 2xx | Every adapter's first failure is already its own sentence |
| `skills` | `GET /api/skills` carries a `skills` list | Reported for the skills catalog; no adapter imports them yet |
| `templates` | `GET /api/design-templates` carries `designTemplates` (0.27) or `templates`, else `GET /api/templates` carries `templates` | Reported for the render-template catalog |
| `designSystems` | `GET /api/design-systems` carries `designSystems` (0.27) or `systems` | `importStudioSystem` |
| `plugins` | `GET /api/plugins` carries `plugins` | Reported for the plugin catalog |
| `projects` | `GET /api/projects` carries `projects` | `designProjects`, `list_design_projects` |
| `files` | `GET /api/projects/<first>/files` carries `files`; a 404 with a project is `"unknown"` (an older build may have no listing route) | `designProjectFiles`, `readDesignFile`, `importFromStudio`, `importStudioSystem` |
| `export` | `GET /api/projects/<first>/export/manifest` carries `projectId` and `files` | `importFromStudio`'s bundled page |
| `versions` | `GET /api/projects/<first>/files/<html>/versions` carries `file` and `versions` | `designFileVersions`, `designFileVersion` |
| `media` | `GET /api/media/models` carries `image` and `video` lists | Reported; no adapter yet |
| `mcp` | a JSON-RPC `initialize` on `/api/mcp`, else `/mcp` (`transport: "http"`, `path` names the one that answered); else `GET /api/mcp/install-info` names a stdio command (`transport: "stdio"`) | Connector registration; `writeFiles` |
| `comments` | not probed: 0.27 keeps comments in a project's conversation and has no standalone route, so this is always `false`, explained by `commentsNote` | Reported; no adapter reads studio comments |
| `writeFiles` | the HTTP MCP `tools/list` names at least one of `WRITE_TOOLS`; `"unknown"` over stdio until the connector's first session observes its tools | `open-design`'s policy catalog |

`false` degrades an adapter in one sentence: *"This OpenDesign studio doesn't offer a project list;
update it in Settings → OpenDesign, or use a file instead."* `"unknown"` passes: a probe that could
not run must not block a route that may answer on its own. A `false` is remembered after the first
probe; a studio restart or a changed source clears the cache.

The project plane takes two rounds: the list names the first project, then its files name the HTML
file the export and version probes use. A project with no HTML leaves `versions` `"unknown"` rather
than `false`, and an empty project leaves `export` and `versions` `"unknown"`.

## The MCP surface

MCP has no call that turns tools on or off: a client asks `tools/list` and every listed tool may be
called. "Requesting" the write tools is therefore reading the list the daemon really serves and
recording the writers in the `open-design` connector's policy catalog. Only names the server lists
are recorded; a build that renames one is never guessed at, and the policy's name-based check
(`crate::mcp::policy::is_write`) keeps every writer at Ask whether or not the server annotated it
read-only.

A build that answers a streamable-HTTP `initialize` at `/api/mcp` or `/mcp` keeps that path as the
connector's URL, with the daemon's bearer token. OpenDesign 0.27 has no HTTP MCP endpoint:
`GET /api/mcp/install-info` answers the command its Settings → MCP panel copies into a client
(`{command, args, env, daemonUrl, webBaseUrl, platform, cliExists, nodeExists, buildHint}`).
When the HTTP handshake does not answer, the host reads that command and registers the studio as a
**stdio** connector under the same id (`open-design`): `command`, `args` and `env` become the
connector's runtime, and the host's own `mcp local` proxy observes its `tools/list` and gates each
call exactly as it does for a remote server. Nothing is copied from the person's upstream config.
The connector is refreshed on every start and removed on stop or a crash, like the HTTP one; a new
port or command replaces the runtime and revokes earlier approvals.

The 0.27 read tools — `list_projects`, `get_active_context`, `get_artifact`, `get_project`,
`get_file`, `search_files`, `list_files`, `list_skills`, `list_plugins`, `get_vela_login_status`,
`get_run`, `list_agents` — are in `READ_ONLY_TOOLS` and default to Allow. The writers — `write_file`,
`delete_file`, `delete_project`, `create_artifact`, `create_project`, `collect_brief`,
`confirm_brief`, `start_vela_login`, `start_run`, `cancel_run` — are in `WRITE_TOOLS` and default to
Ask; a server annotation or a blanket write-capable policy never approves one. A tool a future build
adds is catalogued from `tools/list` and takes the Ask default under its own name until adopted.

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
| `HEALTH` | 0.27 `/api/health`: `ok`, `version`, `amrTerminalReporter` | `version_of` reads `0.27.2`; a build without a version is not refused |
| `SKILLS` | `{skills: [{id, name, description, hasBody}]}` | The capability accepts the list |
| `DESIGN_SYSTEMS` | 0.27 `{designSystems: [{id, title, summary, swatches, source, ...}]}`; `DESIGN_SYSTEMS_LEGACY` holds `{systems: [{id, name, manifest, version}]}` | Both keys are accepted; the library entry maps to a manifest (title, summary, ordered swatches) and imports |
| `DESIGN_TEMPLATES` | 0.27 `{designTemplates: [...]}`; `DESIGN_TEMPLATES_LEGACY` holds `{templates: [...]}` | The capability accepts the 0.27 key and the older one |
| `PLUGINS` | `{plugins: [{id, name, version, kind}]}` | The capability accepts the list |
| `PROJECTS` | `{projects: [{id, name, kind, updatedAt, status}]}` | The capability accepts the list; `first_project` names the id the file probe uses |
| `PROJECT_FILES` | `{files: [{name, kind, mime, size, mtime}]}` | `first_html_file` names the HTML entry the export and version probes use |
| `EXPORT_MANIFEST` | `{schema, projectId, entryFile, files, artifacts}` | The export capability requires `projectId` and `files` |
| `VERSIONS` | `{file: {...}, versions: [{id, version, source, current, ...}]}` | The versions capability requires `file` and `versions` |
| `INSTALL_INFO` | 0.27 `{command, args, env, daemonUrl, ...}` | The stdio connector takes `command`, `args` and `env`; a missing command or a non-string argument is refused |
| `TOOLS` | 0.27 `tools/list`: twelve readers and ten writers | Every read tool is Allow; every writer is Ask; a renamed writer (`save_file`) doesn't borrow the name check |
| `MANIFEST` | `name`, `description`, `colors` (swatch plus `border`), `typography`, `shape`, `rules`, one unknown `plane` field | The pair maps to `Custom`: normalized swatch, `color-border`, `font-heading`, `radius-md`, `shadow-sm`; the unknown field is ignored; the brief carries palette and rules |
| `MANIFEST_027` | `{schemaVersion, id, name, category, files: {design, tokens}}` | A 0.27 package manifest has no color roles; the sheet and the summary's swatches fill them |
| `TOKENS` | `:root { --color-*; --radius-md }` | The sheet fills the colors a manifest leaves out |
| missing field | the manifest without `name`, without `colors.accent`, with `"brand blue"`, and a manifest that isn't an object | Each refuses with one sentence naming the field, never an empty system |

When a new build changes an answer, change the sample, the parser and this row together; a failing
sample is the intended early warning.

## 0.27 endpoints this host reads

Verified in the `open-design-v0.27.2` source (`apps/daemon/src`), not guessed:

| Route | Answer | Used by |
| --- | --- | --- |
| `GET /api/design-systems` | `{designSystems: [{id, title, category, summary, swatches, source, isEditable, ...}]}` | `designSystems` capability; `importStudioSystem` without a project |
| `GET /api/design-systems/:id/files` | `{files: [{path, name, kind, size, updatedAt}]}` (user systems only; built-ins answer 404) | the library import |
| `GET /api/design-systems/:id/file?path=...` | `{file: {path, name, kind, size, updatedAt, content}}` | the library import's `manifest.json` and `tokens.css` |
| `GET /api/design-templates` | `{designTemplates: [...]}` | the `templates` capability |
| `GET /api/projects/:id/export/manifest` | `{schema, projectId, entryFile, files, artifacts}` | the `export` capability |
| `POST /api/projects/:id/export/html` | body `{fileName}`; answers the bundled `text/html` document | `importFromStudio` (falls back to the single file) |
| `GET /api/projects/:id/files/:path/versions` | `{file, versions: [{id, version, source, current, ...}]}` | `designFileVersions` |
| `GET /api/projects/:id/files/:path/versions/:versionId` | `{version, content}` | `designFileVersion` |
| `GET /api/mcp/install-info` | `{command, args, env, daemonUrl, webBaseUrl, platform, ...}` | the stdio `open-design` connector |

`POST /api/projects/:id/export/html` bundles same-project `<link rel=stylesheet>` and
`<script src>` references; images, CSS `url(...)`, `@import` and fonts stay external, so an imported
page that relies on images keeps their relative addresses (the artifact may not render them).
`importFromStudio` still imports the single file when the route is absent, the path isn't HTML, the
daemon refuses the bundle, or the result exceeds the computer's artifact quota. The standalone
export refuses historical `versionId`s, so a version's content is read through
`designFileVersion` instead.

`GET /api/projects` in 0.27 lists **unbound** projects only: a daemon whose projects all belong to a
workspace answers none, and there is no unauthenticated workspace list to fall back to. The project
plane (and `designProjects`) then reports `projects: true` with nothing in it, leaves `files`,
`export` and `versions` `"unknown"`, and the person keeps working in the studio window. The managed
studio Codync runs keeps its projects unbound, so this only affects a person's own connected daemon.
