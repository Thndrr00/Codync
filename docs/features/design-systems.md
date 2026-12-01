# Design systems

A design system is the brand contract a bot follows when it makes anything visual: an HTML artifact, a deck, an
email, an image brief. The host owns the catalog and turns the one a bot picked into a compact brief in that bot's
profile, so every client shows the same choices and the agent needs no client to know about design.

A bot with no own system and no group or workspace pin is told nothing extra. Its artifacts are still
made, just without a shared look.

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
(`page`, `deck`, `email` or `video`), its `scenario` and the `outline` a bot follows. The catalog ships the
nine general templates, fifteen deck variants named `deck-<theme>-<style>` and eight video templates.
The general templates are `landing`, `dashboard`, `deck`, `email`, `runbook`, `report`, `okr`, `social`
and `retro` (went well, didn't, actions).
For a deck, the theme picks the palette and the style picks the structure, so the same outline can be
asked for in another look; a video template adds its `aspect` (`16:9`, `9:16` or `1:1`) and how long the
clip runs (`duration: {min, max}`, in seconds). A theme is `{id, name, background, text, accent, muted}`;
the twelve themes are `swiss`, `editorial`, `midnight`, `terminal`, `bold`, `sage`, `ocean`, `citrus`,
`rose`, `mono`, `cobalt` and `sand`. Both lists are static data in `host/src/design/templates.rs`; adding
one is additive and older clients ignore the fields they don't know.

The video templates are `video-promo`, `video-sizzle`, `video-logo-outro`, `video-data-race`,
`video-flight-map`, `video-karaoke`, `video-money-counter` and `video-website-to-video`. Their outlines are
shot lists: what each beat shows, in order, so the bot builds the motion rather than a page.

## Bots, groups and workspaces

A bot's own **Design system** is the first choice. A bot with none follows the system pinned to its
group chat (`designSystem` on the group's bot row, saved with `updateBot` like any other group
setting): each member follows the group's look unless it pins its own. When a bot is in more than one
group that pins a system, the newest group wins. With neither a bot nor a group choice, the bot follows
a system pinned to its workspace folder (`workspaceDesignSystem`), and otherwise none.

The group editor in every client has the same picker as a bot. **None** means the group pins nothing,
so its members fall back to their own choices and then to their workspace. A bot whose system came from
a group or workspace is told so in its profile, so the agent knows it isn't the bot's own choice.

## Shared design projects

A design project is a bot workspace folder plus the artifacts its bots published and the design system they
follow, shared with the account's team on that computer. `designProjectsShared {}` lists them
(`{projects: [{id, name, path, members: [{id, name}], artifactCount, at}]}`, newest first) and
`shareDesignProject {path, name, addBotIds?, removeBotIds?}` creates or updates one, answering
`{project}`. The `id` is a slug of the name and a short hash of the folder, so sharing the same pair again
keeps its members; the folder must be an absolute path that exists, and every bot id must be one on this
computer. Every client can read the list: the desktop shares it from Settings → OpenDesign, and iPhone,
Android and the terminal show the folder, its readers and its artifact count read-only from Computer
management or the actions menu.

Membership lives in the host's kv store as `design.project.<id>`, and only on that computer: nothing syncs
to another computer or to the cloud. Every member bot is told one line in its profile (`chat::context::render`
through `design::bot_brief`):

```
Shared design projects: Acme site (/Users/me/acme; 4 artifacts). Before making anything visual for one,
read its DESIGN.md, tokens.css and existing artifacts from its folder: …
```

The desktop app shares a folder (the `OpenDesign` page of Settings lists the projects, their members and
artifact count, and offers "Share a workspace folder"); the iPhone, Android and terminal apps only list, under
the bot's design settings, the projects that bot reads.

## Image prompts

`designPrompts {}` returns `{prompts, categories}`: twenty-four attribution-free briefs in six
categories (`editorial`, `cinematic`, `product`, `portrait`, `infographic`, `3d`), four per
category. A prompt is `{id, name, category, aspect, prompt}`: `aspect` is the shape to request
(`4:5`, `16:9`, `1:1`, …) and `prompt` is the brief itself, with bracketed placeholders for what
the user replaces. The catalog is static data in `host/src/design/prompts.rs`; it names no
photographer, studio or artist, and inserting a prompt only fills a composer: the host never calls
an image provider by itself.

Every client's image settings surface lists the catalog grouped by category, with the aspect and the
whole brief: desktop Settings has **Browse prompts** (a **Copy** button on each row), iPhone and
Android show a sheet where tapping a prompt copies it and closes, and the terminal's **Image
prompts…** page copies the selected brief with `c`. Nothing generates an image from these screens.

## Design insights, snippets, briefs and review deadlines

`designInsights {botId?}` returns the totals this computer's visual work adds up to, read from the
artifacts' saved metadata and the design quota counters — no table of its own:
`{artifacts, decks, exports, images, reviewsWaiting, mostUsedSystems: [{id, count}],
mostUsedTemplates: [{id, count}], lastPublishedAt, averageHoursToFirstArtifact}`. `botId` narrows
the artifact counts, the waiting reviews, the images, the systems/templates and the average to one bot;
`exports` stays the computer's day counters, which name no bot, and `lastPublishedAt` is `null` before
anything was published. `mostUsedSystems` and `mostUsedTemplates` name a catalog id, most used first.
`averageHoursToFirstArtifact` is how long the typical bot took from its creation (`BotConfig.createdAt`)
to its first artifact (the earliest `createdAt` among its published ones), averaged over the bots that
published one and rounded to a tenth of an hour; it is `null` until one has. A bot created after its
first artifact (a restored or imported bot) is left out rather than counted as a negative wait.

`chartPresets {}` returns `{presets}`: eight static presets (`bar`, `line`, `area`, `donut`, `kpi`,
`sparkline`, `heatmap`, `table`), each `{id, name, use, outline, tokens}`. `use` is when it fits,
`outline` is what the artifact should contain, and `tokens` is the hint a bot colors it with
(`series`, `seriesAlt`, `surface`, `grid`, `label`, `maxSeries`), naming tokens rather than colors
so it follows the bot's design system.

`iconCatalog {query?}` returns `{categories, groups: [{category, icons}], count}`: sixty icon names
in five groups (`navigation`, `actions`, `media`, `status`, `files`), each `{name, category,
description}`. A name is what a bot writes with any icon library the artifact loads, never SVG
bytes. `query` matches a name or a description, case-insensitively, and groups left empty are
dropped.

`compareSystems {brief, a, b}` returns `{brief, a: {systemId, name, prompt}, b: {systemId, name,
prompt}}`, where both prompts carry the same brief and then that system's own brief (`Follow the
<name> design system:` followed by it). Nothing is rendered or generated: the user sends both prompts
to compare what two systems make of one brief. Like `designTokens`, either id may be a built-in or an
imported system; an unknown one is refused.

`snippets {query?}` returns `{snippets, query, count}`: twenty reusable HTML fragments (`hero`,
`hero-split`, `nav`, `footer`, `pricing`, `kpi-row`, `stats-band`, `timeline`, `testimonial`,
`testimonials`, `faq`, `feature-grid`, `chart-card`, `table`, `empty-state`, `form`, `modal`,
`cta-band`, `login-card` and `alert`), each `{id, name, description, html}`. The HTML reads the design
tokens (`var(--color-accent)`, `var(--space-inset)`) instead of literal colors and sizes, so it follows
the bot's system; every tappable control starts at the 44px minimum. `query` matches the id, name,
description or HTML, case-insensitively.

`createBriefRoutine {botId, brief, cron?}` saves a routine through the ordinary routines API whose
instruction asks the bot to produce the brief's deliverable and publish it as an artifact. It runs
weekly (`0 9 * * 1` in this computer's zone) unless `cron` gives another five-field expression, and
returns `{routineId, routine, cron}`. `weeklyDigest {botId}` reads `designInsights` for that bot, sends
the existing prompt path a compact JSON summary with instructions to publish it as the `Design digest`
artifact, and returns `{prompt, summary, asked, artifactId}`; `artifactId` names the digest already
published on an earlier run, and is `null` before the first one.

`reviewSla {hours?}` reports the review deadline and sets it when `hours` is given: the default is 48
hours, `0` turns the deadline off, and the maximum is a year. `reviewItems` adds `ageHours` (whole
hours since the artifact's last publish) and `overdue` (`slaHours > 0 && ageHours >= slaHours`) to each
item and `slaHours` to its answer. The deadline is a preference: nothing is hidden or refused by it.

`setArtifactExpiry {botId, artifactId, at}` sets an artifact's expiry in epoch milliseconds, or clears
it with `null`. Once it passes, `reviewerLink` and the public share (including `notionExport`) refuse
the artifact with one sentence, and the review page no longer renders it; the artifact's own payload
carries `expiresAt` so a viewer can show when it stops being shareable.

## Contrast fixes

`designSystems` adds `fixed` to a `contrast` pair that misses AA: the nearest darker or lighter
variant of that text color that reaches 4.5:1, along whichever of black and white contrasts more on
the ground, so it keeps the hue and moves as little as it can. `contrastFix {fg, bg}` answers the
same for an arbitrary pair: `{fg, bg, ratio, aa, aaa, fixed?, fixedRatio?}`, where `fg` stays the
color asked about and `fixed` is present only when it was needed. A non-color is refused. An older
host without `contrastFix` simply answers an unknown method, and an app leaves the fix out.

## Bundled design skills

Twelve design skills ship with the host as plain `SKILL.md` files
(`host/src/market/design_skills/`), browsable and installable with no network: `critique`,
`handoff`, `a11y-audit`, `a11y-report`, `deck-outline`, `deck-export`, `brand-extract`,
`export-code`, `figma-to-code`, `refresh-codebase`, `storybook` and `handoff-checklist`.
`export-code` turns an approved artifact into React, Next.js or Vue components with typed props,
design-system tokens, one variant per state and a props table artifact; `figma-to-code` turns an
exported SVG or Figma export in the workspace into the same kinds of components, one per frame,
with the layer names preserved and every value in a token; `refresh-codebase` aligns an existing
repository to its `DESIGN.md` in small, checked commits and opens a PR with the token mapping;
`storybook` builds `storybook/` from the components in `design-handoff/`; `handoff-checklist`
reports what is left before the handoff ships.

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

## Importing a folder from this computer

`importDesignFolder {path, name?}` reads one folder on this computer as a design system and saves it
as an imported one. `path` must be an absolute path to a directory. Only three kinds of file are
read, each a plain file (not a link) at most 512 KiB: `manifest.json`, `DESIGN.md` (or `design.md`)
and the sheet. Nothing else in the folder is opened, so pointing at a repository's design folder
never walks its tree. A `tokens` field in the manifest must name one file beside it; a path, `.` or
`..` is ignored.

- `manifest.json` uses the studio's shape (`name`, `description`, `colors.background/surface/text/accent`,
  `typography`, `shape`, `rules`, `tokens`) and wins when the folder has a design-system manifest. A
  `package.json` or a web app manifest beside a `DESIGN.md` is ignored and the document is read.
- `DESIGN.md` (or `design.md`) is read as a small, documented subset. YAML-style front matter at the
  top may carry `name`, `description` and a `colors` mapping with `background`, `surface`, `text` and
  `accent` (or their aliases `bg`, `card`, `fg`, `primary`). Without front matter, the first `# Heading`
  is the name, its first paragraph is the description, and a `## Colors` (or `## Palette`) section lists
  `- background: #ffffff` lines. Other keys and prose are left alone; this is not a full Markdown or
  YAML parser.
- `tokens.css` (or the sheet the manifest names) fills any swatch color the document leaves out. A
  color still missing falls back to the default system's: a white background and surface, near-black
  text and a black accent. A color that is present but isn't a color is refused rather than replaced.

The imported id is `folder-<folder name>-<short hash of its path>`. Choosing the same folder again
updates that system and keeps the previous state under `systemVersions` / `restoreSystem`; two folders
with the same name get different ids, so one never replaces the other. `name` is only needed when the
manifest or design document has none. The answer is `{system, path, manifest, tokens, updated}`, where
`manifest` names the file that was read, `tokens` the sheet or `null`, and `updated` says whether the
same folder had been imported before. Like the package import, this method reads a path on the
computer, so only the computer itself may call it.

## The OpenDesign studio Codync runs

The desktop app can run an OpenDesign studio of its own (`host/src/opendesign/mod.rs` for the
service and `host/src/opendesign/update.rs` for the managed engine update, the n8n pattern): the
bundle beside the host (`resources/opendesign`) or a folder the person chooses, started on a free
port with `OD_API_TOKEN` from the credential vault, and stopped without orphans. Its data lives in
`userData/opendesign`. When no install is present the state is `missing`, with one sentence and the
folder the studio belongs in.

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

### Optional OpenDesign account

OpenDesign can use the plan and credits behind an account. Its daemon owns that sign-in: a device
authorization through the `vela` CLI, with the credentials in `~/.amr/config.json`. Codync never
sees or stores them; it asks the active daemon (the studio it runs, or the person's own connection)
and forwards four local-only methods:

- `openDesignAccount {}` → `{configured, supported, signedIn, session, user, plan, balanceUsd,
  loginInFlight, activationUrl?, userCode?, browserOpenFailed?, consoleOrigin?, reason?}`. `supported:
  false` is normal on a build without the account runtime, and says the local studio keeps working.
- `openDesignSignIn {}` starts the device flow and answers the same status plus `started` and
  `authAttemptId`; the person finishes in the browser with the URL and code.
- `openDesignSignInCancel {}` stops a pending device flow.
- `openDesignSignOut {}` reads the account and credential revision first, then asks the daemon to
  revoke and forget that exact session.

Settings → OpenDesign → **OpenDesign account** shows the account, plan, credits and sign-out when
signed in, the link and code while signing in, and otherwise “Using OpenDesign locally”. The
section is optional: an account is never required for the studio, a design system, a project or any
artifact feature.

### The bridge, shared artifacts and local versions

The studio's own agent stays separate from Codync's bots. Codync reaches the studio in two ways,
and neither turns the studio into a second agent runtime:

- **MCP.** After the daemon answers `/api/health`, a JSON-RPC `initialize` to `/api/mcp` and then
  `/mcp` looks for a streamable-HTTP endpoint; the one that answers with a server identity is
  registered as the connector `open-design` (URL and bearer token refreshed on every start, removed
  when the studio stops, listed in Extensions for the user to add to a bot). OpenDesign 0.27 has no
  HTTP MCP endpoint: it answers `GET /api/mcp/install-info` with `{command, args, env, ...}`, the
  same command its Settings → MCP panel copies into a client. When the HTTP handshake does not
  answer, the host registers that command as a **stdio** connector under the same id, with its
  environment, so bots get `open-design` without copying upstream config; the host's own stdio proxy
  observes its `tools/list` and gates every call. Without either surface, nothing is registered and
  the design source below remains the bridge. The HTTP path is kept for builds that still answer
  it. The 0.27 writers (`write_file`, `delete_file`, `delete_project`, `create_artifact`,
  `create_project`, `collect_brief`, `confirm_brief`, `start_vela_login`, `start_run`, `cancel_run`)
  wait for an approval by default; a server annotation, or a blanket policy, never approves one
  automatically. Its readers (`list_projects`, `get_active_context`, `get_artifact`, `get_project`,
  `get_file`, `search_files`, `list_files`, `list_skills`, `list_plugins`, `get_vela_login_status`,
  `get_run`, `list_agents`) are allowed by name.
- **The design source.** `designProjects`, `designProjectFiles`, `readDesignFile`,
  `designFileVersions`, `designFileVersion` and the bot tools `list_design_projects` /
  `read_design_file` read the running studio's live projects, and `open_studio {}` answers its local
  URL with no token so a bot can tell the person where to continue by hand.

**What the studio can do.** `studioCapabilities {}` asks the running daemon before an adapter uses a
route: `{configured, url, version, health, skills, templates, designSystems, plugins, projects,
files, export, versions, media, mcp: {path, initialized, transport}, comments, commentsNote,
writeFiles}`, each `true`, `false` or `"unknown"`. The probes run side by side (the project plane in
a second round), five seconds each, to the configured loopback address, and the answer is cached for
a minute. A `false` degrades the adapter in one sentence; `"unknown"` (studio off, or an answer the
host can't read) does not block the call. `designProjects` needs `projects`; `readDesignFile` and
`importFromStudio` need `files`;
`importStudioSystem` needs `designSystems` (and `files` for a project path); `designFileVersions`
and `designFileVersion` need `versions`. `comments` is always `false` in 0.27: comments live in a
project's conversation, there is no standalone route, and `commentsNote` says so in one sentence.
`mcp.transport` is `"http"` or `"stdio"` (0.27); `mcp.path` is the HTTP path only.

`publishToStudio {botId, artifactId}` writes the artifact's HTML as
`<data>/projects/<id>/artifact-<n>.html` in the bot's OpenDesign project (or the studio's only
project), numbered so an earlier share is never replaced; the artifact viewer's **Send to
OpenDesign** row calls it. `importFromStudio {botId, projectId, path}` first asks the studio to
bundle the page with `POST /api/projects/:id/export/html` (body `{fileName}`; same-project linked
stylesheets and scripts are inlined), then publishes that document as an artifact in that bot, with
the document's `<title>` or the file name as its title. If the route is absent, the path isn't HTML,
the bundle fails, or the result exceeds this computer's artifact quota, it falls back to reading the
single file; the answer says which one it used (`bundled`). The studio window's
**Import to Codync** menu pick calls it. Images and fonts stay external in a 0.27 bundle, as in the
studio's own export, so a page that relies on them keeps their relative addresses. **Send to
OpenDesign** requires the studio data folder Codync owns: if the daemon doesn't keep a `projects`
folder there, it answers one sentence instead of writing files the studio ignores. **Import to
Codync** reads through the design source instead, so it works with any connected studio; the menu
starts from the managed studio's own project folders. The studio must be told to rescan a project
folder after a share; Codync does not watch it.

**Studio projects and the render queue.** `studioProjects {}` lists the folders inside the managed
studio's `projects/` as `{id, name, path}` (one sentence when the studio isn't running or has no
data folder of its own), and the desktop's **Open in OpenDesign** project rows open the window at
`/projects/<id>`. **Files…** reads the project's file list with `designProjectFiles`, copies a file's
project-relative path, and for an HTML file opens its read-only history with
`designFileVersions`; **View** asks `designFileVersion` for that version's content, with its label
and date. **Preview** reads a file with `readDesignFile` and shows text as UTF-8 or an image inline. An HTML
page's **Page…** menu copies its path, opens its versions, exports it as a PDF, PowerPoint or PNG, or
imports it into a bot's Library with `importFromStudio` (the 0.27 HTML bundle when the studio offers
it). The sheet also copies the project id, folder and every shown path, opens the project in the studio,
refreshes the list and filters it. **Refresh**
reloads the project list and the render queue; each queued render shows its project, kind, state and
progress instead of only a count. The queue counts its running, done and failed rows, filters them by
project, id, kind or state, copies a render id and opens its project when the entry names one. `openInStudio {botId, artifactId}` is the same publish as above plus the route the
window opens, so a deep link and a manual share write one file and land in the same project.
`studioRenders {}` reads `renders.json` from the studio's data folder when the studio wrote one and
answers `{renders: [...]}`; with no file it answers an empty list and one sentence instead of an
error. The studio writes that file; Codync only reads it.

