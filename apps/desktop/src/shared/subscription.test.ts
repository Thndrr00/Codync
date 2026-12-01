import assert from 'node:assert/strict'
import { test } from 'node:test'
import { subscriptionRows, type SubscriptionStatus } from './subscription.ts'

const local: SubscriptionStatus = {
  plan: 'local',
  status: 'localOnly',
  provider: { name: 'local', label: 'This computer', available: false, notice: 'No provider.' },
  hostedComputer: null,
  limits: { hostedComputers: 0, vcpus: 0, memoryGb: 0, diskGb: 0, cpuHoursPerMonth: 0, storageGb: 0, backupDays: 0, graceDays: 0, keepStoppedDays: 0 },
  usage: null,
  periodEnd: null,
  graceEndsAt: null,
  keepStoppedUntil: null,
  plansUrl: null,
  manageUrl: null,
  actions: { canRetry: false, canPrepareMigration: true, canChoosePlan: false, canManageBilling: false },
  migration: { state: 'none', exportedAt: null, bundleBytes: 0, bots: 0, routines: 0, memoryNotes: 0, artifacts: 0 },
  notice: 'This computer works on its own.',
  nextStep: 'Nothing to set up.',
  activity: [],
  localNotice: 'This computer keeps working.',
  billingNotice: 'The app is free.',
  limitsNotice: 'No hosted allowance.',
  warning: null,
}

const managed = (overrides: Partial<SubscriptionStatus> = {}): SubscriptionStatus => ({
  ...local,
  plan: 'managed',
  status: 'active',
  provider: { name: 'fake', label: 'fake', available: true, notice: 'Ready.' },
  hostedComputer: { id: 'm1', name: 'Desk', state: 'running', provider: 'fake', address: null, region: null, createdAt: 1 },
  limits: { hostedComputers: 1, vcpus: 2, memoryGb: 4, diskGb: 40, cpuHoursPerMonth: 0, storageGb: 0, backupDays: 7, graceDays: 14, keepStoppedDays: 30 },
  ...overrides,
})

test('a free plan has no hosted allowance rows', () => {
  assert.deepEqual(subscriptionRows(local), [])
})

test('a managed plan shows what it includes and what the period used', () => {
  const rows = subscriptionRows(managed({ usage: { cpuHours: 12, storageGb: 8, hostedComputers: 1, periodStart: 1, periodEnd: 2 } }))
  assert.deepEqual(rows.map((row) => row.label), ['Hosted computers', 'CPU this month', 'Storage', 'Included computer', 'Daily backups'])
  assert.equal(rows[0].value, '1 of 1')
  assert.equal(rows[1].value, '12 hours', 'a plan that publishes no CPU cap still shows the measured hours')
  assert.equal(rows[2].value, '8 GB')
  assert.equal(rows[3].value, '2 vCPU · 4 GB RAM · 40 GB disk')
  assert.equal(rows[4].value, '7 days')
})

test('a reported use above the limit is marked, never hidden', () => {
  const rows = subscriptionRows(
    managed({
      limits: { ...managed().limits, cpuHoursPerMonth: 10, storageGb: 5 },
      usage: { cpuHours: 12.5, storageGb: 6, hostedComputers: 1, periodStart: 1, periodEnd: 2 },
    }),
  )
  assert.deepEqual(rows.find((row) => row.label === 'CPU this month'), { label: 'CPU this month', value: '12.5 of 10 hours', over: true })
  assert.equal(rows.find((row) => row.label === 'Storage')?.over, true)
})

test('zero limits are left out instead of reading as 0 of 0', () => {
  const rows = subscriptionRows(
    managed({
      limits: { ...managed().limits, hostedComputers: 0, vcpus: 0, memoryGb: 0, diskGb: 0, backupDays: 0 },
    }),
  )
  assert.deepEqual(rows, [])
})
