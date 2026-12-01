# Workspace snapshots and restore

A snapshot is one checked zip of a bot's workspace, kept outside it under
`<CODYNC_HOME>/bots/<bot>/snapshots/<id>.zip`. `snapshot.json` inside the zip records the bot, label,
reason, time, byte total and every file's relative path, size and SHA-256. Files under `.git`,
`node_modules`, `target`, `.next`, `dist`, `build`, `.cache`, virtual environments, `__pycache__` and
`uploads-tmp` are skipped at every level, as are symlinks. A workspace above 20,000 files or 256 MiB
is refused rather than silently truncated.

## Creating

`createWorkspaceSnapshot {botId, label}` validates and writes the archive under a temporary name,
renames it only when complete, and keeps the newest 60. Desktop's **New terminal** has **Snapshot
first**, and the terminal UI's `N` opens a new terminal the same way. With it on, the client sends
`openTerminalTab {snapshotBefore: true}`: the host writes a "Before terminal" snapshot before it
starts the shell, so a failed snapshot opens no shell and a dropped client cannot leave the two out
of step. That flag needs **Workspace files** as well as **Shell commands**. Use
`createWorkspaceSnapshot` from a client before another dangerous run. The legacy one-shot
`runComputerCommand` (kept for older clients) does not snapshot.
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