**Studio file versions.** `designFileVersions {projectId, path}` answers the studio's history for an
HTML file (`{file, versions: [{id, version, source, current, ...}]}`), and
`designFileVersion {projectId, path, versionId}` answers one version's `{version, content}`. Both
read `GET /api/projects/:id/files/:path/versions[/:versionId]`; 0.27 keeps history for HTML files
only, so another file gets one sentence. This is a read-only bridge: no client shows a version
picker yet, and restoring a version stays in the studio.

**Studio overview on every client.** `studioOverview {}` is one read-only answer for iPhone,
Android and the terminal: `state`, `version`, `space`, `error`, the studio's `projects` (ids and
names), `catalog`, `renders`, kept `backups` with size and time, and `update`. It strips every local
path before answering, so a paired phone sees what the studio is doing without reading its files.
Phones show it from Computer management → OpenDesign, and the terminal from its actions menu. Starting,
updating, exporting, browsing files and writing a backup remain on the desktop.

**Services on every client.** `servicesOverview {}` returns n8n, OpenDesign and ComfyUI as
`{id, name, enabled, state, port, version}`, with no install paths, logs or loopback URLs; ComfyUI
also carries its live `queue` (`{available, running, pending, items}`). iPhone and Android show it
under Computer management → Services, and the terminal from its actions menu; starting, stopping,
ports and updates stay in Settings on the desktop.

