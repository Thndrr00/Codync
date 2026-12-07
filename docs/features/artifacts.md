# Artifacts and the Library

An artifact is a self-contained HTML document a bot makes for the user to read as a whole or come back to: a report,
a plan, a comparison, a tracker, a dashboard (Grok Bot's Pages, on the user's own computer). The bot writes the HTML;
the host keeps it; every app shows it as a card in the chat and opens it full size. A chat's **Library** (Grok Bot's)
holds everything made or shared there: its artifacts, the files and images the bot shared, and the ones the user sent.
Asked to change an artifact, the bot publishes it again under the same id, and every open copy shows the new one.

## Bots

The built-in `chat` MCP server has two tools (`host/src/chat/artifacts.rs`):

- `publish_artifact {path, title?, artifact?}`: the HTML file (absolute or relative to the bot's working directory,
  up to 5 MiB, inline CSS and JS, libraries from a CDN allowed). Without `artifact` it makes a new artifact and needs
  a title; with `artifact` (an id) it replaces that artifact's HTML, and its title when given. The answer names the
  artifact's id and carries `lint: {ok, issues}`: a cheap check of the file before it is saved (doctype, `lang`,
  viewport, title, image `alt`, dead links, focus ring, reduced motion, inline event handlers). Warnings are advice and
  never block a publish; an error means the file isn't an HTML page. The bot sees the list and can fix it in the same
  turn.
- `list_artifacts {}`: the bot's artifacts, newest first, with each one's id, title, last publish time and the path of
  its current HTML. To make changes the bot edits a copy and publishes that: the stored file is the live one, checked
  against its size and SHA-256 on every read.

When to make one is part of every bot's instructions (`chat::outbox::INSTRUCTIONS`): an artifact instead of a long
message, one artifact per subject, updated rather than made again. A session whose frozen instructions predate
artifacts gets a one-line reminder of this with each message in the bot's own chat (`turn.rs`, like `send_file`'s).
An artifact follows the bot's [design system](design-systems.md) when it has one.

A publish in the bot's own chat also posts an artifact card there: a final `agent` entry with
`{text: "Artifact: <title>", final: true, artifact: {id, title, updatedAt}}`. Older apps show the text. In a routine
run or a request from another bot the artifact is saved and in the chat's Library, but no card is posted (`card` in the
answer says so), and the bot mentions it in its reply. A publish during a turn in a **group chat** posts the card in the
group too, signed by the member that published it (`author`), and the group's Library lists it. The artifact stays its
author's: its HTML, versions and updates are the member's. A reply to that card is a message in the group quoting the
card, so the room asks that member (`chat::group`), never the group's chief.

A message about an artifact is a reply to its card: `replyTo` carries the artifact id and quotes it under its current
title (`replies::quote`), and the bot reads `[Codync: this is about your artifact "<title>" (id …). Its current HTML is
<path>; …]` instead of the quoted text (`artifacts::note`). A reply may also carry `annotation: {selector, note}` (a
CSS selector into the artifact and a short note, up to 500 and 1000 characters); the bot reads
`[Codync: about "<title>" at <selector>: <note>]` before the reply's text (`replies::annotation`). An annotation needs
a reply to an artifact's card.

## Host

- Storage: `~/.codync/bots/<bot>/artifacts/<id>.html` holds the newest HTML (replaced whole: written to `.partial`,
  then renamed). The details live in kv as `artifact.<bot>.<id>`:
  `{id, botId, title, size, sha256, createdAt, updatedAt, entryId?, rev, approval, slides?, slideApproval?}`, where
  `entryId` is the newest card,
  `rev` the sync rev of the last change and `approval` the user's review (`draft`, `in_review` or `approved`; older
  records are approved). Deleting the bot deletes both.
