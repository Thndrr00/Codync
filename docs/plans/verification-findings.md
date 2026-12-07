## Verification scope (read-only)

> Estado: **cerrado**. Todas las correcciones de esta lista están aplicadas en la rama; el registro
> con commits está al final del documento. Las que quedaron fuera se enumeran en
> [estado de las 50 propuestas](proposals-50-status.md).

- Worktree: `C:\Users\Edwin Villeda\.local\share\opencode\worktree\58550d\feat\opendesign-integration`
- HEAD: `a2997cfc1`; comparison base from the integration notes: `257a8fd8a` (265 commits).
- Ran `cargo fmt --check` in `host/`: **passes**.
- Ran static checks only: changed-file scans, method-name cross-checks, Rust array/count checks, JSON catalog checks, mojibake/UTF-8 scan.
- No files edited, no commits, no builds/tests/apps run.

---

## P0 — build blockers

### Android

1. **`apps/android/app/src/main/kotlin/com/codync/android/AppStorePrivacy.kt:7`** and
   **`apps/android/app/src/main/kotlin/com/codync/android/AppStoreSecurityCenter.kt:8`**
   - Why wrong: both files call `WireJson.decodeFromJsonElement(...)` but neither imports `com.codync.android.core.WireJson`. Kotlin imports are file-scoped; the wildcard import in `AppStore.kt` does not apply. `:app:compileDebugKotlin` will fail with “Unresolved reference: WireJson”, so the new Security center and Privacy data map screens cannot build on Android.
   - Exact fix: add `import com.codync.android.core.WireJson` to both files.

No equivalent missing-import or array-count mismatch was proven in Rust/desktop/Swift; those cannot be fully proven without compiling.

---

## Host / shared logic

### P1 security

2. **`host/src/teams/roles.rs:118-121` + `:139` — corrupt role data escalates every paired device to Owner.**
   - Why wrong: `roles()` does `super::read(store, KV).unwrap_or_default()`. If `teams.roles` is unreadable/corrupt, the map becomes empty; `role_of()` then returns `Role::Owner` for every device. A Reader can gain approval, rule-changing, extension-install, and role-management powers from one bad kv blob.
   - Exact fix: make `roles()` return `Result<BTreeMap<...>>` and propagate it through `role_of()`, `permit()`, `set()`, and `list()`. If propagation is too invasive, fail closed (`Reader`) on read errors and log the error; never fall back to Owner. Do the same for `actors()`/`store.devices()` at `:158`.

3. **`host/src/teams/roles.rs:240-304` + `host/src/api/mod.rs:80` — role checks are bypassed by unmapped mutating methods.**
   - Why wrong: `permit()` returns `Ok(())` for any method not in `needed()`. `deleteBot` (`host/src/api/bots.rs:312`) is not mapped, and `updateBot` (`host/src/api/bots.rs:211`) is only mapped when the body contains rules/instructions. An explicitly assigned `reader` can therefore delete a bot or change its folder/model/cwd, because `target()`/`needed()` return `None` and the call is allowed.
   - Exact fix: deny by default for mutating methods, or add explicit mappings:
     - `deleteBot`, `createBot`, non-rule `updateBot` fields → Owner-only (new admin power or explicit `role == Owner` check).
     - `saveRoutine`, `runRoutine`, `deleteRoutine` → `ChangeRules`.
     - connector/service/terminal/workspace mutations → `InstallExtensions`/Owner as appropriate.
     Add regression tests proving a `reader` cannot call `deleteBot` or change `cwd`.

### P1 data loss

4. **`host/src/teams/tasks.rs:91-93` and `host/src/teams/handoff.rs:70-72` — unreadable storage silently becomes an empty board.**
   - Why wrong: `tasks()` and `list_all()` use `super::read(...).unwrap_or_default()`. A corrupt or temporarily unreadable kv value is shown as “no tasks/handoffs”; the next `make`/`send`/`settled` writes a one-item list over the old data.
   - Exact fix: change `tasks()` and `list_all()` to return `Result<Vec<...>>`, and propagate through `list`, `make`, `apply`, `send`, and `tool_call`. For best-effort paths such as `settled()`/`owner()`/`state()`, log the error and return without writing. The same pattern exists at `host/src/design/references.rs:35` and `host/src/design/activity.rs:99`; fix those too or document why their rings may be discarded.

### P2 API correctness / docs