**Studio catalog.** `studioCatalog {}` counts the skills, templates, plugins and media models the
connected studio reports (`GET /api/skills`, `/api/design-templates`, `/api/plugins`,
`/api/media/models`); a route the build lacks is `null`, not a failed whole answer. `skillNames` and
`templateNames` carry the first 30 names (a plain string, `name` or `title`), so the card says what
is there instead of only how many. The desktop's Settings card shows those counts and **Refresh**
rereads them with the projects and render queue.

**Studio comments.** `studioConversations {projectId}` lists a project's conversations (a bare list
or `{conversations}`), and **Comments…** in the project files sheet shows their comments with the
author and time, read-only, and copies the whole thread. `studioComments {projectId, conversationId}` reads the comments the
studio keeps under `GET /api/projects/:id/conversations/:cid/comments` and passes `{comments}`
through. 0.27 has
no standalone `/api/comments`; a client can map these to its own review surface, and the host adds no
second comment store.

**Exporting a studio project file.** `exportStudioProject {projectId, fileName, format, deck?}`
asks the running studio to render a project file and answers `{data, size, sha256, format,
projectId, fileName}`. `pptx` uses `POST /api/projects/:id/export/pptx`, `png` uses
`/export/image` (always PNG), and `pdf` uses `/export/pdf-image`, the pixel-perfect PDF; the
vector `/export/pdf` route is desktop-runtime only in `serve`. A deck renders one page per slide;
`deck` is passed through when the caller knows. It is local-only, reads no file of its own, and
refuses an absolute path or one with `..`. The desktop's Settings → OpenDesign → Projects rows load
the project's first HTML file with `designProjectFiles` and offer **Export…** for those three
formats; the answer is verified against its size and SHA-256 and saved through the native Save
dialog, with the same file helper the artifact exports use.

