# Design and artifact API

The host answers this computer's own apps, helpers and the `codync-host design` command over a
loopback API: one `POST` per method, with the bearer token from this computer's data folder. The
design catalog, OpenDesign projects, a bot's artifacts and plugin installation all live here; no
client keeps its own copy.

- Base URL: `http://127.0.0.1:19222` (the default host port; a development build uses its own).
- Token: the contents of `~/.codync/token` (a development build keeps its own in
  `~/.codync-dev/token`).
- Every call is `POST /api/<method>` with a JSON body (`{}` when it takes none) and
  `Authorization: Bearer <token>`.
- Only loopback callers are accepted. A paired phone uses the end-to-end channel instead; methods
  that read or write this computer's folders stay unavailable to it.

A failed call answers `{"error": "..."}` with one of these statuses:

| Status | Meaning |
| --- | --- |
| 400 | A refused argument, an unknown id, or an invalid body |
| 401 | A missing or wrong token, or a caller that isn't this computer |
| 403 | A method only this computer may call |
| 404 | This host doesn't know that method |
| 409 | A conflict (such as an update while a bot is working) |

## The OpenAPI document

`GET /api/openapi.json` serves an OpenAPI 3.1 document for the design, artifact and plugin
methods. It needs the same bearer token, because it describes this computer's API, not a public
one. The document is static, checked in as `host/src/api/openapi.rs`, and a unit test parses it.
Its `Method` enum names **every** method this host answers (generated from the route tables and
the dispatch arms in `openapi_methods.rs`), and the method table has **one row per method**: the
hand-written rows give the detailed request and answer schemas for the design, artifact, plugin,
search, report and webhook methods, and every other name gets a generated row that answers with the
generic `Answer` shape (`openapi_events.rs` fills it in from the same list the enum comes from, and
a unit test fails if any method lacks a row). The event stream, conversation search and event
webhook part comes from `host/src/api/openapi_events.rs`, merged in once: [events API](events-api.md).

```sh
curl -s http://127.0.0.1:19222/api/openapi.json \
  -H "Authorization: Bearer $(cat ~/.codync/token)"
```

## Design catalogs

| Method | Body | Answer |
| --- | --- | --- |
| `designSystems` | `{}` | `{systems: [{id, name, description, swatch, theme, themes, contrast}], themes}` |
| `designTemplates` | `{}` | `{templates: [{id, name, mode, scenario, description, outline, aspect?, duration?}], themes}` |
| `designPrompts` | `{}` | `{prompts: [{id, name, category, aspect, prompt}], categories}` |
| `designDirections` | `{}` | `{directions}`: the five named looks a bot offers when the user hasn't picked one |
| `designTokens` | `{systemId?, theme?: "light" or "dark", format?: "css" or "style-dictionary"}` | `{systemId, name, theme, css}` or `{systemId, name, theme, format, tokens}` |
| `designInsights` | `{botId?}` | The totals this computer's visual work adds up to |
| `snippets` | `{query?}` | `{snippets: [{id, name, description, html}], query, count}`: the reusable HTML fragments matching `query` |
| `brandKits` | `{}` | `{kits: [{id, name, description, sourceUrl?, base, swatch, rules, logos, fonts, bots, systemId, createdAt, updatedAt, licenseWarning}], count, licenseWarning}` |
| `brandKit` | `{id}` | `{kit, tokens, baseTokens, css, designMd, filenames, licenseWarning}`: the kit, its resolved and base token groups, and both documents |
| `brandKitBaseTokens` | `{base}` | `{base, name, tokens}`: one base system's resolved groups, for the editor |
| `brandKitDocument` | `{id}` | `{id, name, tokensCss, designMd, filenames}`: just the generated files |
| `saveBrandKit` | `{id?, name, description?, sourceUrl?, base?, overrides?, dark?, rules?, logos?, fonts?}` | `{kit, systemId}`: creates or updates the kit and its imported design system |
| `applyBrandKit` | `{id, botIds}` | `{id, applied, bots: [{id, name}]}`: gives each named bot the kit's design system |
| `deleteBrandKit` | `{id}` | `{id, name, deleted}`: removes the kit and its system; refused while a bot follows it |