5. **`host/src/backup/mod.rs:327` — `revealBackupKey` returns a 64-character fingerprint where everything else uses 16.**
   - Why wrong: `backupStatus.keyFingerprint` (`:262`, `key_fingerprint` at `:220`) and `recoverBackupKey` (`:342`) return the first 16 hex characters; `revealBackupKey` returns the full SHA-256. `docs/features/cloud-backup.md:46` says `keyFingerprint` is the first 16 characters. Clients do not display the reveal fingerprint today, but any client that compares it will mismatch.
   - Exact fix: `"fingerprint": hex(&wire::sha256(&[&key[..]])).get(..16).unwrap_or_default()` and add a test that all three fields agree.

6. **`host/src/api/openapi.rs:45` vs `:270` — the method table covers 45 of the 81 methods in its own `Method` enum.**
   - Why wrong: the description says “the method table below maps each documented method to its request and answer schema”, but 36 enum values (`acpAdapters`, `comfy*`, `connectorHealth`, `credential*`, `extensionsHealth`, `pluginReviewQueue`, `designWebhooks`, `designTokens`, `artifactSpec`, `uiSpec`, …) have no row. The new test at `:1283-1323` only checks a hard-coded subset, so it cannot catch this.
   - Exact fix: add the missing rows, or change the description to “the documented subset” and change the test to iterate every value in the `Method` enum.

### P3 analytics

7. **`host/src/tui/app/analytics.rs:55-68` — new overlays fall through `_ => None`.**
   - Why wrong: `screen_on_top()` only maps Usage, Pair, Network, Memory, Library/Deck/Versions/PublicLinks, Routines/RoutineTools/Flow, Market, Help, Form, Group. Attention, Branches, BranchChat, Replies, SecurityCenter, Backup, AccountArchive, Privacy, Team, Health, etc. are never reported as the current screen, so `screen_viewed` counts under-report the new surfaces.
   - Exact fix: add explicit arms mapping each new overlay to a `Screen` value (and add the corresponding `Screen` variants), or return a generic `Screen::Other` for unmapped overlays.

---

## Android

8. **`apps/android/app/src/main/kotlin/com/codync/android/AttentionInboxSheet.kt:122-124` — no loading state; errors show “Nothing needs you right now.”**
   - Why wrong: `model.page` starts as an empty `AttentionPage`, so before the first response the sheet says “Nothing needs you right now.” The error branch at `:91-97` is rendered separately, so an offline/failed load shows both the error and the empty-state sentence.
   - Exact fix: add `var loading` to `AttentionInboxModel` (true before the call, false in `finally`), render `Spinner()` while loading, and only show the empty sentence when `!loading && model.error == null && model.page.items.isEmpty()`.

9. **`apps/android/app/src/main/kotlin/com/codync/android/AttentionInboxSheet.kt:23` — unused `close` parameter.**
   - Why wrong: `close` is never referenced; the sheet relies on `LocalDismissModal`. This is a warning and hides whether closing is intentional.
   - Exact fix: remove the parameter and its call-site lambda, or call `close()` from an explicit close action.

10. **`apps/android/app/src/main/kotlin/com/codync/android/PrivacyDataMapSheet.kt:47` — `uri.openUri(...)` can throw.**
    - Why wrong: unlike iOS (`URL(string:)` optional), Android passes the host URL directly to `LocalUriHandler`; a malformed/unsupported URL crashes the sheet.
    - Exact fix: wrap in `runCatching`, show an inline error, or validate the scheme before opening.

---

## iOS

11. **`apps/ios/Kit/Sources/CodyncKit/Models/PushAlert.swift:22-30` — “Approve” can silently choose “always allow”.**
    - Why wrong: `option(for:)` matches the first kind with prefix `"allow"`. If the card offers `allow_always` before `allow_once` (or only `allow_always`), the notification button answers the always-allow option without showing the rule. `host/src/chat/attention.rs:183-186` deliberately refuses batch approve unless both `allow_once` and `reject_once` exist, because “always allow” needs its rule shown first.
    - Exact fix: match exact kinds — `allow_once` for Approve, `reject_once` for Reject — and return `nil` otherwise so the tap opens the card.

