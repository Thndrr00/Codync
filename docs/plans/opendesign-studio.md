# Plan: the OpenDesign studio inside Codync

Date: 2026-11-16 · Desktop app only, like n8n, ComfyUI and Penpot: a bundled engine is a desktop
exception already accepted by the engine plan. The iPhone, Android and terminal clients keep the
design catalog and the bot's design-system picker; they don't run or open a studio.

Goal: Codync installs, starts and opens its own OpenDesign studio with no account, no Docker and
no settings: one process, one free port, data in the user's folder, and the window opens already
signed in. A person who already runs OpenDesign can still connect that daemon instead.

## The service (`host/src/opendesign/mod.rs`, update in `update.rs`)

Mirrors `host/src/n8n.rs`: settings, one child process, a state clients display, and a start that
survives an app update.

| Piece | How it works |
| --- | --- |
| Settings | `opendesign.path` (a chosen install; empty uses the bundle), `opendesign.port` (preferred, default 7456), `opendesign.enabled` |
| Install | `resources/opendesign` beside the host (`Contents/Resources/opendesign` on macOS, `resources/opendesign` on Windows and Linux) is checked first, then a chosen folder, then the repository's `resources/opendesign` in development |
| Entry | `node dist/cli.js serve --port <free> --host 127.0.0.1` (the documented entry; `dist/daemon.js`, `dist/server.js` and `dist/index.js` are accepted as fallbacks) |
| Runtime | `resources/node` first (`node`, `node.exe`, `node/bin/node`), then Node.js on PATH; Node 22 or newer |
| Token | `OD_API_TOKEN` from the credential vault (`opendesign.token`), created on the first start and never written to the database in clear |
| Port | The preferred port when free, otherwise whichever free port the system hands out; the chosen one is saved |
| Data | `userData/opendesign` (`OD_DATA_DIR`), which survives updates |
| Health | `GET /api/health` with the bearer token, for up to two minutes on a first start |
| Stop | The whole process tree, without orphans, on Stop, on disable, and when the host shuts down |
| Missing | State `missing`, with one sentence and the folder the studio belongs in |
| Log | The last 16 KiB of stdout and stderr, shown in Settings → OpenDesign → Log |
| Space | Bytes under `userData/opendesign`, measured at most every 30 seconds |

`openDesignStatus {}` returns `{enabled, state, error, url, port, path, version, dataPath,
logTail, space}`;
`setOpenDesignService {enabled?, path?, port?, restart?}` applies the change and returns the same
shape. `restart` is the Update button: the daemon stops and starts again from the files on disk,
which is what an app update needs. The service starts with the host when it is on.

States: `stopped`, `starting`, `running`, `missing`, `error`. `studioOverview {}` is the same
service as one read-only answer for iPhone, Android and the terminal: state, version, space, catalog,
projects, renders, kept backups and update status, with no local paths. Only the desktop starts,
updates, browses files or writes a backup.