A brand kit's `id` is the design system's id too. `logos` are `{kind, url}` addresses (never files)
and `fonts` are `{family, role}` with `role` `heading` or `body`; `brandKits` adds each font's
`available` and `fallback` on this computer. `overrides` takes the same `colors`, `typeScale` and
`shape` groups as `mergeDesignSystem`; `dark` is a colors-only group. `applyBrandKit` checks every
bot before changing any and refuses a group chat. A kit's system is listed by `designSystems` like
any imported system, and `mergeDesignSystem` refuses its id so kit edits stay in one place.

A system's `swatch` is `{background, surface, text, accent}`. Its `contrast` is a WCAG report over
the pairs it actually has: `[{name, fg, bg, fgColor, bgColor, ratio, aa, aaa, fixed?, fixedRatio?}]`,
where `aa` is 4.5:1 and `aaa` is 7:1. A pair that misses AA carries `fixed`, the nearest color that
reaches it. Systems imported from a site or merged on this computer appear after the built-ins.

```sh
curl -s -X POST http://127.0.0.1:19222/api/designSystems \
  -H "Authorization: Bearer $(cat ~/.codync/token)" \
  -H 'content-type: application/json' -d '{}'
```

## Design projects

Two kinds share the name. The connected OpenDesign studio's live projects are read through the
studio; the projects shared on this computer are stored in the host's kv table.

| Method | Body | Answer |
| --- | --- | --- |
| `designProjects` | `{}` | The studio's own project list, passed through (needs a connected studio) |
| `designProjectFiles` | `{projectId}` | The studio's own file list for that project, passed through |
| `designFileVersions` | `{projectId, path}` | The studio's history for an HTML file: `{file, versions}`; other files answer one sentence |
| `designFileVersion` | `{projectId, path, versionId}` | `{version, content}` for one HTML version |
| `readDesignFile` | `{projectId, path}` | `{data, size}` with `data` base64; `path` may not leave the project |
| `exportStudioProject` | `{projectId, fileName, format: "pptx" \| "pdf" \| "png", deck?}` | `{data, size, sha256, format, projectId, fileName}`: the studio renders the file; `pdf` uses its pixel-perfect `pdf-image` route and `png` its image route. Local only. |
| `studioOverview` | `{}` | `{state, version, space, error, projects: [{id, name}], catalog: {skills, skillNames, templates, templateNames, plugins, media}, renders: [{id, projectName, projectId, kind, state, progress}], backups: [{name, size, createdAt}], backupsMessage, update: {installed, latest, available, phase}}`. Read-only and safe for every paired client: no local paths. |
| `studioConversations` | `{projectId}` | `{conversations}`, the project's conversations (a bare list or `{conversations}` from the studio). Local only. |
| `studioComments` | `{projectId, conversationId}` | The studio's `{comments}` for that project conversation, passed through. Local only. |
| `studioCatalog` | `{}` | `{skills, skillNames, templates, templateNames, plugins, media: {images, videos}}`; counts are `null` when that route is absent. Local only. |
| `openDesignBackups` | `{}` | `{backups: [{name, path, size, createdAt}], path?, message?}`, newest first, five kept |
| `backupOpenDesign` | `{}` | The same list plus `created`: one zip of the data folder. Refused while the studio runs. Local only. |
| `designProjectsShared` | `{}` | `{projects: [{id, name, path, members: [{id, name}], artifactCount, at}]}`, newest first |
| `shareDesignProject` | `{path, name, addBotIds?, removeBotIds?}` | `{project}` |