**Importing a studio design system.** `importStudioSystem {projectId?, id}` saves one of the
studio's systems as one of Codync's imported systems. With `projectId` it reads the pair from that
project (`design-systems/<id>/manifest.json` and the `tokens.css` beside it; the older
`design_systems/` layout and a project that keeps `<id>/manifest.json` are accepted too). Without
`projectId` it reads the studio's own library: `GET /api/design-systems` names the system, then
`GET /api/design-systems/:id/files` and `/:id/file?path=...` read its `manifest.json` and its token
sheet (`tokens.css`, or the CSS file its manifest names). A 0.27 library system often has no
`manifest.json`; its summary (`title`, `summary`, and its ordered swatches: background, border,
text, accent) becomes one, and `surface` uses the background. A built-in or installed system that
keeps no editable files is refused with one sentence. The manifest's `colors`, `typography`, `shape` and `rules` become the swatch, overrides and
brief; a color the manifest leaves out is read from the sheet or the summary. Fields this host
doesn't know are ignored, and a missing name or swatch color is refused with one sentence. The
imported id is `studio-<id>` (`user:` dropped), so importing the same system again updates it and
keeps the previous state under `systemVersions` / `restoreSystem`.

### Keeping the studio current

A bundled studio comes from CI at a pinned upstream tag; the managed engine update (below) and
**Rollback** move it without a Codync release, and a build that fails verification, unpacking, its
smoke test, the data backup or the switch never replaces the one that was running. Before the
switch the host stops the studio and zips its data folder beside it
(`opendesign-backups/<time>-<version>.zip`, the five newest kept), skipping the `versions/`,
`downloads/` and `current` builds at the root, so projects and the database survive an update that
has to be undone. `openDesignBackups {}` lists those zips newest first with
their size and time, and `backupOpenDesign {}` writes one on demand once the studio is stopped
(`opendesign-backups/<time>-manual.zip`); a running studio is refused in one sentence because its
database is still being written. Settings has a **Backups** card for both, and the **Log** sheet
filters the daemon's output and copies what it shows. `studioCapabilities` and the
recorded answers in `host/src/design/contract_tests.rs` are what an adapter checks before it trusts
a route. Channels, pins, the capability table and the contract matrix are in [the updates
plan](../plans/opendesign-updates.md).