12. **`apps/ios/App/CodyncApp.swift:371-378` + `host/src/remote/push.rs:177` — every `needsInput` alert gets four actions, including non-approval questions.**
    - Why wrong: the `needsInput` category always contains `Approve`, `Reject`, `Reply`, and `Review request`; questions/takeovers sent by `chat/takeover.rs:72` and `external/permission.rs:107` have no `approval`, so the two approval buttons do nothing (the delegate falls through to opening the chat). `docs/features/cross-device.md:66` says iOS adds “Approve, Reject and a text Reply”, which is both a count mismatch (four actions) and a semantics mismatch (actions on non-approvals).
    - Exact fix: register two categories (for example `needsInput` with Reply/Review only, and `needsInputApproval` with Approve/Reject/Reply), and choose the category in `push.rs` based on `approval.is_some()`. Update the doc to describe the four actions only for approvals, or remove `Review request` from the general category.

13. **`apps/ios/Kit/Sources/CodyncUI/Thread/AttentionInboxView.swift:52-55` — empty message appears next to load errors.**
    - Why wrong: `if model.items.isEmpty` shows “Nothing needs you right now.” even when `model.errors` is non-empty, so an offline/failed inbox says both “Couldn’t load” and “Nothing needs you”.
    - Exact fix: gate the empty sentence on `model.errors.isEmpty && !loading`.

---

## Desktop

14. **`apps/desktop/src/renderer/views/AttentionInboxView.tsx:44,69` — no loading state; “Nothing waiting” and “Nothing needs you right now” during the first request.**
    - Why wrong: `AttentionInbox.sources[].page` starts `null`, so `rows` is empty and the subtitle says “Nothing waiting”. iOS already has the correct `loading` helper (`AttentionInboxView.swift:74`).
    - Exact fix: add `get loading()` to `AttentionInbox` (`sources.some(s => s.page === null && !s.error)`), show a `Spinner` while loading, use “Loading…” in the subtitle, and only show the empty sentence when `!loading && !rows.length && !errors.length`.

15. **`apps/desktop/src/renderer/views/settings/PrivacyDataMapSection.tsx:21,33-34` and `SecurityCenterSection.tsx:23,46-47` — spinner forever when offline.**
    - Why wrong: `liveClient()` returns `null` unless `store.connection.kind === 'online'` (`parts.tsx:62`); both load functions `return` without setting `data` or an error, so the `data === null` branch renders `Spinner` indefinitely. There is no offline message or retry until the connection changes.
    - Exact fix: when `!client`, set a distinct offline/error state (for example `{ error: 'Connect to this computer to see the security center' }`) and render it; keep the existing `online` effect to retry.

16. **`apps/desktop/src/renderer/views/BotRoster.tsx:221`, `ChatWindow.tsx:482`, `shared/models.ts:229` — pre-existing mojibake.**
    - Why wrong: visible strings/comments contain double-encoded text (for example a broken middle dot, `Stopping…` and a mangled emoji sequence), which renders badly in menus and docs.
    - Note: `git blame` attributes these to `cf5728beb` in the base (`257a8fd8a`), so they are **not introduced by this integration branch**. If the review is expected to include the integrated app rather than only the branch diff, fix them separately; otherwise leave them out of this change.

---

## Shared localization

17. **New screens are not in the language catalogs.**
    - Why wrong: the desktop imports the iOS catalogs directly (`apps/desktop/src/renderer/lib/l10n.ts:1-10`), and iOS/Android use the same keys. New keys such as `Brand kits` (`BrandKitsView.swift:20`), `Extensions health` (`ExtensionsHealthView.swift:28`), `Report a problem` (`ReportProblemSheet.kt:87`), `Team`, `Routine tools`, `Saved replies`, and many state strings are absent from **all ten** non-English JSON files. `ar.json` is also missing even `Preview` (used by `BackupView.swift`/`BackupSheet.kt`).
    - Exact fix: add the added UI strings to `apps/ios/Kit/Sources/CodyncKit/Resources/Languages/{ar,de,es,fr,ja,ko,pt-BR,ru,zh-Hans,zh-Hant}.json`; because the desktop reads these files, one catalog update covers desktop, iOS, and Android.

---

## Cloud

18. **`cloud/migrations/0008_backups.sql:6` — editing an already-applied migration will not add `owner_user_id`.**
    - Why wrong: `CREATE TABLE IF NOT EXISTS` is a no-op if the table already exists. Any dev/test database that applied the earlier three-column `0008` keeps a `backups` table without `owner_user_id`; the new inserts/lists then fail with “no such column: owner_user_id”. The index has the same problem (`CREATE INDEX IF NOT EXISTS` leaves the old index).
    - Exact fix: if `0008` may already have run, add `0009_backups_owner.sql` with an `ALTER TABLE backups ADD COLUMN owner_user_id TEXT`, a backfill from `computers`, and the new index. If the migration has never run anywhere, keep `0008` but document that dev databases must be recreated. Update `docs/features/cloud-backup.md` deployment steps accordingly.

