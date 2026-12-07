# Codync Cloud

Proposal 46. The host owns the account's plan, its hosted computer, the limits and the way off a
local computer; desktop (macOS, Linux, Windows), iPhone, Android and the terminal UI read the same
status. The app is free and every bot, routine and approval works without a subscription: the free
default is a **local** plan with no hosted allowance, and no other host method consults this state.

## Status

`subscriptionStatus {}` answers one document for one computer:

| Field | Meaning |
| --- | --- |
| `plan` | `local` (the computer the person runs) or `managed`. |
| `status` | `localOnly`, `provisioning`, `active`, `pastDue`, `canceled` or `failed`. |
| `provider` | The adapter's `name`, `label`, whether it is `available`, and its one-sentence `notice`. |
| `hostedComputer` | `{id, name, state, provider, address, region, createdAt}` or `null`; `state` is `provisioning`, `running`, `stopped` or `failed`. |
| `limits` | Hosted computers, vCPU, memory, disk, fair-use CPU hours and storage, backup days, grace days and keep-stopped days. `0` means not included or not reported, never unlimited. |
| `usage` | The provider's period: CPU hours, storage, hosted computers and the period's start and end. |
| `periodEnd`, `graceEndsAt`, `keepStoppedUntil` | Milliseconds; when the paid period ends, when the read-only grace ends and when a stopped computer's disk is deleted. |
| `plansUrl`, `manageUrl` | The owner-configured pages; `null` until configured, so no dead link is shown. |
| `actions` | `canRetry`, `canPrepareMigration`, `canChoosePlan`, `canManageBilling`; the host refuses a call the same way. |
| `migration` | `{state, exportedAt, bundleBytes, bots, routines, memoryNotes, artifacts}` for the last prepared setup bundle. |
| `notice`, `nextStep` | The one sentence and next action every app shows. |
| `activity` | The newest 20 plan changes, newest first. |
| `localNotice`, `billingNotice`, `limitsNotice` | Fixed copy beside every state. |
| `warning` | Set when the saved plan couldn't be read; the computer falls back to the free plan rather than breaking. |

A plan whose period and grace have passed reads as `canceled` even before the background sweep has
told the provider. The sweep runs every 10 minutes: it stops the machine after the grace period and
deletes it after the keep window, once a provider adapter is configured. With the local adapter it
does nothing.

## Actions and errors

- `retrySubscriptionProvisioning {}` asks the configured adapter to report a machine it already
  recorded, or to create one when the plan has none. It is refused with `This computer has no
  Codync Cloud plan to set up.` on the free plan and with `Your cloud computer isn't waiting to be
  set up.` in another state. A provider failure is stored as the `failed` state's reason and shown
  in place; a failure the adapter marks non-retryable hides **Try again**.
- `prepareSubscriptionMigration {}` builds the same portable file as `exportAccount`, counts it and
  records that a setup bundle is ready. Only this computer (desktop or terminal) may prepare it; a
  paired phone gets `Forbidden`. The file is never kept by the host: the desktop saves it with the
  account-archive dialogs.
- Billing and provisioning credentials are configuration, never host state. **See plans** opens
  `CODYNC_CLOUD_PLANS_URL` (or kv `subscription.plansUrl`); **Manage billing** opens
  `CODYNC_CLOUD_BILLING_URL` (or `subscription.billingUrl`). Both must be HTTPS, or HTTP only on
  this computer. No link is shown when neither is set.

## Provisioning and entitlements

`subscription/provisioner.rs` is the provider-agnostic seam:

- `Provisioner` has `provision`, `describe`, `stop` and `destroy`, all returning a `Machine` or one
  `ProvisionError` whose message every app shows (no provider payloads or stack traces).
- The only adapter in this build is **local**: the free computer a person runs. It never creates,
  stops or deletes a machine, and says so instead of pretending. An unknown provider name is
  refused with its name, so a stale plan explains itself.