**Offline and several daemons.** `studioOffline {on}` keeps the window useful while the daemon is
down: the desktop's start page shows the last artifact it cached when `openInStudio` ran, with a
line saying it is the cached copy, and the host state carries `offline` for the card's switch.
`openDesignSources {}` lists the daemons this computer can open, the managed studio and the
person's own saved connection, with `active` naming the one in use; Settings shows them in one
picker. `storybook {botId}`, `exportDesign {botId, artifactId, format: "svg"|"penpot"}` and
`handoffChecklist {botId, artifactId}` belong to the handoff itself.

**The managed engine update.** The studio updates itself from OpenDesign's GitHub releases
(`OD_RELEASE_API`, default `https://api.github.com/repos/nexu-io/open-design/releases`).
`openDesignUpdatePolicy {}` returns
`{channel, minorPin, auto, installed, latest, available, notes, asset, phase, error, checkedAt}`,
and `setOpenDesignUpdatePolicy {channel?, minorPin?, auto?}` changes only the keys it is given and
saves them in kv `opendesign.update` (defaults: `stable`, no pin, automatic on). `channel` is
`stable` (finals only) or `prerelease` (finals and pre-releases); `minorPin` is a `major.minor`
such as `0.27`, and an empty or absent pin follows the channel. `openDesignUpdateCheck {}` reads
the release list (10 s, `Policy::Public`, a `codync-host/<version>` user agent), picks the newest
non-draft release the channel and pin accept, and returns the same shape plus its notes and the
asset it would download (`asset: {name, url, size, checksum}`). Every `opendesign` event repeats
the updater as `update`, and the host keeps it in `openDesignStatus`'s `update` key too.