Sharing and versions: `publishToStudio {botId, artifactId}` writes one artifact into the studio's
project folder (one sentence when the daemon doesn't keep a shareable data folder);
`importFromStudio {botId, projectId, path}` reads a studio HTML file and publishes it as an
artifact; `openDesignUpdate {}` lists the local pinned builds in
`~/.codync/opendesign/versions` and `rollbackOpenDesign {version}` switches `current` to one and
restarts. The managed engine update (`openDesignUpdatePolicy`, `setOpenDesignUpdatePolicy`,
`openDesignUpdateCheck`, `openDesignUpdateApply`) downloads a release from OpenDesign's GitHub
releases, verifies its SHA-256, unpacks and smoke-tests it before switching `current`; a failure
keeps the running build. The running daemon's MCP surface becomes the `open-design` connector: a
streamable-HTTP endpoint (`/api/mcp`, else `/mcp`) when it answers a JSON-RPC `initialize`, or —
in 0.27, which has no HTTP endpoint — the stdio command `GET /api/mcp/install-info` names. Either
way its `tools/list` is read, so the studio's writers wait for an approval
([MCP policies](../features/mcp-tool-policies.md)). Details and the recorded endpoints:
[design systems](../features/design-systems.md#the-bridge-shared-artifacts-and-local-versions).
Keeping the build current — channels, the pin, check/apply/smoke/rollback, capability detection and
the contract tests — is [the updates plan](opendesign-updates.md).

## The window and the other connection

The OpenDesign window from the H-lite step is reused, unchanged in shape:

- `designStudio` (loopback only) returns the studio Codync runs while it is running, token
  included, so the window opens its URL and signs every request in; otherwise it returns the
  person's own saved connection exactly as before.
- `designSource` reports the running studio as `managed: true` while Codync runs it, so the bot's
  project picker and the Settings page agree; when it stops, the person's own connection comes
  back.
- `designProjects`, `designProjectFiles` and `readDesignFile` prefer the running studio and fall
  back to the person's own connection.
- Settings shows the studio card with Open, Stop/Start, Update, Log and Space used, like n8n. The
  address-and-token card remains for another OpenDesign on the same computer, and says the studio
  Codync runs takes precedence while it runs.

## Packaging (no binaries in the repository)

The bundles are built in CI, never committed. CI pins an upstream OpenDesign tag or commit (0.27
or the release that ships the documented `serve` entry), builds the monorepo, and places the two
platform folders under `build/native/`:

1. `build/native/opendesign`: `npm ci && npm run build`, production dependencies kept, the
   `dist/` entry and the built web UI included; tests, caches and source maps removed.
2. `build/native/node`: the official Node.js 24 runtime for the platform (or the archive layout
   with `bin/node`); 0.27's `engines.node` is `~24`.

The host resolves the studio bundled beside it before the folder chosen in Settings
(`opendesign::pick_install`): a build shipped with the app is the one the release was tested with,
and a chosen folder is only the fallback when no bundle is present. A rollback (`current`) is the
one chosen folder that wins, because the person asked for that pinned build. A chosen folder still
wins when it is the only install, so developing against a checkout keeps working. No binary is ever
written into this repository: `resources/opendesign` and `resources/node` exist only in the packaged
app.

`apps/desktop/electron-builder.yml` then declares, per platform (not in the repository yet):

```yaml
extraResources:
  - from: build/native/opendesign
    to: opendesign
  # extraResources skips node_modules by default: name it, so the daemon's packages ship.
  - from: build/native/opendesign/node_modules
    to: opendesign/node_modules
  - from: build/native/node
    to: node
```

These land as `resources/opendesign` and `resources/node` beside the host, which is exactly where
`bundled_candidates()` and `bundled_node()` look. The same entries go in the dev builder so a
packaged development app can be tested with the bundle. The release job builds one artifact per
platform and caches the OpenDesign build and the Node runtime by version; a missing bundle leaves
the service in `missing` instead of failing the app.

Linux keeps the existing arrangement: the host is installed by Homebrew/`codync-host`, so a
bundle beside it is optional and a chosen folder is the fallback.

## Failure table

| Failure | Response |
| --- | --- |
| No install | `missing` with the expected folder; the rest of Codync works |
| Port taken | The next free port; Settings shows the one in use |
| Node missing or too old | `error` naming the requirement; install Node 22+ or ship `resources/node` |
| Daemon dies | `error` with the last lines of output; Start or Update tries again |
| Vault locked | `error` explaining the keychain/credential store; the token stays out of the database |
| App update replaces the bundle | Update restarts the daemon from the new files; data is kept |

## Acceptance

- A clean machine with the bundle installed: Start, the window opens on the studio, no sign-in.
- A machine without the bundle: state `missing`, one sentence with the folder, nothing crashes.
- Port 7456 occupied: the studio still starts and Settings shows the chosen port.
- Stop, disable, quit Codync and update: no `node` process is left behind.
- The person's own daemon keeps working when Codync's studio is off.
- Log shows the daemon's last output; Space shows a number that grows as projects are created.
