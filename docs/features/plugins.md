# Plugins

A plugin is a folder with an `open-design.json` manifest: OpenDesign's portable unit for design
work, accepted as Codync's own plugin format. It carries one of four payloads (`od.kind`):

| Kind | What it is | What approving it does |
| --- | --- | --- |
| `skill` | One or more instruction folders (`SKILL.md` plus the files it reads) | Copies each folder into `~/.codync/skills/<id>` under the existing skills path, and turns it on for every bot |
| `scenario` | A bot recipe: instructions, skills, routines and a design system | Creates a bot with that recipe (`installAgent`'s shape) |
| `bundle` | A recipe of bots | Creates the bots and their group, like `installTeam` |
| `atom` | Prompt text only | Nothing yet: approval records it, and no client renders it |

The host owns all of it (`host/src/market/plugins/`), so every client sees the same plugins,
approvals and refusals. Extensions has a **Plugins** section on desktop, iPhone, Android and the
terminal: the registry with each entry's state, a detail page with the manifest summary and
capabilities, **Install** (a local folder or an https archive; the desktop and terminal accept a
pasted path), **Approve**, **Revoke**, and **Scaffold** (an id and a title write a minimal plugin;
desktop and terminal only). A quarantined plugin says so everywhere and is never presented as
approved. The section stays out on a host without the methods (`2.39.0`).

The review queue in **Extensions health** adds what the approval needs: the permissions approval
grants, every file the payload brings and, for an update, the diff since the last approved version.
The owner approves or revokes from there without going back to the registry.

## The manifest

```json
{
  "specVersion": "1.0",
  "name": "od-logo",
  "version": "1.2.0",
  "title": "Logo system",
  "description": "Draws a logo from a brief.",
  "od": {
    "kind": "scenario",
    "mode": "prototype",
    "capabilities": ["prompt:inject"],
    "inputs": [{ "id": "brief", "label": "Brief", "type": "text", "required": true }],
    "instructions": "instructions.md",
    "routines": "routines.json",
    "designSystem": "neutral"
  },
  "compat": { "agentSkills": [{ "path": "skill" }] }
}
```

`name` is the plugin id: lowercase letters, digits, `.`, `-` and `_`, at most 64 characters, never a
path. `version` is semver. `specVersion` looks like `1.0`. `od.capabilities` defaults to
`["prompt:inject"]` and no other capability is granted yet: a manifest asking for more is refused
rather than quietly given less. `od.mode` is kept and listed; nothing reads it yet. `od.inputs` are
listed for a client that will render them; nothing answers them yet.

Each kind needs its payload, or the manifest is refused: a `skill` needs `compat.agentSkills`, a
`scenario` needs `od.instructions`, a `bundle` needs `od.team`. `od.routines` and `od.team` are
relative paths to JSON files. A path is at most 6 levels deep, never absolute, never with a drive
or `:`, never `..`, never hidden (`.env`, `.git`) — and every declared file has to exist inside the
folder the manifest sits in. Nothing in a plugin is executed at any point: files are read and copied.

## Methods

- `plugins {}` → `{items, registry, folder}`. One item per entry: `{id, version, title, kind,
  sha256, signature, signedBy, installed, approved, revoked, path}`. While its folder is there, the
  quarantined manifest adds `specVersion`, `name`, `description`, `mode`, `capabilities`, `inputs`
  and `designSystem`, and refines `title` and `kind`.
- `installPlugin {source}` → `{plugin, requiresApproval: true}`. `source` is a local folder
  (`./my-plugin`, `~/plugins/my-plugin`), an `https://…` `.zip` or `.tar.gz`, or an id this
  computer's registry already has (`od-logo` or `od-logo@1.2.0`). A new payload always lands
  unapproved, even at a version that was approved before: an approval is about the files, and the
  registry keeps the `sha256` they hashed to.
- `approvePlugin {id, version, backend?, model?}` → `{plugin, skills?}` or `{plugin, bot}`. The
  owner reviewed the quarantined payload, so it may be used. The folder is read again and must still
  hash to the `sha256` recorded at install; a payload that changed on disk is refused with "install
  it again". Approval records the computed `sha256` and `signature`. All or nothing: a failure
  removes the skills or bots this approval created and leaves the entry unapproved.
- `revokePlugin {id, version?}` → `{plugin}`. Approval taken back, and that version is never used or
  installed again. What an earlier approval already installed (skills, a bot, a team) stays: removing
  it is the user's call, not a silent delete.
- `pluginScaffold {id, title, botId?}` → `{path, files, ok, issues, manifest}`. Writes a minimal
  `skill` plugin (`open-design.json`, `skill/SKILL.md`, `README.md`) into `<bot workspace>/plugins/<id>`,
  or `~/.codync/plugins/scaffold/<id>` when no bot is named. A folder that isn't empty is never
  overwritten.
- `pluginValidate {path, botId?}` → `{path, ok, issues, manifest}`. The same parser an install uses.
  `issues` is a list of `{path, message}`: `path` is a manifest field (`od.routines`) or a
  plugin-relative file. `path` is relative to the bot's workspace or the plugins folder, never
  absolute, and can't leave either.
- `pluginReviewQueue {}` → `{items, count}`. Every installed payload still waiting for approval, with
  its kind, capabilities, permission sentences and file count. The queue is the owner's review list;
  a staged plugin is never offered as usable.
- `pluginReview {id, version}` → the queue row plus `files` (`{path, size, sha256}`), the full
  `permissions` and, when an earlier approved version exists, `diff` and `diffFrom`. The files are
  relative to the quarantine folder; no absolute path is returned.
- `pluginDiff {id, from, to}` → `{files: {added, removed, changed}, manifest, permissions}`. A
  capability that appears or disappears is called out, so a version that asks for more than the one
  reviewed does not look like a small update.

Approval is the only path from quarantine to installed payload, and a bot has no method that stages,
approves or marks a plugin reviewed. `approvePlugin` re-reads the folder and its digest, so a payload
that changed after the review is refused instead of installed. The review queue is visible in
**Extensions health** on every client (see [Extension health](extension-health.md)); the desktop and
terminal show the whole file list and diff, the phones show the permissions and the first files.

## Quarantine

An install copies or unpacks the payload into `~/.codync/plugins/<id>@<version>`, checks it again
from the copy (so a folder that changes while it is being read can't slip through), and hashes every
file by path: 400 files, 1 MB each, 8 MB unpacked, a 16 MB download. A download is `https` only and
always goes through the [egress policy](../reference/egress-policy.md). Hidden files and folders
are never copied, and neither are links. Archives may put everything under one folder; that folder
is dropped. Entries that would leave the archive are dropped, not written.

## The local index

`~/.codync/plugins/registry.json` is the whole registry: an array of
`{id, version, title, kind, sha256, signature, signedBy, installed, approved, revoked}`. There is no
cloud service: it is a local file the owner may read and edit, and `revokePlugin` writes the same
field a person could. Reading it again always re-checks the payload: a `sha256` that no longer
matches means the plugin changed on disk and is never treated as approved. `signature` is SHA-256
over the manifest and that payload digest, and `signedBy` says `sha256`: it is evidence of integrity,
not of who made the plugin, and no key management is involved. The index is written beside itself
and moved into place, so a crash never leaves half a registry.

## Recipes (`scenario` and `bundle`)

A `scenario` installs one bot: `name` from `title`, `description` from its instructions file, the
skills its folders bring, its routines and its design system. `od.designSystem` must be one of the
design systems this host ships (`designSystems`); a plugin can't register its own yet.

`od.routines` is a list, or `{routines: […]}`:

```json
{
  "routines": [
    {
      "name": "Morning pass",
      "instruction": "Read the brief and list what is missing.",
      "enabled": true,
      "schedule": { "kind": "weekdays", "time": "09:00" }
    }
  ]
}
```

A `schedule` becomes a cron trigger in this computer's time zone the same way the catalog's
schedules do (`host/src/api/catalog.rs`), or the item can carry host `triggers` as they are.
At most 20 routines per payload.

`od.team` is a team file:

```json
{
  "name": "Brand team",
  "purpose": "Protects the brand across every piece.",
  "members": [
    {
      "name": "Brand lead",
      "instructionsPath": "brand-lead.md",
      "skills": ["skill/brand"],
      "designSystem": "editorial",
      "routines": "brand-lead-routines.json"
    },
    {
      "name": "Deck maker",
      "instructions": "Turn outlines into decks.",
      "skills": ["skill/deck"]
    }
  ]
}
```

Each member names its instructions inline or by path; a bot that names neither, or both, is refused
before anything is created. At most 8 bots per bundle. The coordinator is the first member, and the
group's `chiefBotId` is theirs — the same shape `installTeam` creates, and the same all-or-nothing
rule: a bot that can't be created removes the ones this approval already created.

## What is partial

- `atom` plugins are validated, installed, listed and approved, but nothing renders their prompt
  text and no client inserts it into a chat yet.
- `od.mode` and `od.inputs` are validated, listed and unused: a template or render mode still needs
  a client that renders it (C1/C2).
- No MCP tool yet: a bot can't call `pluginScaffold`, `pluginValidate` or `installPlugin` from its
  own session, so authoring a plugin from chat waits for a `chat` tool.
- The registry is local and unsigned: there is no community service, no publisher identity and no
  cloud revocation (C8 stays local).
- The phones list and decide plugins but never scaffold one; `pluginScaffold` runs from the desktop
  app and the terminal, where a path can be typed.
- A plugin's own `DESIGN.md` isn't a design system yet: `od.designSystem` picks one of the host's.
- Installs from a paired phone use the same Control scope as every other computer action; the
  approval is recorded per plugin, not per device, so a device that may control the computer may
  also approve.