`shareDesignProject` creates or updates the project for that folder and name. The folder must be an
absolute path that exists, the name is at most 80 characters, and every bot id must be one on this
computer. The `id` is a slug of the name plus a short hash of the folder, so sharing the same pair
again keeps its members. Membership stays on this computer; nothing syncs to another computer or to
the cloud.

`designSource {}` reports the connection: `{configured, healthy, url?, managed?}`. `designStudio {}`
answers the same plus the token, so the desktop's main process can open the studio signed in; it is
loopback-only.

## Artifacts

An artifact is one self-contained HTML file a bot publishes, plus its saved metadata. The Library
is the chat's list of artifacts and shared files.

| Method | Body | Answer |
| --- | --- | --- |
| `library` | `{botId}` | `{items: [{kind: "artifact", at, artifact} or {kind: "file" or "attachment", at, entryId, file}]}` |
| `readArtifact` | `{botId, artifactId, offset}` | `{data, size, artifact}`: one base64 chunk from `offset`, with the whole size so a caller can page |
| `exportArtifact` | `{botId, artifactId}` | `{data, size, sha256, artifact}`: the whole HTML, base64; counts against the day's export quota |
| `exportArtifactFile` | `{botId, artifactId, format: "pdf" \| "png"}` | `{data, size, sha256, format, artifact}`: a rendered PDF or PNG, base64; counts one export; the PDF is the whole page at A4 and a deck's slides each on a page, the PNG its first 1440×900 |
| `artifactVersions` | `{botId, artifactId}` | `{versions}`: the versions the retention setting still keeps |
| `reviewItems` | `{botId?, projectId?, approval?}` | `{items, slaHours}`: artifacts waiting for review, newest first; each carries `ageHours` and `overdue` |
| `reviewSla` | `{hours?}` | `{hours}`: reports the review deadline, or sets it when `hours` is given (`0` is off) |
| `setArtifactExpiry` | `{botId, artifactId, at}` | `{artifact}`: sets the sharing expiry in epoch milliseconds, or clears it with `null` |

An artifact carries `{id, botId, title, size, sha256, createdAt, updatedAt, entryId?, rev, pinned,
kind, slides?, slideApproval?, path?, approval, provenance?, signature?, watermark?, expiresAt?}`. `kind` is
`page` or `deck`; `approval` is `draft`, `in_review` or `approved`; `path` is where this computer
keeps the current HTML; `expiresAt` is when it stops being shareable. Only public artifacts answer;
one still waiting for its turn's decision answers `artifact is not yet published`, and a share of an
expired one is refused with one sentence.

### Publishing

The direct publish is the `publish_artifact` bot tool, called through `chatCall`. It writes the
HTML into the bot's artifact folder, posts a card in the chat and lists the artifact in the
Library. The bot must be running to post that card.

```json
POST /api/chatCall
{
  "botId": "…",
  "name": "publish_artifact",
  "arguments": {
    "path": "site/index.html",
    "title": "Acme launch",
    "template": "landing"
  }
}
```

`arguments.path` is absolute or relative to the bot's workspace. `title` is required for a new
artifact (1–200 bytes) and kept for an existing one when left out. Pass `artifact` (an id from the
Library or `list_artifacts`) to replace an artifact's HTML. `kind` is `page` or `deck`; a deck also
takes `slides: [{title, notes?}]`. The answer is:

```json
{
  "published": true,
  "artifact": {"id": "…", "title": "Acme launch", "kind": "page"},
  "lint": {"ok": true, "issues": []}
}
```

`lint.issues` names the accessibility problems the publish found (`level`, `rule`, `message`), including
`touch-target` when a button, link or input's CSS box is under 44px on a side even with its padding.
`chatCall` with `name: "list_artifacts"` answers `{artifacts: [{id, title, updatedAt, kind, path}]}`,
newest first.

## Briefs and the digest

