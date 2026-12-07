# Workspace snapshots and restore

A snapshot is one checked zip of a bot's workspace, kept outside it under
`<CODYNC_HOME>/bots/<bot>/snapshots/<id>.zip`. `snapshot.json` inside the zip records the bot, label,
reason, time, byte total and every file's relative path, size and SHA-256. Files under `.git`,
`node_modules`, `target`, `.next`, `dist`, `build`, `.cache`, virtual environments, `__pycache__` and
`uploads-tmp` are skipped at every level, as are symlinks. A workspace above 20,000 files or 256 MiB
is refused rather than silently truncated.

## Creating

`createWorkspaceSnapshot {botId, label}` validates and writes the archive under a temporary name,
renames it only when complete, and prunes to the bot's retention policy. Desktop's **New terminal**
has **Snapshot first**, and the terminal UI's `N` opens a new terminal the same way. With it on, the
client sends `openTerminalTab {snapshotBefore: true}`: the host writes a "Before terminal" snapshot
before it starts the shell, so a failed snapshot opens no shell and a dropped client cannot leave the
two out of step. That flag needs **Workspace files** as well as **Shell commands**. Use
`createWorkspaceSnapshot` from a client before another dangerous run. The legacy one-shot
`runComputerCommand` (kept for older clients) does not snapshot.
`workspaceSnapshots` lists the archives newest first and includes the policy in force.

## Retention

`setSnapshotRetention {botId, keep, days?}` saves how many newest archives stay (1 to 500, 60 by
default) and, optionally, an age limit in days (1 to 3,650). It prunes immediately and answers the new
list, so the policy and its effect arrive in one call. The policy lives in
`<CODYNC_HOME>/bots/<bot>/snapshots/retention.json` beside the archives, so it moves with the bot's
data; `workspaceSnapshots` echoes it as `retention {keep, days, archiveBytes}`. Every snapshot taken
afterward prunes with the same rule.

Cleaning up is a reviewed plan: `prepareComputerAction` with `snapshot.cleanup` lists every archive
outside the current policy as `snapshotIds`, with the bytes they free, and refuses when there is
nothing to drop. Unlike the broad file cleanup, the owner's paired phone may prepare it: it only
drops archives this policy already names, and the approval screen shows the count and bytes first.
Approval recomputes the list, so a snapshot taken or deleted while the dialog was open is never lost
by a stale review. Each removed archive is named in the result. All four clients expose **Save policy**
and **Clean up now**; the terminal UI uses `k` for the policy and `C` for the cleanup.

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
selection, restore and retention flow: newest kept and an optional age limit, **Save policy** and
**Clean up now** below the list. The terminal UI compares with Enter, scrolls the snapshot list with
the arrow keys, toggles files with Space, restores with `r`, creates with `c`, sets retention with
`k` (type the count, then an optional age in days) and deletes with `d`; `C` prepares the retention
cleanup. All four show the same summary and use the host's approval; the phone is not allowed to
bypass a review.
