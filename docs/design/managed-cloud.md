# Managed cloud subscription

Status: **host contract implemented, 2026-12-01; offer and provider still owner decisions.** The free app keeps
working on a computer the person runs, and every client now shows the plan, limits and hosted computer through the
host; see [Codync Cloud](../features/managed-cloud.md). Provisioning and billing still need the owner to pick the
offer and backend: no adapter creates a machine until then, and a fake "cloud computer" is worse than none.

## What the product promises

One Codync subscription gives a person a **computer that is always on**, hosted by Codync, without changing how the
host owns the logic. The iPhone and desktop apps pair with it exactly as they pair with a computer on a desk: same
QR/account pairing, same encrypted channel, same bots and routines. The app itself stays free and fully usable with
a computer the person runs; the subscription adds the hosted computer, not a feature gate.

The subscriber gets, per account:

| Part | Recommended first offer | Why |
| --- | --- | --- |
| Hosted computers | one, upgradeable | one is enough for the "works while my laptop is closed" promise |
| CPU / memory | 2 vCPU / 4 GB, burstable | host + one agent + a browser is the measured desk baseline |
| Disk | 40 GB SSD | workspace, agent caches and artifacts |
| Always on | yes, with sleep after 30 min idle and wake on a message | cost control without breaking push-driven work |
| Relay | Codync's relay, included | no relay setup for a subscriber |
| Limits | fair-use CPU hours and storage; visible in Usage | prevents a runaway routine from becoming a surprise bill |
| Backups | daily snapshot, 7 days | matches the OpenDesign backup expectation |
| Migration | export local bots/routines/memory and import on the hosted computer | avoids retyping a working setup |

## Backend decision

The first backend is Boat (owner, 2026-10-24). The host is a normal Codync host on a Linux image; the cloud only
provisions, starts and stops the machine, registers it to the account and hands the apps a pairing link. The cloud
never runs bots and never sees their conversations.

What the backend must provide, in the order the host needs it:

1. create a machine from an image with a first-boot token
2. start, stop, reboot and destroy it
3. a stable address and a health signal
4. a snapshot / restore / resize API
5. a signed webhook (or poll) for state changes and billing events

Memoh stays an option only if its per-bot model wins on cost; its role is not decided and nothing here assumes it.

## Entitlement and billing

- The **account** is the billing unit. Clerk identifies the person; the provider identifies the subscription.
- `entitlements` is a new D1 table, separate from sign-in: `{user_id, plan, status, hosted_computer_id, period_end,
  limits}`. The relay and the host read entitlement; they never grant access from payment state alone.
- Billing is a hosted checkout (provider link) plus a signed webhook that writes `entitlements`. No card data touches
  Codync. The free app has no in-app purchase for itself.
- A lapsed subscription stops the hosted computer after a grace period (recommended: 14 days read-only, then stop, keep
  the disk 30 days). The local app and any local computer keep working.
- Every state change is audited in the account log and shown in the app: `active`, `past_due`, `canceled`,
  `provisioning`, `failed`.

## Migration from local

Additive host methods, not a second export format:

- `accountExport` (local only) writes bots, routines, memory files and artifact metadata as one portable JSON bundle,
  with no credentials and no account keys. This is proposal 38's format; build it once.
- The hosted computer imports it through the same `importBots`/memory import paths it already has.
- The desktop app offers **Move this computer to Codync Cloud**: sign in, choose a plan, export, provision, import,
  pair the phone, then leave the local computer untouched until the person deletes it.
- A failed import leaves the hosted computer in `provisioning` with the bundle still available; retry is the only
  action. Nothing is deleted on the local side.

## App behavior

All four clients get the same read-only status surface (loopback first, phones through the host):

- **No subscription:** "Codync Cloud" row says the app works with this computer; a **See plans** link opens the web
  checkout. No error, no blocking dialog.
- **Provisioning:** the row shows the state and the last step; a spinner only while a request is in flight.
- **Active:** the hosted computer appears in the computer list like any other; Usage shows its limits and current
  period.
- **Past due / canceled:** a plain sentence, the date it stops, and **Manage billing**. Local computers stay listed
  and usable.
- **Failed:** the reason the provider gave (never a stack trace) and **Try again**.

The terminal UI gets the status and the management link; it does not provision (that needs a browser checkout).

## Tests and acceptance

- Cloud: entitlement transitions from signed billing events, a lapsed plan, and no plan at all; the relay refuses a
  hosted computer whose entitlement is not active.
- Host: `subscriptionStatus` is additive, offline returns `local-only`, and no existing method changes.
- Apps: every state above has a loading, empty, error and offline rendering; the computer list and pairing are
  unchanged without a plan.
- E2E: create a machine on the provider's dev account, pair an iPhone and the desktop app, run a bot, stop and start
  the machine, cancel the plan and confirm the local app still works with a local computer.

## Open decisions for the owner

1. **Price and included limits** (CPU hours, disk, hosted computers).
2. **Backend contract**: Boat only, or a second provider behind the same interface.
3. **Data region** and whether a subscriber can choose it.
4. **Grace period** and how long a stopped machine's disk is kept.
5. **Who runs support** for a hosted computer (Codync, or the provider's console).