`openDesignUpdateApply {version}` downloads that asset into
`~/.codync/opendesign/downloads/<version>/`, verifies its SHA-256 (a release with no checksum is
refused), unpacks it into `versions/<version>` with the plugin rules (no links, no `..`, no
absolute paths, size caps), then starts it on a free port with the vault token and probes
`/api/health` and the version in its `package.json`. Only then does it switch `current` and restart
from it; the previous build stays in `versions/`. Any failure leaves `current` where it was and
answers one sentence, which the card also keeps as `update.error`. Automatic updates run a minute
after the host starts and once a day while `auto` is on: a patch or minor step on the installed
major, inside the pin, never a major. A release that ships only a desktop installer is reported as
`asset.manual`, and the card offers **Download installer** instead of **Update**; Apply refuses it
with one sentence. Channels, caps, smoke-test steps and what one upstream release adopts are in
[the updates plan](../plans/opendesign-updates.md).

Local pinned builds, unchanged: `openDesignUpdate {}` reports the version in the installed
`package.json` and lists the builds already under `~/.codync/opendesign/versions`, naming the
newest one ahead of the installed version as `available`, and `rollbackOpenDesign {version}` points
the `current` link at that build (a symlink, or a junction on Windows), stores it as the install
folder, and restarts the studio from it. Settings shows the version with **Update** (when a local
build is ahead) and **Rollback** (any other local build), and the **Updates** card shows the
channel, the pin, the automatic switch, **Check now**, **Update to X**, the progress of an install
and the last error.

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

## Editing, themes and brand assets

The catalog can be edited without leaving Codync, and every answer stays host-owned:

- `designSystemDiff {a, b}` compares two ids (built-in or imported) and answers
  `{a: {id, name, theme}, b: …, differences: {colors, type, shape, layout}, rules: {same, onlyA, onlyB}, same}`.
  Each token that differs is `{token, a, b}` with `null` for a token only one side carries; `rules` compares the
  briefs line by line.
- `mergeDesignSystem {id, base, overrides}` resolves `base`, merges `overrides.colors`,
  `overrides.type` (`typeScale`) and `overrides.shape`, and saves the result as the imported system `id`. The groups
  are validated (`color-*` values are hex or `rgb()`, type names start with `font-`, `text-`, `weight-` or
  `tracking-`, shape names with `radius-`, `shadow-` or `border-`); layout is refused because spacing is a document
  decision. A `dark` group sets the palette `designTokens {theme: "dark"}` answers. A built-in id is refused: only
  imported systems change.
- Every save of an imported system keeps the state it replaced under `design.custom.<id>.versions`, newest first and
  capped at ten. `systemVersions {id}` answers `{versions: [{at, id, name, description, swatch, overrides, dark}],
  current, cap}` and `restoreSystem {id, at}` puts one back; the state the restore replaces is itself kept, so it can
  be undone.
- `workspaceDesignSystem {path, systemId}` pins a system to a folder (`systemId: null` clears it; leaving it out
  reads the pin). Resolution is bot → group → workspace → none: a bot with its own `designSystem` keeps it, a bot
  without one follows its group's pin, then its folder's pin, and its profile says when the group or workspace supplied
  it. A group is a bot row (`kind: "group"`), so its system is the same `designSystem` field, saved with `updateBot`.
