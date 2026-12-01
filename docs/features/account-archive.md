# Account archive

Proposal 38. The host answers `exportAccount`, `previewAccountImport` and `importAccount`
(`host/src/account_archive/`), and desktop (macOS, Linux, Windows), iPhone, Android and the
terminal UI use them. One JSON file carries an account between computers.

## What travels

- **Bots**, as the same portable bundles `exportBot` makes: name, instructions, agent, model,
  options, fallbacks by name, approval profile and looks.
- **Routines** of those bots, with their triggers. Imported routines start turned off.
- **Memory**: each bot's notes and, once, the shared layer, as file names and text.
- **Artifact metadata**: title, kind, update time and collection names. Contents stay on the
  computer that made them, so an artifact that isn't here is listed as unavailable.
- **Settings**: daily token limits, per bot and for all bots together.

Nothing tied to the exporting computer travels: folders, accounts, connectors, commands,
secrets, chat history and artifact contents stay there. The file is readable JSON, so its
screen says to share it only with people you trust.

## Preview and conflicts

`previewAccountImport { archive, sections?, resolution?, cwd? }` returns, per section, how many
items are new, already here, conflicting or unavailable, and every item with a one-line reason.
The same plan backs the import, so what the person approved is what happens.

`resolution` is `skip` (keep what is here, the default) or `keepBoth` (add the imported item
beside it). Bots, routines and memory notes are renamed with ` (imported)` or `-imported` when
both are kept; `MEMORY.md` merges the lines it lacks instead of being duplicated. `sections`
narrows the import; omitting it, or sending an empty list, imports every section.

Clients preview the file they just chose, with every section selected, and start the next file
clean instead of keeping the previous choices. A computer that answers after the file was chosen
gets one more preview request, not a spinner.

`importAccount` makes new bots in `cwd` (required only when a bot must be created) through the
same `bundle::import` path as `importBots`. One item that fails doesn't stop the rest: the answer
has counts per section and each failure with its error.

## Clients

- Desktop: **Settings → General → Account archive** (`AccountArchiveSection.tsx`), with Save and
  Open dialogs in the main process.
- iPhone: **Manage computers → Account archive**; export through the system share sheet, import
  through the file picker.
- Android: **Computer management → Account archive**; export through the system share sheet,
  import through the system file picker.
- Terminal UI: **Account archive** in the actions list (`^k`): `F5` exports, `F6` previews the
  file at the path, `F7` asks to import, `tab` switches to Keep both and `y` confirms.
- Headless: `codync-host account export <file>`, `codync-host account preview <file>` and
  `codync-host account import <file> [--yes]`.

Older hosts answer "unknown method"; clients show the error. Additive: no `minApp`/`minHost`
change.

Tests: host `account_archive::tests` (file limits, plan under both resolutions, memory merge,
preview counts, settings when no section is named), iPhone `AccountArchiveTests`, Android
`AccountArchiveTest`.
