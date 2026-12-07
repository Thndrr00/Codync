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
`cloudReady`, `backups`, `notice`, `restoreNotice`, and the last failure: `lastError`,
`lastErrorAt`, `retryAt`. A schedule that never ran is due once its
scheduled time today (or on its weekday) has passed, so enabling it just before the hour does not
wait a whole interval; after each run it moves one day or week ahead. `nextRunAt` is now while a run
is due. The background loop checks every five minutes.

A scheduled run that fails records why (`lastError`, one line, up to 400 characters) and a retry:
five minutes later, then ten, twenty, forty and an hour between failures, cleared by the first run
that works. `nextRunAt` is the retry while one waits, so every client shows it. A failure that a
setting must fix first (this computer outside an account, or the Codync cloud off) is recorded but
not retried, since every attempt fails the same way until the person changes it. A person's own
`runBackup` also records its failure (so the screen says why) but nothing retries it. Turning the
schedule off drops the retry; the last failure stays until a run works, because toggling the
schedule fixes nothing.

A backup needs the Codync cloud on and this computer in an account (`cloudReady`).

## Restore

`previewBackup { id, sections?, resolution?, cwd? }` downloads and opens the backup, then answers
exactly like `previewAccountImport`: per-section counts and each item's outcome. `restoreBackup`
applies it through the same import path; imported routines start off and new bots use `cwd`.
`deleteBackup { id }` removes one, row and ciphertext. The restore never changes anything before the
preview. Opening a backup never makes a key: on a computer whose vault lost it, `previewBackup` and
`restoreBackup` answer "Enter the recovery code first", and the restore wizard offers that step
before its preview. All four clients delete a backup only after a confirmation that names it. A new
install starts with no history, so each restore section offers **Show backups in the cloud** to list
what the account has before the first preview.

## Key recovery

`revealBackupKey` answers `{ key, fingerprint, notice }`: the recovery code is the 32-byte key in
base64url. Store it somewhere private; it is the only way to read backups if this computer's saved
key is lost. `recoverBackupKey { key }` answers `{ keyFingerprint, checked }`: it checks the code
against this computer's newest backup, or the cloud's list when it holds none (so a new install can
restore an old machine's backup), and saves it in the vault; `checked` says whether a backup proved
it, and a wrong code against a real backup fails before anything is saved. It needs the computer's
credential store to open, so losing the whole system keychain is outside what a recovery code can
repair. A paired device needs the control scope, like every other host method here; the code travels
only through the end-to-end encrypted channel. `keyFingerprint` is the first 16 hex characters of
the key's SHA-256, so a person can compare the code they kept with what the computer shows.

## Clients

- Desktop: **Settings → General → Encrypted cloud backup**, **Restore a backup** and **Backup key**
  (`BackupSection.tsx`). Key recovery is offered because the app runs beside its host.
- iPhone / Android: **Manage computers → Cloud backup**; schedule, run, restore and the recovery
  code.
- Terminal UI: **Cloud backup…** in the actions list (`^k`): `e` on/off, `c` daily/weekly, `h` hour,
  `w` weekday, `F5` back up now, `F6` refresh, `tab` picks a backup, `b` keeps both on a conflict,
  `F7` previews, `F8` restores (then `y`), `F4` deletes the chosen backup (then `y`), `F9` shows the
  recovery code and `F10` accepts one. A failed schedule lists why and when it retries.
- Headless: the same host methods over the loopback API.

Older hosts answer "unknown method"; clients show the error. Additive: no `minApp`/`minHost`
change.

## Deploying the cloud side

The cloud is deployed by hand ([releasing cloud changes](../guides/environments-and-deployment.md#releasing-cloud-changes)):

1. Create the R2 buckets `codync-backups` (main) and `codync-backups-dev` (dev), and set the
   `BACKUPS` binding in `cloud/wrangler.toml` (already there).
2. Apply the migrations, `0008_backups.sql`, `0009_backups_owner.sql` and `0010_backups_owner.sql`:
   `npx wrangler d1 migrations apply codync-dev --env dev --remote` and
   `npx wrangler d1 migrations apply codync --remote`. All three reach a database in one pass, in
   order; each is additive or backfilling, so the Worker from before any of them keeps working while
   they apply.
   - `0008` first created the table (`id`, `computer_id`, `owner_user_id`, `sha256`, `size`,
     `created_at`) before a backup was scoped to its account; a database that only has `0008` might
     lack `owner_user_id`.
   - `0009` rebuilds `backups` with `owner_user_id` filled from the computer that made each backup,
     copies the rows, and adds the account-scoped index `backups_computer(computer_id, owner_user_id,
     created_at DESC)`. A backup whose computer had no account keeps an empty owner, so the sweep
     still finds and removes it (row and ciphertext); D1 never re-runs an applied migration, so this
     is the step that repairs a `0008`-only database.
   - `0010` backfills the owner on the empty-owner rows whose computer has joined an account since,
     and adds `backups_age(created_at)` for the 90-day sweep and `backups_owner(owner_user_id,
     created_at)` for an account's list when a computer is removed. It changes no row's meaning for
     an active account; it only lets listing and the sweep see those backups as the account's.
3. Set the operator token for the orphan cleanup route: `npx wrangler secret put OPS_TOKEN --env dev`
   (and without `--env` for main). Unset, `/internal/backups/orphans` answers 404.
4. Deploy `npm run deploy:dev`, test a backup end to end on dev, then `npm run deploy:main`.

### Orphaned backup ciphertext

`POST /internal/backups/orphans` removes ciphertext in the backups bucket that no `backups` row
names (an upload whose insert failed after the object was written, or a delete that left the
object). A dry run lists what a real pass would delete and touches nothing:

```bash
cd cloud
CODYNC_OPS_TOKEN=… npm run backups:orphans -- --url http://127.0.0.1:8787 --dry-run
CODYNC_OPS_TOKEN=… npm run backups:orphans -- --url https://dev-api.codync.dev --dry-run
# Then, once the list is only real orphans:
CODYNC_OPS_TOKEN=… npm run backups:orphans -- --url https://dev-api.codync.dev --delete
```

The pass reads 1000 objects at a time, so `--repeat` (or a second run) catches a bigger bucket; it
leaves anything written in the last ten minutes alone (its upload may still be landing its row,
and a retry must not find the ciphertext gone) and any object not named `computerId/bkp-…`. The
15-minute cron also removes one page on its own.

Tests: host `backup::tests` (weekly/daily next run, failure retry, import body), `backup::crypto`
(seal/open), cloud `test/backups.test.ts` (store/list/delete, orphan sweep and its dry run, ops token),
iPhone `BackupTests` and `BackupWizardTests`, Android `BackupTest`, desktop `backup-status.test.ts`,
TUI `tui::manage::backup::tests`.
