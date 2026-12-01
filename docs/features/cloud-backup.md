# Encrypted cloud backup

Proposal 37. The host schedules, seals and uploads the account file from
[account archive](account-archive.md); desktop (macOS, Linux, Windows), iPhone, Android and the
terminal UI read the same state. The key never leaves the host's vault (`market/vault.rs`), so the
cloud stores ciphertext it cannot read.

## What happens

1. `exportAccount`'s archive (bots, settings, routines, memory and artifact metadata) is serialized.
2. `backup/crypto.rs` seals it with XChaCha20-Poly1305 and a random 32-byte key, magic
   `codync-backup/v1\n` + nonce + ciphertext.
3. `remote/cloud.rs` sends it to `PUT /v1/host/backups/:id?sha256=…`; the cloud keeps the bytes in
   the `BACKUPS` R2 bucket and only the digest, size and time in D1 (`backups`).
4. The host keeps the key in its vault (`backup.key`) and the newest 14 records in kv; uploads
   beyond 14 are deleted from the cloud.

The cloud sweeps backups older than 90 days, and those of computers or accounts that are gone.

## Schedule

`setBackupSchedule { enabled, cadence, hour, weekday }`: `cadence` is `daily` or `weekly`, `hour`
is local 0–23, `weekday` is ISO (1 Monday, 7 Sunday). `backupStatus` answers:
`enabled`, `cadence`, `hour`, `weekday`, `lastRunAt`, `nextRunAt`, `keyFingerprint`,
`cloudReady`, `backups`, `notice`, `restoreNotice`. A schedule that never ran is due once its
scheduled time today (or on its weekday) has passed, so enabling it just before the hour does not
wait a whole interval; after each run it moves one day or week ahead. `nextRunAt` is now while a run
is due. The background loop checks every five minutes.

A backup needs the Codync cloud on and this computer in an account (`cloudReady`).

## Restore

`previewBackup { id, sections?, resolution?, cwd? }` downloads and opens the backup, then answers
exactly like `previewAccountImport`: per-section counts and each item's outcome. `restoreBackup`
applies it through the same import path; imported routines start off and new bots use `cwd`.
`deleteBackup { id }` removes one. The restore never changes anything before the preview.

## Key recovery

`revealBackupKey` answers `{ key, fingerprint, notice }`: the recovery code is the 32-byte key in
base64url. Store it somewhere private; it is the only way to read backups if this computer's saved
key is lost. `recoverBackupKey { key }` checks the code against the latest backup before saving it in
the vault; it needs the computer's credential store to open, so losing the whole system keychain is
outside what a recovery code can repair. A paired device needs the control scope, like every other host method here; the code travels
only through the end-to-end encrypted channel. `keyFingerprint` is the first 16 hex characters of
the key's SHA-256, so a person can compare the code they kept with what the computer shows.

## Clients

- Desktop: **Settings → General → Encrypted cloud backup**, **Restore a backup** and **Backup key**
  (`BackupSection.tsx`). Key recovery is offered because the app runs beside its host.
- iPhone / Android: **Manage computers → Cloud backup**; schedule, run, restore and the recovery
  code.
- Terminal UI: **Cloud backup…** in the actions list (`^k`): `e` on/off, `c` daily/weekly, `h` hour,
  `w` weekday, `F5` back up now, `F6` refresh, `tab` picks a backup, `b` keeps both on a conflict,
  `F7` previews, `F8` restores (then `y`), `F9` shows the recovery code and `F10` accepts one.
- Headless: the same host methods over the loopback API.

Older hosts answer "unknown method"; clients show the error. Additive: no `minApp`/`minHost`
change.

## Deploying the cloud side

The cloud is deployed by hand ([releasing cloud changes](../guides/environments-and-deployment.md#releasing-cloud-changes)):

1. Create the R2 buckets `codync-backups` (main) and `codync-backups-dev` (dev), and set the
   `BACKUPS` binding in `cloud/wrangler.toml` (already there).
2. Apply the migrations, `0008_backups.sql` and `0009_backups_owner.sql`:
   `npx wrangler d1 migrations apply codync-dev --env dev --remote` and
   `npx wrangler d1 migrations apply codync --remote`. `0008` first created the table before a
   backup was scoped to its account, and D1 never re-runs a migration it already applied, so
   `0009` rebuilds `backups` with `owner_user_id` (backfilled from the computer's owner), keeping
   the rows and adding the account-scoped index. A database that only has `0008` is repaired by
   the same step; there is no need to recreate it.
3. Deploy `npm run deploy:dev`, test a backup end to end on dev, then `npm run deploy:main`.

Tests: host `backup::tests` (weekly/daily next run, import body), `backup::crypto` (seal/open),
cloud `test/backups.test.ts`, iPhone `BackupTests`, Android `BackupTest`.
