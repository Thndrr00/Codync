export type SubscriptionPlan = 'local' | 'managed'
export type SubscriptionState = 'localOnly' | 'provisioning' | 'active' | 'pastDue' | 'canceled' | 'failed'
export type SubscriptionMachineState = 'provisioning' | 'running' | 'stopped' | 'failed'

/** The adapter that creates and manages the hosted machine, when one is configured. */
export interface SubscriptionProvider {
  name: string
  label: string
  available: boolean
  notice: string
}

export interface SubscriptionMachine {
  id: string
  name: string
  state: SubscriptionMachineState
  provider: string
  address: string | null
  region: string | null
  createdAt: number | null
}

/** What the plan includes; `0` means not included or not reported, never unlimited. */
export interface SubscriptionLimits {
  hostedComputers: number
  vcpus: number
  memoryGb: number
  diskGb: number
  cpuHoursPerMonth: number
  storageGb: number
  backupDays: number
  graceDays: number
  keepStoppedDays: number
}

export interface SubscriptionUsage {
  cpuHours: number
  storageGb: number
  hostedComputers: number
  periodStart: number | null
  periodEnd: number | null
}

export interface SubscriptionActions {
  canRetry: boolean
  canPrepareMigration: boolean
  canChoosePlan: boolean
  canManageBilling: boolean
}

export interface SubscriptionMigration {
  state: 'none' | 'ready'
  exportedAt: number | null
  bundleBytes: number
  bots: number
  routines: number
  memoryNotes: number
  artifacts: number
}

export interface SubscriptionActivity {
  at: number
  action: string
}

export interface SubscriptionStatus {
  plan: SubscriptionPlan
  status: SubscriptionState
  provider: SubscriptionProvider
  hostedComputer: SubscriptionMachine | null
  limits: SubscriptionLimits
  usage: SubscriptionUsage | null
  periodEnd: number | null
  graceEndsAt: number | null
  keepStoppedUntil: number | null
  plansUrl: string | null
  manageUrl: string | null
  actions: SubscriptionActions
  migration: SubscriptionMigration
  notice: string
  nextStep: string
  activity: SubscriptionActivity[]
  localNotice: string
  billingNotice: string
  limitsNotice: string
  warning: string | null
}

/** One line of the plan's allowance: what it includes and what this period used, when the provider reports it. */
export interface SubscriptionRow {
  label: string
  value: string
  over: boolean
}

const count = (value: number) => value.toLocaleString('en-US', { maximumFractionDigits: 1 })

/**
 * The rows a managed plan shows. A free plan has no hosted allowance, so it has none; zero limits are
 * left out rather than shown as "0 of 0".
 */
export function subscriptionRows(status: SubscriptionStatus): SubscriptionRow[] {
  if (status.plan !== 'managed') return []
  const { limits, usage } = status
  const rows: SubscriptionRow[] = []
  if (limits.hostedComputers > 0) {
    const used = usage?.hostedComputers ?? (status.hostedComputer ? 1 : 0)
    rows.push({ label: 'Hosted computers', value: `${count(used)} of ${count(limits.hostedComputers)}`, over: used > limits.hostedComputers })
  }
  if (limits.cpuHoursPerMonth > 0 || (usage?.cpuHours ?? 0) > 0) {
    const used = usage?.cpuHours ?? 0
    rows.push({
      label: 'CPU this month',
      value: limits.cpuHoursPerMonth > 0 ? `${count(used)} of ${count(limits.cpuHoursPerMonth)} hours` : `${count(used)} hours`,
      over: limits.cpuHoursPerMonth > 0 && used > limits.cpuHoursPerMonth,
    })
  }
  if (limits.storageGb > 0 || (usage?.storageGb ?? 0) > 0) {
    const used = usage?.storageGb ?? 0
    rows.push({
      label: 'Storage',
      value: limits.storageGb > 0 ? `${count(used)} of ${count(limits.storageGb)} GB` : `${count(used)} GB`,
      over: limits.storageGb > 0 && used > limits.storageGb,
    })
  }
  const machine = [limits.vcpus > 0 ? `${count(limits.vcpus)} vCPU` : '', limits.memoryGb > 0 ? `${count(limits.memoryGb)} GB RAM` : '', limits.diskGb > 0 ? `${count(limits.diskGb)} GB disk` : '']
    .filter(Boolean)
    .join(' · ')
  if (machine) rows.push({ label: 'Included computer', value: machine, over: false })
  if (limits.backupDays > 0) rows.push({ label: 'Daily backups', value: `${count(limits.backupDays)} days`, over: false })
  return rows
}