- A chosen provider adds an adapter and selects it by name. `CODYNC_CLOUD_PROVIDER` is the fallback
  when an entitlement doesn't name one.

The cloud can keep entitlements in D1 and include `entitlement` in its existing
`GET /v1/host/state` answer. The host applies it with `subscription::apply`: it must name both
`plan` and `status`, is normalized into the model and is used only for this status surface, never
for relay or device access. A partial or malformed document is logged and ignored so a paid plan is
never silently downgraded. No cloud migration or endpoint is included here because the billing
provider and backend are still owner decisions.

## Migration from a local computer

1. On the computer, **Prepare my setup** records the bundle and its counts; **Export setup file**
   answers the same JSON as `exportAccount` (bots and their settings, routines, memory, artifact
   metadata; no credentials, folders, conversations or artifact contents).
2. Once the owner's provider can create a machine and the hosted computer is paired, import the
   file there with the existing `previewAccountImport` / `importAccount` path. Imported routines
   start off, and the preview shows conflicts before anything is written.
3. Nothing is deleted on the local computer. This host records only that its bundle is ready; the
   hosted computer reports its own import through the account-archive path.

## Clients

- Desktop: **Settings → Computers → Codync Cloud** (`SubscriptionSection.tsx`) with the state,
  hosted computer, limits, dates, activity, plan and billing links, retry, and the setup bundle.
- iPhone / Android: **Manage computers → Codync Cloud** on the computer's card
  (`SubscriptionView.swift`, `SubscriptionSheet.kt`); read-only plus **See plans**, **Manage
  billing** and **Try again**.
- Terminal UI: `^k` → **Codync Cloud** shows the same status and links. When the host allows it, `p` retries
  provisioning and `m` prepares the setup bundle, each after a confirmation; the terminal records the bundle but
  never writes the export file (the desktop saves it with the account-archive dialogs).
- Every client has loading, error with retry, no-subscription, provisioning, active, past-due,
  canceled and failed renderings. Nothing on the computer list or pairing changes without a plan.

Older hosts answer "unknown method"; clients show the error with a retry. Additive: no
`minApp`/`minHost` change.

## What the owner still chooses and wires

1. **Offer**: price, included vCPUs/memory/disk, fair-use CPU hours and storage, backup days,
   grace period and kept-disk days. The recommended first offer is one 2 vCPU / 4 GB / 40 GB
   computer, 14 days read-only and 30 days kept disk; the values live in the entitlement the cloud
   writes.
2. **Backend**: Boat today's direction, or a second provider behind the same interface. Implement
   `Provisioner` for it, add it to `adapter`, and set `CODYNC_CLOUD_PROVIDER` or the plan's
   `provider`.
3. **Billing**: a hosted checkout and signed webhook that writes the D1 entitlement row; map the
   provider's states to `provisioning`, `active`, `pastDue`, `canceled` and `failed`. No card data
   touches Codync.
4. **Pages**: set `CODYNC_CLOUD_PLANS_URL` and `CODYNC_CLOUD_BILLING_URL` for the app that launches
   the host (or the matching kv keys), and add the public plan page.
5. **Cloud**: apply the D1 migration, deploy by hand and include `entitlement` in
   `/v1/host/state`; test on dev before main ([deployment](../guides/environments-and-deployment.md#releasing-cloud-changes)).
6. **Support and region**: who handles a hosted computer and where its data lives. Store the region
   on the machine's `region`.

Tests: host `subscription::tests` (free default, normalization, grace and lapse, provisioning with a
fake adapter, migration counts, links, JSON names), `remote::cloud` (a cloud entitlement applies, a
partial one is ignored), desktop `subscription.test.ts`, iPhone `SubscriptionTests`, Android
`SubscriptionTest`. The terminal's two actions and their confirmations are covered by
`host/src/tui/manage/subscription.rs` and `host/src/tui/app/team_tests.rs`.