- API (Control access, like the chat):
  - `library {botId}` → `{items}`, newest first (`host/src/chat/library.rs`): the chat's artifacts
    `{kind: "artifact", at: updatedAt, artifact: Artifact}`, files its bot shared
    `{kind: "file", at, entryId, file: {id, name, size, sha256}}` (read with `readFile`) and files the user attached
    `{kind: "attachment", at, entryId, file: {id, name, size}}` (read with `readUpload`), from its newest 500 messages
    with files. A group id works the same way: its artifacts are those its members published there (the ones whose card
    is in the group), each keeping its author's `botId` for reading and changing it.
  - `readArtifact {botId, artifactId, offset}` → `{data: <base64>, size, artifact: Artifact}`, chunks of at most
    384 KiB like `readFile`.
  - `renameArtifact {botId, artifactId, title}` → `{artifact}`. Titles are trimmed, 1–200 bytes, no control
    characters. The newest card (`entryId`) takes the new title too, so older apps and a cache that missed the rename
    show it.
  - `setArtifactApproval {botId, artifactId, approval, note?}` → `{artifact}`. `approval` is `draft`, `in_review` or
    `approved` (the artifact's `approval` on the wire; an artifact saved before approvals is `approved`). A new
    artifact starts as a draft, and publishing a new version of an approved one sends it back to `draft`; the newest
    card takes the new state too. A guest review link or a public link can be made for any published version;
    approving records that the user accepted the version they saw. An optional `note` (at most 2,000 characters) is
    what the person says with the verdict: it reaches the bot as a line in its chat, the project's activity ring
    (`designActivity`, with `note`) and the `artifactApproval` event (`note`). See
    [review verdicts and notes](#review-verdicts-and-notes).
  - `setSlideApproval {botId, artifactId, index, approval}` → `{artifact}`. A deck only: `index` is the slide's
    position in `slides` (0-based) and `approval` is `approved`, `in_review` or `draft`. The artifact's
    `slideApproval` (`[{index, status}]`) keeps one entry per slide looked at; its own `approval` is `approved` only
    when every slide is, otherwise `in_review`. A new version of the deck starts the review over, so the slides
    approved for the old one don't carry to the new one.
  - `reviewItems {botId?}` → `{items}`, newest first: every artifact of that bot (every bot without `botId`) waiting
    for the user's look (`draft`, `in_review` or `changes_requested`), each
    `{botId, artifactId, title, approval, author, at, age}`, where `age` is how long ago it was published (ms) and
    `author` the bot's name. Approve with `setArtifactApproval`.
- Event: `{"type": "artifact", "rev", "artifact": Artifact}` on every publish and rename, stamped with a global rev
  like every other change, so the catch-up (`/events?since=`) replays the artifacts changed after the client's cursor.
  Apps upsert what the events bring and fetch the `library` when they show it; one they can't read is skipped
  (no rewind), and older apps ignore it.
- Additive: no `minApp` change. The apps show the Library only when the host's `hello` version is 2.25.0 or later
  (an older host has no `library`); cards need no check, since only those hosts post them.
- Analytics: `artifact_published {change, card}` and the `library` and `artifact` screens
  ([analytics events](../reference/analytics-events.md)).

## Apps

All four clients show the same things; layout follows each platform.

- **Card** (in the chat, for an `agent` entry with `artifact`): the top of the artifact itself, scaled down and not
  interactive, clipped to the card's corners, over a footer row with the artifact symbol (`chart.bar.doc.horizontal`),
  the title and "Artifact". It shows the newest version of that artifact (from `readArtifact`), whichever card it is.
  Tapping or clicking opens the viewer; the message menu still has Copy, Reply and reactions. In a group the card is a
  member's: read it with the entry's `author` (the artifact's `botId`), not the group's id, and the viewer's message box
  replies in the group so the room asks that member.
- **Viewer**: the artifact full size in a web view of its own (scripts on, no access to the app, storage of its own; a
  tapped web or mail link opens in the system browser, and other schemes go nowhere; the artifact sending itself or a
  new window elsewhere without a tap goes nowhere, and a card opens nothing. The desktop app checks the tap in its main
  process: a click or Return/Space in the window within a second, after the viewer loaded, opens one link; a
  touchscreen tap in the artifact never reaches the main process, so it opens nothing).
  - Header: close (`xmark`, "Close artifact"), the title in the middle (tapping it renames the artifact: "Rename
    artifact", "Artifact title") with a pin beside it when the artifact is pinned, "Signed by this computer ·
    <algorithm>" under it when the version is signed, and a share action: desktop "Save as HTML", "Save as PDF" and
    "Save as PNG" (the last two once the artifact has loaded), "Open in browser" and "Public link…" (create, copy or
    revoke an HTTPS "Anyone with the link" link); iPhone and Android the system share sheet with `<title>.html`. The
    phones' More actions menu also offers "Save as HTML", "Save as PDF" and "Save as PNG" through the host
    (`exportArtifact`, `exportArtifactFile`). The More actions menu (`ellipsis`) has Pin/Unpin, Versions, Delete
    artifact (which asks first), "Public link…" on the phones (the same create, copy and revoke list) and
    Watermark… on the desktop and phones. A PDF prints the whole page; a PNG is its first 1440×900, the same window
    the visual baseline uses (the desktop's own PNG grows to the page's full height).
  - Bottom: a message box, "Message about “<title>”", that sends a reply to the artifact's card (`entryId`) to its
    bot. It keeps a draft of its own (`<bot>/artifact/<id>`), apart from the chat's. The viewer stays open; when the bot publishes the artifact again, it reloads. An artifact without a card
    (published in a routine run) has no message box: there is nothing to reply to.
  - Loading shows the shared spinner; a failure shows "Couldn't open the artifact" with the error.
- **Library**: the chat's artifacts and the files shared in it, grouped Today / Yesterday / This week (the last
  seven days) / Earlier. An artifact row is the artifact symbol, a pin when it is pinned, and its title; it opens the
  viewer, and its menu has Open, Rename artifact, the share action, Pin/Unpin, Versions and Delete artifact (which asks
  first, then reads the Library again; its cards stay in the chat). A file the bot shared is its file symbol, name and
  size, and saves like its card in the chat. An image the user sent shows a thumbnail and opens full size; other files
  they sent show their name and size. Empty: "Library is empty" / "Artifacts {name} makes and files shared in this chat
  show here."
  - Desktop: a Library tab in the conversation details panel (Details · Library · Memory · Settings).
  - iPhone and Android: the same tab in the bot's details sheet, which tapping the chat's title opens.
- **Terminal UI**: a card is a `▤ Artifact: <title>` line. On the selected message, `o` opens the artifact in the
  computer's browser (its HTML written to a temporary file), `f` saves `<title>.html` to Downloads, like files, and
  `P`/`G` ask the host for a PDF or a PNG. The Library is a tab of the bot's pages (`L`, ⇧← ⇧→): `↵`/`o` opens an
  artifact in the browser, `f` saves any row to Downloads, `P`/`G` save an artifact as a PDF or PNG (also on a deck),
  `r` renames an artifact, `p` pins or unpins it, `v` lists its versions (`↵` restores one, after asking),
  `l` lists its public links (over the Library or a deck; `n` makes a 7-day link and copies it, `y` copies the selected
  active link, `r` revokes the selected link after asking) and `d` deletes it (after asking).

Desktop: an artifact loads from `codync-artifact://<id>` (`apps/desktop/src/main/artifacts.ts`), its own origin, into
a sandboxed frame: the chat window's content security policy would block an artifact's scripts in a `srcdoc` frame.
What it opens goes to the browser by the Viewer's rule (`https`, `http` and `mailto` only): from the viewer only, after
a click or Return/Space; cards open nothing. **Save as PDF** and **Save as PNG** are printed by the main process, not the
renderer: a hidden window loads the same `codync-artifact://<id>` page, waits for its load and a short settle, prints A4
with backgrounds (`printToPDF`) or captures the page (`capturePage`, growing the window to a longer page), and writes
where the Save dialog points. The viewer offers them after its frame loaded; the Library row's menu offers them too.
When the shell has no main-process renderer, the desktop asks the host instead (`exportArtifactFile`), which saves the
same PDF or PNG through the native Save dialog.

Host rendering (`host/src/chat/artifact_export.rs`) uses the same hidden headless Chromium and scratch folder,
timeout, output cap and process-tree ownership as a video's stills (`chat/video/render.rs`).
`exportArtifactFile {botId, artifactId, format}` prints the whole page to A4 with backgrounds and no header or footer,
and a deck's slides each on their own page, or captures the 1440×900 first screen for a PNG. Both carry the
artifact's watermark and count one export against the day's quota, like `exportArtifact`. The PNG is the first screen
on purpose: Chromium's command-line screenshot captures the viewport, and the PDF is the full page for anything
longer.

## Versions, pin and delete

Each publish that replaces an artifact keeps the previous HTML as a version (`artifacts/<id>.<at>.html`, ten at most).
`artifactVersions {botId, artifactId}` lists them newest first; `restoreArtifact {botId, artifactId, at}` puts one back
and saves the current state as a version first, so a restore is reversible. Check-ins that never promote leave no
empty version.

`pinArtifact {botId, artifactId, pinned}` keeps an artifact at the top of its Library; the payload carries `pinned`.
`deleteArtifact` removes the metadata, the current HTML, staged copies and every version; cards already posted in the
chat stay, and the Library is refetched.

Every app opens the same list from the artifact's menu (and its viewer's): each version newest first, with the title it
had, its age and its size, and Restore per row. Restoring asks first; the list, the Library, the viewer and the card
read again once it is done.

## Anchored comments

A comment names a node of a published artifact and what to change there, so the bot edits that part instead of
rewriting the whole page:

- `addArtifactComment {botId, artifactId, selector, text}` → `{comment: {id, selector, text, mentions, at}}`. `selector`
  is a CSS selector into the artifact's HTML (for example `#pricing .card:nth-child(2)`), trimmed, 1–500 characters, no
  control characters; `text` is trimmed, 1–4000 characters. The artifact must be published. Each artifact keeps its
  newest 200 comments (the oldest are dropped first), under kv `artifact.<botId>.<id>.comments`; they are not artifacts,
  so the Library and the sync events never list them. `deleteArtifact` removes them with the artifact.
- `mentions` is every `@name` in the text that names a bot on this computer, resolved to its bot id (case-insensitive,
  longest name first, at a word start; an email's `a@b` is not one).
- `artifactComments {botId, artifactId}` → `{comments}`, newest first.
- `addCommentReply {botId, artifactId, commentId, text}` → `{reply: {id, commentId, text, mentions, at}}` and
  `commentReplies {botId, artifactId, commentId}` → `{replies}`, newest first. Each artifact keeps its newest 500
  replies across its comments under kv `artifact.<botId>.<id>.replies`.
- The bot reads comments and their replies with `read_artifact_comments {artifact}`
  (`host/src/chat/artifact_comments.rs`), and every bot's instructions say to change just what each asks and publish the
  whole artifact again.

## Design activity

`designActivity {projectId?, limit?}` → `{activity}`, newest first and limited to 50 by default (at most 200). Each entry
is `{kind, actor, botId?, artifactId?, title?, projectId?, at}`, where `kind` is `share`, `publish`, `approval`,
`comment` or `restore`, `actor` is the bot's name or `You`, and `at` is epoch milliseconds. It reads a bounded ring of
the newest 200 entries in kv `design.activity`; `shareDesignProject`, `publish_artifact`, an approval, a comment or
reply and `restoreArtifact` write to it. It is read-only and never reaches the cloud or another computer.

## Guest review links

`reviewerLink {botId, artifactId}` → `{url, token, expiresAt}` makes a local, account-free review page for one published
artifact. The token is 16 random bytes (base64url) kept in kv `review.link.<token>` for seven days; `url` is
`http://127.0.0.1:<port>/review/<token>`. The page shows the artifact read-only with **Approve** and **Request
changes**, which `POST /review/<token>/decide` (`decision=approve|changes`) turns into `setArtifactApproval` (approved
or in review). The artifact's HTML is framed under `sandbox allow-scripts` with no origin of its own.

The limitation is deliberate: these review links have no accounts, no public internet address and no cloud relay.
The URL names `127.0.0.1`, so it works only while this host runs and only from this computer; anyone sitting at the
machine with the URL can decide. `deleteArtifact` forgets the artifact's links. For a link anyone can open, see
public links below.

## Public links ("Anyone with the link")

`publishArtifactLink {botId, artifactId, days?}` → `{url, id, expiresAt}` makes an HTTPS link anyone can open
without an account. The host uploads the version shown at that moment to the Codync cloud as an **immutable
snapshot**: publishing a new version does not change an existing link, and `url` is the capability. `days` is
1–365 (seven by default), and one artifact keeps at most ten active links.

- **Host storage**: `host/src/chat/artifact_links.rs` keeps `{id, botId, artifactId, url, token, sha256, createdAt,
  expiresAt, revokedAt?}` under kv `share.artifact.<bot>.<artifact>.<link>`. The token is part of `url`; the apps
  never receive it as a separate field, and no signing key is ever returned.
- **Cloud storage**: `cloud/src/routes/artifact-links.ts` verifies the host's `Codync-Sig`, requires a claimed
  computer on an active account, checks the SHA-256 of the uploaded HTML, and stores the bytes in the
  `ARTIFACTS` R2 bucket as `<computerId>/<linkId>`. D1 `artifact_links` (`migrations/0007_artifact_links.sql`)
  keeps the link's owner, expiry and revocation; it keeps no token. An unclaimed computer or a deleted account
  can't create a link, and a link stops serving (410) if its computer is unclaimed or its account is deleted.
- **Token**: 32 random-looking bytes, base64url, computed as
  `HMAC-SHA256(ARTIFACT_LINK_KEY, "codync/artifact-link/v1\n<id>\n<computerId>\n<expiresAt>\n<sha256>")`.
  `ARTIFACT_LINK_KEY` is a Worker secret (at least 32 bytes), so a dump of D1 or R2 does not make a link openable.
  Changing the secret invalidates every existing link, which is also a way to revoke all of them at once.
- **Public route**: `GET /v1/share/<id>?t=<token>` (`https://api.codync.dev` in production,
  `https://dev-api.codync.dev` in dev) serves the HTML with `Cache-Control: no-store`,
  `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `X-Frame-Options: DENY`,
  `X-Robots-Tag: noindex, nofollow` and a `Content-Security-Policy` whose `sandbox allow-scripts` gives the page an
  opaque origin (no cookies, storage or access to the API origin), `form-action 'none'` and `frame-ancestors 'none'`.
  There is no route that lists links, by token or otherwise.
- **Expiry and revocation**: an expired link answers 410 (404 once the sweep removes its row), a revoked link answers
  410, and a missing or wrong token answers 404 (so a guess reveals nothing). `revokeArtifactLink {botId, artifactId, linkId}` → `{revoked: true, id}`
  removes the R2 object and marks the D1 row revoked. The host revokes every public link before `deleteArtifact`
  removes the artifact; if the cloud cannot be reached the delete is refused, so an unreachable public copy is never
  left behind. Deleting a bot revokes its links first and queues any the cloud can't reach (`share.artifact.revokes`
  in kv); the relay retries them on its next cloud state pull, so a bot deleted while offline does not leave a public
  page behind (if the computer never reconnects, the link still stops at its own expiry). The 15-minute cron deletes
  expired, revoked and no-longer-owned rows (unclaimed computers and deleted accounts) and their objects.
- **Listing**: `artifactLinks {botId, artifactId}` → `{links}` newest first. A link is
  `{id, createdAt, expiresAt, state}` where `state` is `active`, `expired` or `revoked`; only an active link carries
  `url`. Expired and revoked links stay in the list as history until the artifact is deleted, without their token.
- **Rate limit and size**: uploads and public reads share `ARTIFACT_LIMITER` (120 per minute, keyed by account for
  uploads and by sender IP plus link for reads). A public snapshot is capped at 5 MiB even when the artifact's own
  design quota is larger: the host refuses it before uploading and the Worker refuses a larger body with 413. The
  digest in the query must match the body before anything is stored.

**Why R2, not the computer's Durable Object:** the relay is end-to-end encrypted and exists only while the host is
connected; adding an unauthenticated plaintext path to it would weaken that boundary and make a public link fail
whenever the computer sleeps. R2 gives the link its own lifetime and keeps the artifact usable while the computer is
offline. The trade-off is one upload per link and one more bucket to create.

**Manual deployment (neither the cloud nor the relay is deployed by CI; this change touches only the cloud):** create
the bucket in each environment, apply the D1 migration, set the secret, then deploy:

```bash
cd cloud
npx wrangler r2 bucket create codync-artifacts-dev
npx wrangler d1 migrations apply codync-dev --env dev --remote
npx wrangler secret put ARTIFACT_LINK_KEY --env dev   # at least 32 bytes, e.g. openssl rand -base64 32
npm run deploy:dev

npx wrangler r2 bucket create codync-artifacts
npx wrangler d1 migrations apply codync --remote
npx wrangler secret put ARTIFACT_LINK_KEY
npm run deploy:main
```

The `[env.local]` worker uses an emulated `codync-artifacts-local` bucket; `npm run dev` needs
`ARTIFACT_LINK_KEY` in `cloud/.dev.vars` for local links to work. The host methods are additive: no `minApp` change,
and an older host answers the desktop's, phones' and terminal's Public link action with an error.

A public link is a snapshot with its own lifetime: setting an artifact's expiry stops new public links but does not
shorten links made earlier, and a new artifact version leaves them as they were. Revoke the link (or delete the
artifact) to stop one sooner.

The desktop (its viewer and Library share menus), the phones (the viewer's More actions, `ArtifactPublicLinkSheet` /
`ArtifactPublicLinkSheet.kt`) and the terminal UI (its Library and deck) offer public links: each lists them newest
first, marked active, expired or revoked, with Copy and Revoke, and creates one for 7, 30 or 90 days. The terminal
lists them with `l`, makes a 7-day link with `n` (which copies its URL), copies the selected active link with `y`, and
revokes the selected link with `r`, after asking; expired and revoked links stay as history without a URL.

## Approvals and notices

`setArtifactApproval` (and a deck's `setSlideApproval` that changes the deck's verdict) emits an `artifactApproval`
event and, when the artifact's bot has notifications on (`notify` is not `false`), leaves a notice in the bot's chat:
`Artifact approved: <title>`, `Artifact rejected: <title>` or `Artifact sent back to draft: <title>`.

## Exporting a deck

A deck exports as one PDF: **Save as PDF** on the desktop, iPhone or Android (or `P` in the terminal UI) prints the
whole deck, each slide starting a new page, so the approved deck can be sent as a single document. **Save as PNG**
saves the slide or screen shown first (1440×900), not every slide. Both renders count one export against the day's
quota.

The `deck-export` bundled design skill (`market/design_skills/deck-export/SKILL.md`, Extensions → Skills → Design)
turns an approved artifact or deck into a `.pptx` with `python-pptx` and shares it with `send_file`. It is documented,
not vendored: the computer needs `python-pptx` (`python3 -m pip install --user python-pptx`), and the skill tells the
bot to stop and say so when it is missing, never to claim a file it did not make. Deck artifacts themselves are HTML;
PowerPoint is an export of the approved slides, not a second source.

Public links, HTML, PDF and PNG exports are available on every client; the phones and the terminal UI ask the host to
render, while the desktop prefers its own main process. The accessibility audit and visual baselines remain
desktop-only.

## Turn attribution and reported use

- **A turn owns its version.** Every publish records the bot turn that made it in `turn` (kv
  `artifact.<bot>.<id>`), and every saved version keeps the turn that published it. The versions sheet on
  iPhone, Android, desktop and the terminal shows "Turn N" when the host recorded one; an artifact from an
  older host, or one published outside a turn, simply has none. Restoring a version belongs to the turn
  that restored it, while the version it replaced keeps its own attribution, so "restore output" stays
  reversible and traceable.
- **The agent's own numbers.** A finished turn's `session/prompt` answer may carry `usage`
  (`inputTokens`, `outputTokens`, `cachedWriteTokens`, `cachedReadTokens`, optionally a total and a
  `costUsd`). The host keeps exactly what was reported on the turn's final reply as `EntryData.usage`
  (`host/src/turn_usage.rs`); it never estimates, and a zero-only report stays absent. The full
  conversation on every client shows one line under the turn ("12,340 tokens · $0.03"), and JSON clients
  ignore it when an older host omits it.
- The daily token budget still counts what a turn spent (`budget::spent`); the per-turn reading is the
  detail behind that tally, not a second budget.

## Provenance and design quotas

- **Provenance**: a version published by a bot that follows a design system or an OpenDesign project, or that names
  the render template it started from (`publish_artifact {path, title?, template?}`), records
  `provenance: {designSystem?, designProject?, template?, at}` in the artifact's details (kv
  `artifact.<bot>.<id>`). `designSystem` and `template` are names as the user sees them (`Terminal`, `Landing page`),
  `designProject` is the OpenDesign project id, and `at` is when that version was published. It is additive: an
  artifact saved before it has none, and clients that don't know it ignore it. The apps show one line under the
  viewer's title ("Follows Terminal · OpenDesign acme").
- **`designQuotas {}`** → `{artifactMb, imagesPerDay, exportsPerDay}`, default `{5, 50, 50}`, stored in kv
  `design.quotas`. **`setDesignQuotas {artifactMb?, imagesPerDay?, exportsPerDay?}`** (this computer only) changes the
  fields it names; `artifactMb` is 1–100, the two daily caps are 0–1000.
- `publish_artifact` and `restoreArtifact` write at most `artifactMb`; `generate_image` counts one generation per bot
  per local day (kv `design.usage.images.<day>.<bot>`); `exportArtifact` and `exportArtifactFile` each count one export
  per local day (kv `design.usage.exports.<day>`), and a desktop PDF or PNG printed locally is counted by `noteExport`.
  A refused call says the quota in one sentence.
- **`exportArtifact {botId, artifactId}`** → `{data: <base64>, size, sha256, artifact}`: the artifact's whole HTML
  for a client to save or share, counted against the day's exports. The iPhone and Android use it for "Save as HTML".
- **`exportArtifactFile {botId, artifactId, format}`** → `{data: <base64>, size, sha256, format, artifact}`: a PDF
  (`pdf`) or PNG (`png`) the host renders from the artifact's HTML with its hidden Chromium, counted against the same
  day's exports. The PDF is the whole page at A4 with backgrounds and no header or footer, and a deck's slides each on
  their own page; the PNG is the first 1440×900. Both carry the artifact's watermark. Phones and the terminal UI use
  it; the desktop's main-process renderer remains the default there and this is its fallback.
- **`artifactQr {botId, artifactId}`** → `{svg, payload, version, size}`: an SVG QR for the artifact's
  `codync://artifact/<id>` link, encoded here in byte mode at error correction M in the smallest version that fits
  (1–10, capped at 120 bytes). The code has no dependency and reaches no network, so a client can show it for a
  phone to scan into the artifact.
- **`watermarkArtifact {botId, artifactId, text}`** → `{artifact}`: stores a corner label (trimmed, one line, at most
  120 bytes; an empty text clears it) in the artifact's details, so every app and every later version shows the same
  label. Each viewer draws it fixed in the bottom-right corner: the desktop frame and its PDF, PNG and Open in browser
  wrappers, the iPhone and Android viewers, and the host's `exportArtifactFile` PDF and PNG (the same class and style,
  `codync-watermark`, in every client). A card's preview leaves it out. **Watermark…** in the viewer's More actions sets
  or clears it on the desktop, iPhone and Android; the terminal viewer has no editor (it opens the artifact in the
  browser).
- `usage` carries the counters and settings under `design` (`artifactMb`, `imagesPerDay`, `exportsPerDay`,
  `imagesToday`, `exportsToday`); clients that don't know the field ignore it.

## Design library: handoff, baselines, retention and backup

The design methods live in `design::library` (`host/src/design/library.rs`) and read what the host already stores:
no git host API and no browser service.

- **`open_handoff_pr {botId, artifactId, repo?, base?}`** → `{prompt, path, repo, branch, base, remote, asked}`. It
  reads the workspace's git configuration locally (remote `origin`, the base branch), composes the exact prompt for
  the bot's own agent and hands it that prompt as a turn (`Cmd::Prompt`). With no remote, or no repository, the
  prompt asks for a patch under `design-handoff/` and nothing is pushed. The branch is
  `codync/<artifact-slug>-<stamp>`; the base never receives a commit.
- **`storybook {botId}`** → `{path, index, components, count}`. Reads the components in
  `design-handoff/` and writes `storybook/index.html` plus one page per component: an HTML page is
  framed live, a React, Vue or Svelte source is shown as code. One sentence when the folder or its
  components are missing.
- **`exportDesign {botId, artifactId, format}`** → `{format, path, bytes, screenshot, artifactId}`.
  `svg` writes the artifact's 1440×900 render (a vector board with its title when the host can't
  capture it) and `penpot` writes a Penpot-compatible JSON skeleton with one page and board, both
  under `design-exports/<slug>/` in the bot's workspace.
- **`handoffChecklist {botId, artifactId}`** → `{artifactId, ready, items}`. Five items in order:
  `tokens` (a design system/project or `tokens.css`), `states` (hover, focus, disabled and reduced
  motion on pages with controls), `a11y` (the publish lint's errors and warnings), `tests` (a test
  file or folder in the workspace) and `pr` (a git `origin`). Each item carries `label`, `ready` and
  one sentence of evidence; a handoff with an item false says so instead of claiming it is done.
- **`artifactSpec {botId, artifactId}`** → `{name, props, slots, tokens, markup}`: the published page read as a
  component. Props come from `data-prop` elements (`data-prop-type`, `data-prop-default`) and named form controls, slots
  from `data-slot` or `<slot>`, tokens from the page's `--custom-properties`, and the markup keeps `{{name}}` where a
  prop binds. **`exportSpec {botId, artifactId, target}`** writes `design-exports/<slug>/` for `react`, `vue`, `svelte`,
  `swiftui` or `compose`, plus a README; any other target is refused with the allowed list.
- **`uiSpec {botId, artifactId}`** → `{components, sourceHash}`: the page as the OpenUI tree of regions, headings,
  buttons, inputs, tables, charts, links and images. **`publishUiSpec`** stores it as `<id>.ui.json` beside the artifact
  and removes it with the artifact.
- **`designWebhooks {}`** → `{url, events, secret}`; **`setDesignWebhook {url, events, secret?}`** sets one HTTPS
  endpoint (HTTP only on this computer) called on `publish`, `approve`, `comment` and `export` with
  `{event, botId, artifactId, at}`. With a secret, each delivery carries
  `X-Codync-Signature: sha256=<HMAC-SHA256>`; the secret lives in the vault and is never returned. Delivery is spawned
  and retried twice with backoff, so a slow receiver never holds the publish.
- **`visual_test {botId, artifactId, baseline?}`** → `{changed, percent, baseline}`. It renders the artifact with the
  host's hidden renderer (headless Chromium, 1440×900, the same window and settle a video still uses), stores the
  first render at `artifacts/<id>/baseline.png`, and afterwards compares SHA-256 first and per-pixel difference
  second (`image`, tolerance 2 per channel). `baseline: true` stores a new baseline on purpose.
- **`visualTestAll {botId}`** → `{changed: [{artifactId, percent}], total, stored, failed}`. Every published artifact is
  rendered and compared against its baseline the same way, most changed first; an artifact with no baseline gets one
  (`stored`), and one that can't render is named in `failed` instead of stopping the batch.
- **`artifactAudit {botId, artifactId, violations?}`** → `{issues, source}` (`design::library`). The desktop injects the
  copy of axe-core under `apps/desktop/node_modules` into the artifact's own frame (or a hidden window on the same
  bytes) and reports its violations; the host merges them with `designLint`'s findings, each issue carrying `level`,
  `rule`, `message`, the element's `selector` when one is known, and the `source` that found it (`axe` or `lint`).
  Without a report nothing is invented: `source` is `lint` and the lint answers alone.