---

## Counts and other checks

These were checked and **did not** reveal a mismatch:

- Rust array lengths: `ACTIONS` 38/38, `Section::ALL` 5, group rounds 3/replies 10, bot handoffs 8, branches 50, roster views 20, saved replies 200, attention 100 keys/500 snoozes, calls 500, problem reports 20, backup 14, audit 500.
- No unknown client method names: 379 desktop, 226 iOS, 148 Android, 127 TUI call names all resolve to host source.
- No stubs/TODO/unimplemented markers in changed source.
- No duplicate `METHODS` registration introduced that creates a live conflict; the duplicates found are existing parent/submodule delegation (`artifactAudit`, `chartPresets`, etc.) and are reached intentionally.
- No unused Rust/TypeScript imports found by the static checks; the only import failures are the two Android files above.
- No introduced mojibake in `257a8fd8a..HEAD`; only the pre-existing desktop mojibake noted above.
- Non-exhaustive matches could not be proven without compiling; `cargo fmt --check` does not type-check.

---

## Proposals that still look partial

- **1 — Attention inbox:** functionally present, but desktop and Android lack the loading state required by the acceptance rule; Android also shows the empty sentence with errors.
- **6/7/8 — Team roles/tasks/handoffs:** TUI is read-only for role assignment, task creation/editing and handoffs (`host/src/tui/view/team.rs:1`), while the proposals say all four clients. More importantly, role enforcement itself is incomplete (P1 items 2–3).
- **11/13/15 — Routines planner/webhook replay/comparer:** main functionality exists, but edge cases and integration tests are explicitly still missing per `proposals-50-status.md:39-40`.
- **37 — Cloud backup:** host/client flows exist, but cloud deployment is manual and untested here; scheduled failures only go to the host log (`proposals-50-status.md:35-38`); no client exposes `deleteBackup` even though the host method exists.
- **38/40 — Account archive / require sign-in:** code paths look present (and the recent preview/retry fixes are in), but nothing was compiled or e2e-tested; phase 2/3 still depend on the cloud certificate key/release steps.
- **41 — Offline queue:** desktop/iPhone/Android keep the full queue; the terminal keeps only drafts and reading positions (`docs/features/cross-device.md`), so the “four clients” scope is not met.
- **44 — Notification rules:** desktop/iPhone/Android have the editor; the terminal has no rule editor (`docs/features/cross-device.md`), so it is partial.
- **45 — Push/Live Activities/widgets:** Android’s routines widget refreshes in the background and has no configuration gallery, as already documented; iOS/Android e2e was not run.
- **46 — Managed cloud subscription:** decision document only; no provisioning, billing or entitlement.
- **47 — Call transcripts:** summary/actions/notes/search exist, but per-turn artifact attribution and cost only appear if the agent reports them.
- **48 — Problem reports:** host/desktop/iPhone/Android exist; TUI sheet and mobile local-crash correlation are missing.
- **49 — Accessibility/localization:** real VoiceOver/TalkBack/Dynamic Type passes were not run, and many new strings are missing from every non-English catalog (item 17).
- **50 — SDK/API/webhooks:** signed webhooks and the JS SDK exist, but the SDK is private and the OpenAPI table does not cover all methods in its own enum (item 6).
## Correcciones aplicadas

- P0 roles: `ff916729f` (devolver el Result sin envolverlo).
- P0 TUI analytics: `68a494771` (cubrir Subscription, Report y Notifications).
- P1 permisos de panel/terminal/archivos: `5c80aa7ab`.
- P1 notificaciones Android de un solo uso: `868c11c8c`.
- Cloud backup: `7153182c1` (D1 antes que R2) y `fb910abb6` (0009 conserva filas sin dueño).
- iOS categoría paused: `406d410bc`.
- Pantallas TUI en analytics: `e6bbad427`.
- Test OpenAPI: `d34224da8`.
- Merges de cierre: `6baaac8f4` (multi-dispositivo), `ee540e111` (producto), `5ca9172ac` (managed cloud).
- Rutinas 11/13/15: `84f504fa8`.
- Estado final: `57204e5a1`.

Siguen pendientes: traducciones con `?` en varias lenguas, árabe parcial, captura de crashes
locales de móvil, adaptador/billing del proveedor cloud, CI del SDK y pruebas de entrega de webhooks.

