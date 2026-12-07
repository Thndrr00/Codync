# Workspace file manager

Every bot with a folder gets a file manager on all four clients: **Files** in the desktop computer
panel and the bot's Files sheet, **Files** inside a bot's **Computer** page on iPhone and Android,
and the **Files** tab of the terminal UI's computer sheet.

## Reading

`listComputerFiles {botId, path}` lists one folder (folders first, then files) with `name`,
`directory`, `link`, `size` and `modified`. A link row is shown but never opened. The path is
relative to the bot's folder; `..`, absolute paths and canonical targets outside the folder are
refused. A folder returns at most 500 rows.

`workspaceFileInfo {botId, path}` returns the name, size, SHA-256, modification time, MIME type and
whether the viewer can show it as text or an image. `previewWorkspaceFile` returns up to 128 KiB of
UTF-8 text or a `binary: true` marker, with `image` and `mime` when the file is an image.
`workspaceImagePreview {path}` returns a small PNG (at most 480 px) for the terminal UI's half-block
viewer; it is limited to a 20 MiB source image. `downloadWorkspaceFile {path, offset}` streams base64
chunks of at most 384 KiB; the client checks the size and SHA-256 before saving.

The terminal UI draws an image with colored half blocks from `workspaceImagePreview`; text files
keep the ordinary text preview. Desktop, iPhone and Android request the same preview, so an image is
never downloaded whole just to look at it: desktop checks it against 20 MiB first, and so do the
phones before they read the file's chunks. Desktop saves through the same native save dialog as a
shared chat file. iPhone hands a verified temporary file to the share sheet; Android opens the
system share sheet; the terminal UI saves to the user's Downloads folder after checking its SHA-256.

All four clients refuse a file above 100 MiB. iPhone, Android and the desktop picker check the
declared size before reading it, and all three name a file they cannot read instead of silently
doing nothing; the host refuses any chunk sequence that would exceed the same limit.

## Writing

`uploadWorkspaceFile {path, uploadId, offset, data, done}` writes 384 KiB chunks to a temporary file
under the bot's data folder and moves it into place on the final chunk. A chunk out of order, an
existing target, or a file above 100 MiB is refused; a failed upload leaves the original untouched.
Empty files are valid.

An upload survives an interruption. Asking with the same `uploadId` and `path`, at offset 0 with no
data, returns `resume`: the byte count the host already holds, or `null` when it holds nothing. A
client that lost the connection (or the app restarted) continues from that offset instead of
starting over, and a chunk the host already wrote is accepted as a retry rather than failing as out
of order. Every client shows a progress bar while a file uploads and, on failure, the host's reason
with **Retry** and **Dismiss**: Retry asks `resume` and sends only what is left. Desktop keeps the
picked bytes in memory for the retry; iPhone and Android do the same and never re-read the picker.

Rename and delete never change anything directly. The client calls `prepareComputerAction`:

- `file.rename {path, name}` binds the source's current SHA-256 into the plan.
- `file.delete {path}` does the same.

The host returns an approval id, a human summary and the paths. `resolveComputerAction
{approvalId, approve}` either executes the plan or cancels it. Execution recomputes the digest, so a
file edited while the dialog was open is refused rather than renamed or deleted under a stale
review. Plans expire after five minutes, belong to one bot and execute once.

## History

Uploads, renames, deletes and snapshot restores append one line to
`<CODYNC_HOME>/bots/<bot>/workspace-history.jsonl`: time, path, optional previous path, action, size,
SHA-256 and actor (`owner:local`, `device:<key>` or the bot). `workspaceFileHistory {path, before?,
limit?}` returns the newest events that name that path (a rename names both), newest first, and pages
through them: `before` is the count of matching events to skip, `limit` defaults to 50 (at most 200),
`total` is how many match and `next` is the value for the following page, or `null` at the end. A
page scans the newest 5,000 log lines, which is far more than one file accumulates between restores.
Every client keeps the older rows on screen and offers **Older changes** until `next` is null; the
terminal UI pages with `m`. Edits an agent makes with its own tools are not intercepted; the log
records changes made through this manager, not a filesystem audit.

## Permissions and clients

All calls require the bot's **Workspace files** capability. The host checks it again when an
approval executes. Desktop, iPhone and Android use the same host methods; the terminal UI implements
upload from a local path, download to Downloads, rename, delete, paged history, image preview,
retryable upload and retention cleanup. Groups have no folder and are refused.