- **`artifactMetrics {botId, artifactId, metrics?}`** → `{metrics, at, previous, deltas}`. The viewer measures the
  rendered page (transferred bytes, DOM element and image counts, the images' bytes, font faces, largest contentful
  paint through a PerformanceObserver) and reports the numbers here; the host keeps the run in kv
  `design.metrics.<bot>.<artifact>` beside the one before it and answers how each number moved (`deltas`), or the last
  run when called without `metrics`.
- **`designLint {botId, artifactId}`** → `{issues, system}`. The publish lint plus, when the bot follows a design
  system, `design/lint::check_brand`: hex colors outside the palette and font families outside its stacks
  (`off-palette-color`, `off-brand-font`).
- **`designDrift {botId}`** → `{missing, extra, ok, systemId, system, artifactId}`. The bot's newest artifact
  against the active system's `tokens.css`: `missing` names the palette tokens its HTML never uses, `extra` lists the
  hex colors the palette doesn't carry, and `ok` is both empty. The check is textual and counts colors in copy too.
- **`setArtifactRetention {days}`** → `{days, pruned}`. Days in kv `artifact.retention.days`, default 30; `0` keeps
  every version the ten-version cap allows. Old versions are pruned on every publish and on host start.
- **`watchDesignTokens {botId, path, on}`** stores the watch (`design.tokens.watch.<bot>`). After each publish of that
  bot, if the active system's sheet changed since the last write, the host rewrites the file through
  `write_design_tokens` (overwrite) and posts one line in the bot's chat.