- `designTokens {theme: "light"|"dark"}` answers the sheet in the theme asked for. A built-in's dark palette is derived
  from its own (ground and surface near black, text near white, accent unchanged); an imported system's `dark`
  overrides win over that derivation. `designTokens {format: "style-dictionary"}` answers DTCG-shaped JSON instead of
  CSS, with tokens nested by prefix (`color.textSecondary`, `font.heading`, `text.bodySize`).
- `designTokens {format}` also writes the same tokens for other tools: `tailwind` answers `{css, filename:
  "tailwind.config.js"}` with `theme.extend.colors`, `fontFamily`, `borderRadius`, `boxShadow` and `spacing`;
  `swift` answers `{code, filename: "DesignTokens.swift"}`, an `enum DesignTokens` of SwiftUI `Color`, font names
  and `CGFloat` radii; `kotlin` answers `{code, filename: "DesignTokens.kt"}`, an `object DesignTokens` of
  `Color(0xAARRGGBB)` and `Dp` values; and `figma-variables` answers `{variables, filename:
  "figma-variables.json"}` with `collections` (one, in the active theme) and `variables` (`name`, `type` of
  `COLOR`/`FLOAT`/`STRING`, `value`, and the same in `valuesByMode`) the Figma variables API imports.
- `designSystems` now names each entry's default `theme` and carries `contrast`, a WCAG report for the pairs that
  system actually has: `[{name, fg, bg, fgColor, bgColor, ratio, aa, aaa}]`, where `aa` is 4.5:1 and `aaa` 7:1.
- `fontAvailable {family}` answers `{family, available, generic, fallback}`. Generic families (`serif`,
  `ui-monospace`, …) need no file; the host scans this computer's font folders once and caches the result. A bot's
  profile gains one fallback line per missing family (at most two, headings and body).
- `extractBrandAssets {url}` reads a public page and lists the marks it advertises (`link rel=icon`,
  `apple-touch-icon`, `mask-icon`, `og:image`, `twitter:image`) and the families its CSS and Google Fonts links name,
  with each family's availability and fallback. It resolves relative addresses and never downloads a file.
- `exportBrandKit {id}` writes `codync-brand-kit-<id>-<stamp>.zip` under Downloads with `tokens.css`, `tokens.json`
  (Style Dictionary), `brief.md`, `logos.txt` (one `kind url` per line, or a note when the page names none),
  `fonts.txt` and `LICENSE.txt`.

Logos and fonts belong to their owners. `extractBrandAssets` lists addresses only, and every kit carries the warning
that a logo may be a trademark and a font may be licensed per use; check the site's terms before shipping either.
`exportBrandKit` writes a file on this computer, so only this computer may call it.

## Brand kit workspace

A brand kit is one workspace for a brand's logos, fonts, colors and rules. It is not a second design
system: the kit's id is also the id of an imported design system (`design.custom.<id>`), so bots
follow it through the ordinary `designSystem` field, every picker lists it, and `designTokens`,
`designSystemDiff`, the profile brief and the artifact look all keep working unchanged.

The host owns the kit (`host/src/design/kits.rs`). Seven methods cover it:

- `brandKits {}` answers `{kits: [kit], count, licenseWarning}`; each kit carries its `swatch`, its
  `logos` (`{kind, url}`), its `fonts` (`{family, role, available, fallback}`), its `rules`, the
  `bots` and groups that follow it, and `systemId` (the same as `id`).
- `brandKit {id}` answers the same kit plus its resolved `tokens` and `baseTokens` (color, type,
  shape and layout groups), the generated `css` (`tokens.css`) and `designMd` (`DESIGN.md`).
- `brandKitBaseTokens {base}` answers `{base, name, tokens}`, the base's resolved groups, so the
  editor can tell an inherited value from an override without parsing a stylesheet.
- `brandKitDocument {id}` answers just `{tokensCss, designMd, filenames}` for a preview or a copy.
- `saveBrandKit {id?, name, description?, sourceUrl?, base?, overrides?, dark?, rules?, logos?,
  fonts?}` creates or updates a kit and its design system. `overrides` takes the same `colors`,
  `typeScale` and `shape` groups as `mergeDesignSystem`; a kit can't use itself as its base. `fonts`
  fills `font-heading`/`font-body` unless the person edited those tokens. A logo is an http(s)
  address (never a file), at most 12; a font is a family and a `heading`/`body` role, at most 6.
- `applyBrandKit {id, botIds}` saves each named bot's `designSystem` through the hub, so a running
  agent hears the identity change without a restart. Every id is checked first and all are saved
  or none; a group chat is refused and uses its own group editor.
- `deleteBrandKit {id}` removes the kit and its design system, refusing while a bot or group still
  follows it and naming three of them.

Every save keeps the kit's design system in sync: the system's description says it is a brand kit,
its brief teaches the palette, type, shape, layout, fonts, logos and rules, and its version history
is the ordinary `systemVersions` / `restoreSystem` history. `mergeDesignSystem` refuses a kit id so
an edit can't bypass the kit. `exportBrandKit {id}` on a kit exports the kit's own logos and fonts
and adds `DESIGN.md` to `tokens.css`, `tokens.json`, `brief.md`, `logos.txt`, `fonts.txt` and
`LICENSE.txt`; a non-kit system gets a `DESIGN.md` built from its own tokens too.

