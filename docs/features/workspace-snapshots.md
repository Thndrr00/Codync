# Workspace snapshots and restore

A snapshot is one checked zip of a bot's workspace, kept outside it under
`<CODYNC_HOME>/bots/<bot>/snapshots/<id>.zip`. `snapshot.json` inside the zip records the bot, label,
reason, time, byte total and every file's relative path, size and SHA-256. Files under `.git`,
`node_modules`, `target`, `.next`, `dist`, `build`, `.cache`, virtual environments, `__pycache__` and
`uploads-tmp` are skipped at every level, as are symlinks. A workspace above 20,000 files or 256 MiB
is refused rather than silently truncated.

## Creating

`createWorkspaceSnapshot {botId, label}` validates and writes the archive under a temporary name,
renames it only when complete, and keeps the newest 60. Desktop's terminal has **Snapshot first**
before it opens a shell. `runComputerCommand` also accepts `snapshotBefore: true` and writes a
"Before command" snapshot before a one-shot command; no current client calls that legacy one-shot
API (the computer panel now opens terminal tabs), so this flag has no client entry point. Use
`createWorkspaceSnapshot` from a client before another dangerous run.
`workspaceSnapshots` lists the archives newest first.

## Comparing

`workspaceSnapshotDiff {snapshotId, path?}` rescans the workspace with the same exclusions and
returns `added`, `modified` and `deleted` rows. A modified row carries the current and previous
sizes. The comparison is content-based (SHA-256), not timestamps. Added files exist only in the
current workspace, so they are shown but cannot be selected for restore; modified and deleted files
can.

## Restoring

`prepareComputerAction` with `snapshot.restore {snapshotId, paths}` validates that every path is in
the snapshot and returns the list and count for review. On approval the host first writes a
"Before restore" snapshot of the current workspace, then writes each selected file through a
temporary file and checks its size and SHA-256 from the snapshot. Files not selected are left alone,
nothing extra is deleted, and every restored path gets a `restored` history event. `snapshot.delete`
removes one archive through the same approval queue; it never touches the workspace.

## Clients

Desktop (**Snapshots**), iPhone and Android (**Computer → Snapshots**) share the same list, diff,
selection and restore flow. The terminal UI compares with Enter, scrolls the snapshot list with the
arrow keys, toggles files with Space, restores with `r`, creates with `c` and deletes with `d`. All
four show the same summary and use the host's approval; the phone is not allowed to bypass a review.