- **`backupLibrary {botId}`** writes `artifacts-backup-<stamp>.zip` in the bot's workspace: `library.json` (artifact
  details and version lists) plus `artifacts/<id>.html` and each version. **`restoreLibrary {botId, path}`** reads
  every entry into memory, checks the format, bot, paths, sizes and SHA-256 against the manifest, and only then
  writes files (metadata last; a failure removes the files it created). Bots and other artifacts are never touched.

## Forms, live data and signatures

- **Forms**: an artifact may post `{type: "codync:form", values}` to its viewer. The viewer sends it as the user's
  message (`send {botId, replyTo, form}`), and the bot reads
  `[Codync: form values from "<title>": {…}]` before the message (`chat::artifact_forms`). A form is one flat object
  of text, numbers, booleans or null: at most 40 fields, 2,000 characters a field and 16 KB in all. It needs a reply
  to the artifact's card, like an annotation: a viewer whose artifact has no card says "This artifact has no card to
  answer" instead of inventing one.
- **Live data**: an artifact asks `window.codyncFetch(url, {method, body})`; the viewer calls
  **`artifactFetch {botId, url, method?, body?}`** and posts the answer back. The host makes the request under the
  egress policy (public HTTPS only, this computer and its LAN never), GET by default, POST only with a body, returns
  `{status, contentType, bytes, json? | text?}` and refuses an answer over 1 MB instead of cutting it. Every viewer
  installs `window.codyncFetch` in the artifact's own document: the desktop in its `codync-artifact://` frame
  (`main/artifacts.ts`), the iPhone in `ArtifactWebView.swift` through `WKScriptMessageHandler`, and Android in
  `ArtifactWebView.kt` through `WebViewCompat.addWebMessageListener`. A card has no listener, so a form or fetch it
  posts goes nowhere, and the artifact never reaches the host except through these messages.