| Method | Body | Answer |
| --- | --- | --- |
| `createBriefRoutine` | `{botId, brief, cron?}` | `{routineId, routine, cron}`: a routine that produces the brief's deliverable, weekly unless `cron` says otherwise |
| `weeklyDigest` | `{botId}` | `{prompt, summary, asked, artifactId}`: the digest prompt, the `designInsights` summary, whether its turn started, and the published digest's id when there is one |

`createBriefRoutine` saves through the ordinary routines API (`saveRoutine`), so the routine appears
in `routines` and can be paused or changed like any other. `cron` is a five-field expression and
defaults to Monday 09:00 in this computer's zone. `weeklyDigest` asks the bot to publish the summary
as the `Design digest` artifact; `artifactId` is `null` until that artifact exists.

## Plugins

A plugin is one `open-design.json` package: a `skill` (an instruction folder), a `scenario` (a bot
recipe), an `atom` (prompt text only) or a `bundle` (a team of bots). Installing stages it in
quarantine; only the owner's approval installs anything, and nothing is ever run.

| Method | Body | Answer |
| --- | --- | --- |
| `plugins` | `{}` | `{items: [entry], registry, folder}`: this computer's index, by id and newest version first |
| `installPlugin` | `{source}` | `{plugin, requiresApproval: true}` |
| `approvePlugin` | `{id, version, backend?, model?}` | `{plugin, skills?, bot?, bots?, group?, installed?, note?}` |
| `revokePlugin` | `{id, version?}` | `{plugin}` |
| `pluginScaffold` | `{id, title?, botId?}` | `{path, files, ok, issues, manifest}` |
| `pluginValidate` | `{path, botId?}` | `{path, ok, issues, manifest}` |

`source` is a folder (`./my-plugin`, `~/plugins/my-plugin`), an https `.zip` or `.tar.gz`, or an id
this computer's registry already has. A download must be https, at most 16 MB, and a plugin brings
at most 400 files of 1 MB each (8 MB unpacked). Hidden files and folders are never copied.

A plugin entry carries `{id, version, title, kind, sha256, signature, signedBy, ownerSignature,
ownerKeyId, ownerSignedAt?, installed, approved, revoked, path}` plus what the quarantined manifest
still says. The `sha256` and `signature` prove the bytes are the ones reviewed, never who made
them; `ownerSignature` is the owner's identity signature, made on approval. A payload that changed
on disk is never treated as approved.

`pluginScaffold` writes a minimal skill plugin into the bot's `plugins/` folder (or the plugins
folder when no bot is named) and `pluginValidate` reads it back with the same parser an install
uses. Both take a path relative to those folders, never an absolute one.

## The `codync-host design` command

The CLI uses the same API and token, and is the shortest path to the catalog and to a bot's
artifacts from a terminal. `--port` and `--json` work with every subcommand.

```sh
codync-host design systems
codync-host design templates --json
codync-host design prompts
codync-host design artifacts acme
codync-host design publish acme site/index.html --title "Acme launch"
codync-host design export acme 6f1c… html --out ./acme-launch.html
codync-host design export acme 6f1c… svg
codync-host design export acme 6f1c… penpot --out ./acme.penpot.json
```

`<bot>` is a bot ID or an exact name (case-insensitive; duplicate names need an ID). `publish`
takes a path that is absolute or relative to the bot's workspace, and prints the new artifact's id;
lint issues go to stderr. `export` accepts `html` (through `exportArtifact`), `svg` and `penpot`
(through `exportDesign`), writes to `--out` or to `<artifact>.<extension>` in the current folder,
and prints the path it wrote. The `svg` and `penpot` exports also leave a copy under the bot's
`design-exports/` folder, which is where the host itself writes them.

Exit codes: `0` done, `1` a file couldn't be read or written, `2` invalid arguments or an unknown
or ambiguous bot, `3` the host is unavailable or refused the request (including an artifact that
isn't published yet).

`GET /api/openapi.json` and these methods are additive: a host without them answers an unknown
method or 404, and a client that doesn't know them leaves the feature out.