The desktop's **Settings → Brand kits** is the full editor: create a kit from scratch or from a
site (`extractBrandAssets`), edit the token sheet, font roles, logo addresses and rules, preview
and copy both documents, export the zip, delete it, and apply it to any number of bots. iPhone,
Android and the terminal show the same kits read-only under **Computer management → Brand kits**
(iOS/Android) or the actions menu (terminal): palette, base, followers, logos, fonts and rules, with
one line saying that editing and applying stay on the computer. An older host answers an unknown
method and the page says so instead of showing an empty kit list.

## Clients

The picker belongs in every client: one row in the bot's settings with a swatch and the name, fetched with
`designSystems` and saved with `updateBot`; clearing it is an explicit "None" choice. The group editor has the same
row, saved through `updateBot` like the bot's; its None means the group pins nothing. The host's `hello` version gates
the control, like the Library's.

The desktop's bot settings also offer **Import folder…** for this computer's bots: it picks a folder on this computer,
imports it with `importDesignFolder`, refreshes the catalog and selects the new system. Phones and the terminal list an
imported system through `designSystems` like any other; they don't pick a folder because it is a path on the computer.

The studio's own service surface is desktop-only except its read-only overview: installing and updating it, its
backups and log, and its project folders, file versions, catalog details and comments read and write this
computer's studio data. iPhone, Android and the terminal show `studioOverview` (state, catalog, projects, renders,
backups and update status) and keep the bot design-system picker and the shared projects, which are ordinary host
methods they can call.

Implementation status: the host (catalog, validation, profile brief, profile update, API) and all four clients
implement the picker for bots and groups. Brand kits follow the same split: the host, the desktop's editor and every
client's read-only page are written; the iPhone and Android builds and emulator checks still need a Mac (they were
written on Windows, without Xcode or an emulator), while their model decoding and the TUI's rows have unit tests.

## Compatibility

Additive. `designSystems` is a new method; bots saved before it have no `designSystem` and behave exactly as before.
`openDesignStatus` and `setOpenDesignService` are new methods, and `opendesign` is a new `hello` field: a client that
doesn't know them ignores them, and a host without them leaves the studio card out. `designStudio` is new too and
loopback only: a host without it leaves the window on its start page, which explains what is missing. The managed
engine's methods (`openDesignUpdatePolicy`, `setOpenDesignUpdatePolicy`, `openDesignUpdateCheck`,
`openDesignUpdateApply`) and the `update` key in `opendesign` are additive in the same way: an older host has no
updater and the **Updates** card stays out, and an older client ignores the key. The `themes` key
and the extra deck templates are additive: an older client lists the templates it knows and ignores the rest. No
`minApp` change is needed. `designPrompts` is additive too: a client that doesn't know it leaves
the prompt gallery out, and a host without it answers an unknown method. The editing methods are additive as well:
an older host answers an unknown method, and the extra `theme`, `themes` and `contrast` keys in `designSystems` are
ignored by a client that doesn't read them. No `minApp` change is needed. `studioCapabilities`
and `importStudioSystem` are additive in the same way: a client hides the rows an older host can't
answer, and a host without them leaves the studio card as it was. `studioCatalog`,
`studioConversations`, `openDesignBackups`, `backupOpenDesign` and `studioOverview` are new host methods with
the same rule: the cards that read them stay out or show one sentence on an older host, and no client breaks.
`studioOverview` is additive for phones and the terminal too: an older host answers an unknown method and the
sheet stays empty. The extra `export`, `versions`,
`media`, `commentsNote` and `mcp.transport` keys and the optional `projectId` in
`importStudioSystem` are additive too; `designFileVersions` and `designFileVersion` are new host
methods an older host answers as unknown. `importStudioSystem` keeps the project path working, and
a client that leaves `projectId` out reads the studio's own library. `importDesignFolder` is additive
too: an older host answers an unknown method and the bot settings leave **Import folder…** out.
The seven brand kit methods (`brandKits`, `brandKit`, `brandKitBaseTokens`, `brandKitDocument`,
`saveBrandKit`, `applyBrandKit`, `deleteBrandKit`) are additive in the same way: an older host answers an unknown
method, the desktop leaves the page's editor out, and the phone and terminal pages say so. A kit's
design system is an ordinary imported system, so a client that only knows `designSystems` sees and
picks it without knowing brand kits exist. A group's
`designSystem` is the same additive field on its bot row: an older client ignores it and an older host
leaves a group's members on their workspace pin. MCP write tools are classified by this host, not by the
daemon, so an older studio needs no change.

## Not yet

- The OpenDesign bundle itself: the repository declares the paths and the CI build in
  [the studio plan](../plans/opendesign-studio.md) but ships no binaries yet.
- A per-artifact override ("this one in Terminal").
- A lint that reads the system's tokens (the lint that ships checks the document, not the palette),
  and a host-side PowerPoint renderer (PDF and PNG render on the host; the `deck-export` skill still
  converts an approved deck to `.pptx` with an agent).