- **Signatures**: **`signArtifact {botId, artifactId}`** signs the version's SHA-256 with this computer's Ed25519
  identity (`remote::identity`, the key phones already trust) and saves `signature: {algorithm, keyId, sha256,
  signature, signedAt}` in the artifact's details; **`verifyArtifact`** reads the file again and answers
  `{valid, reason, artifact}`. A new version or a restore clears the signature. Without a signing key the fallback is
  a tagged SHA-256 plus the computer id, never an identity; it is marked `algorithm: "sha256"`. The desktop, iPhone
  and Android viewers show "Signed by this computer · <algorithm>" under the title and offer Sign artifact and Check
  signature; the terminal opens the HTML in a browser and shows neither.
- **Plugins**: `approvePlugin` also signs the approved payload with the same identity, stored as
  `ownerSignature` / `ownerKeyId` / `ownerSignedAt` in the plugin registry beside the integrity digest.

## Inspecting an artifact

Both methods read the published artifact's HTML on this computer without a browser; nothing renders it and nothing
writes. Each needs a published artifact (`artifact is not yet published` otherwise); an older host answers an unknown
method, which the app shows in the sheet.

- **`pageOutline {botId, artifactId}`** → `{headings: [{level, text, id?}], landmarks: [{role, label}], images:
  {total, missingAlt}}`, the page as a screen reader meets it (`design::outline`). Headings are `h1`–`h6` in document
  order, with their text (tags, entities and whitespace resolved) and `id` when they have one; the contents of
  `script`, `style` and `template` never count. Landmarks are elements with an explicit ARIA landmark `role` or the
  semantic elements that map to one (`nav`, `main`, `header`, `footer`, `aside`, `form`, and a `section` that is
  named); `label` is the accessible name from `aria-label` or `aria-labelledby`, empty when it has none. `images`
  counts `<img>` elements, and `missingAlt` those with no `alt` attribute at all (`alt=""` is a deliberate
  decorative image). The desktop viewer shows it in its **Accessibility outline** sheet.
- **`checkLinks {botId, artifactId}`** → `{ok, broken: [{url, status}], checked, truncated}` (`design::links`). Every
  absolute `http`/`https` `href` and `src` is collected in document order and deduplicated (a fragment is not part
  of what a server serves), then each of the first 20 is probed through the egress policy with a 5-second timeout,
  six at a time: HEAD, and GET when the server refuses HEAD (`405`/`501`). A link is broken when it answers 400 or
  worse or doesn't answer; `status: 0` means refused by the policy, DNS, TLS or the timeout. `truncated` says the
  page named more links than were checked. The desktop viewer shows the list in its **Check links** sheet.

The viewer's motion choice is a setting of the computer, not of one artifact: **`viewerPreferences {}`** →
`{reducedMotion}` and **`setViewerPreferences {reducedMotion}`**, kept in kv `viewer.preferences`
(`chat::artifact_view`). While it is on, a viewer injects
`*{animation:none!important;transition:none!important}` into the artifact's document, so the artifact's own animation
and transitions stop without the page cooperating. The desktop, iPhone and Android viewers' **Reduce motion** row
(in **More actions**) toggles it, and every frame follows, cards included.

## Comment crops, pins and review filters

- **`addArtifactComment {botId, artifactId, selector, text, shot?}`**: `shot` is a base64 PNG crop (512 KB at most,
  PNG magic checked, an optional `data:image/png;base64,` prefix accepted), written beside the HTML as
  `artifacts/<artifactId>.<commentId>.png`. The comment carries `shot: true`; **`readArtifactCommentShot`** returns
  `{data, size}`. Deleting the artifact removes its crops with its comments, and so does the 200-comment cap.
- **`pinMessage {botId, entryId, on}`** pins a chat message (at most 50; only a user or agent message in the chat
  itself) and answers `{pinned: [{entryId}]}`. The transcript payload (`history`) puts pinned entries first and marks
  each `data.pinned: true` (`chat::pins`).
- **`reviewItems {botId?, projectId?, approval?}`**: `projectId` keeps one design project (the version's
  `provenance.designProject`, else its bot's project) and `approval` picks one state (`draft`, `in_review`,
  `approved`); with none it keeps the inbox (a draft or in review). Each item carries `projectId` when it has one.

## Project roles, quotas and presentation

- **`designProjectRole {projectId, botId?, role?}`** sets `view`, `comment` or `edit` for one bot in a project this
  computer knows (a shared design project or a bot's OpenDesign project); with neither bot nor role it lists them.
  A bot with no role keeps `edit`, as before roles existed. `view` cannot comment, publish or share a guest review
  link; `comment` can comment but not publish or share; `edit` can do all three (`host/src/design_roles.rs`). The
  check runs before the work in `publish_artifact`, `addArtifactComment`/`addCommentReply` and `reviewerLink`.
- **`setProjectQuota {projectId, exportsPerDay?, imagesPerDay?}`** stores a project's own daily caps (0–1000, `null`
  clears one) and **`projectQuota {projectId}`** reads them. They are checked before the computer's: a project's
  image count is today's generations by bots that name it, its exports have their own counter
  (`design.usage.project.exports.<day>.<project>`), and the global quota still applies after (`design_quotas`).
- **`setPresentationTimer {botId, minutes}`** and **`presentationTimer {botId}`**: the viewer's countdown setting
  (0–180 minutes, 0 off), stored per bot in kv `design.presentation.<bot>`. The host runs no clock: each client
  counts down while it presents.

## Review cards in Slack and Discord

A bound Slack or Discord channel posts an artifact waiting for review as a card with **Approve** and **Request
changes** buttons, once per version (`channel.review.slack.<artifactId>`, `channel.review.discord.<artifactId>`). A
press from someone on that channel's allowlist becomes `setArtifactApproval` and settles the card with the choice;
someone else changes nothing. Slack reads the press from its `block_actions` payload (Socket Mode or the interactivity
URL) and Discord from its component interaction.


## Approval before sharing

Artifacts have four review states: Draft, In review, Approved and Changes requested.
Use the artifact review inbox to approve, send for review or request changes.
HTML, PDF and PNG exports (including ZIP collection exports) and new public links
require approval of the current revision. A new revision after approval returns to
Draft; a new revision after requested changes goes back to In review, ready for another
look. Restoring an older version returns to Draft and clears slide approvals.
Existing public links remain immutable snapshots; revoke a link to withdraw it.
Legacy artifacts with no recorded review state retain their approved status.
The host rejects unapproved exports before spending an export quota or rendering.


## Design review room

Open an artifact waiting for review in its review room: the eye button on the desktop's
Review page and on Android's Documents → Reviews, or `o` on the terminal's Review page.
The room compares the current revision's text with a saved version (the one it replaced,
or any older one you pick), lists the comments left on the page and marks those written
before this revision as answered. **Approve** approves this revision. **Request changes**
marks it Changes requested and sends the bot one message with your note and the open
comments; the bot's next revision of the same artifact comes back to the room In review.
Requesting changes needs a note or at least one open comment. The iPhone app keeps the
inbox's Approve and Request changes buttons without the room.

## Review verdicts and notes

Every review inbox (desktop Review page, the iPhone and Android Documents → Reviews list, the terminal Review
page) can approve or send for review or back to draft, and each offers a note with the verdict. The note is
optional; an empty one sends the same decision as before. It reaches the artifact's bot as a second paragraph of
the notice in its chat (a bot told not to notify is left alone), stays on the project's activity entry under
`note` (`designActivity`), and rides the `artifactApproval` event's `note`. Approving the same state again with a
note still records and sends it, so a reviewer can add a slower "looks good" after the fact.

Requesting changes from the review room sends the note twice already — once in the revision request's message and
once on the recorded approval — which is intentional: the message tells the bot what to change, the record keeps
it in the activity.


`artifactReviewRoom {botId, artifactId, compareAt?}` → `{artifact, versions, compare, comments, openComments}`.
`compare` is `{at, addedCount, removedCount, added, removed, identical}` over each version's readable text (scripts,
styles and tags removed; the first 40 lines per side), `null` with no saved version; each comment adds `addressed`
(written before `artifact.updatedAt`). `requestArtifactRevision {botId, artifactId, note?}` → `{artifact, entry}` posts
the message in the bot's main chat first, then sets `changes_requested`; it refuses a terminal bot and a request with
neither a note (≤ 2000 characters) nor an open comment. Nothing new is stored (`host/src/chat/review_room.rs`).


## Smart collections

In Collections, create `Ready | state:approved kind:page` to save a live filter.
The host recomputes membership when the Library's collections refresh, including
artifacts added after the collection was saved. Combine space-separated rules:
`bot:<id>`, `state:draft|in_review|approved|changes_requested`, `kind:page|deck`,
`after:YYYY-MM-DD` (inclusive) and `before:YYYY-MM-DD` (exclusive), using UTC dates
and each artifact's latest revision date. `tag:Brand_assets` matches membership in
the manual collection named “Brand assets”; underscores stand for spaces.
Rules are ANDed and limited to this Library's visible artifacts. Empty smart
collections remain saved. Save the same name with new rules to edit it; Delete
removes the saved filter. Smart membership cannot be changed with Add/Remove.
API: `setCollection` also accepts `rules` separately; `collections` returns the
saved `rules` and current `artifactIds`, preserving the manual collection shape.


## Read-only studio browser

On iPhone and Android open Computer management → OpenDesign → Browse studio
files and comments. In the terminal open OpenDesign and press `b`; use arrows
and Enter to open an item, Backspace to go back, and `r` to refresh. Browse studio
projects, their files, saved HTML revisions and conversation comments. Text is
selectable and HTML is shown as source, without running studio scripts. Binary
files report that they cannot be read as text. Editing, restoring and rendering
stay in the desktop studio; its existing file/history/comments browser is unchanged.

`studioBrowse` accepts only the opaque navigation requests returned in each
`items[].request` and returns `{title, items: [{id, label, detail, request}], content?}`.
The host resolves file/version handles against the studio's current listings,
allowlists metadata, rejects traversal and sanitizes upstream error messages.
No daemon token, local file path or mutation method is exposed by this API.
