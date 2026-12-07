/** The attention inbox's wire shapes (`attentionInbox`) and the choices its filters offer. */

export type AttentionKind = 'approval' | 'question' | 'failure' | 'routine' | 'review'
export type AttentionAction = 'approve' | 'reject' | 'snooze' | 'wake' | 'retry'

export interface AttentionItem {
  key: string
  kind: AttentionKind
  botId: string
  botName: string
  title: string
  detail: string
  since: number
  entryId?: string
  threadId?: string
  artifactId?: string
  snoozedUntil?: number
  actions: AttentionAction[]
}

export interface AttentionPage {
  items: AttentionItem[]
  counts: Partial<Record<AttentionKind, number>>
  /** Awake items before any filter: the roster's badge. */
  total: number
  snoozed: number
}

export interface AttentionFilter {
  kinds: AttentionKind[]
  botIds: string[]
  minAgeMs: number
  snoozed: boolean
}

export const noAttentionFilter: AttentionFilter = { kinds: [], botIds: [], minAgeMs: 0, snoozed: false }

export const attentionKinds: { id: AttentionKind; label: string; icon: string }[] = [
  { id: 'approval', label: 'Approvals', icon: 'checkmark.shield' },
  { id: 'question', label: 'Questions', icon: 'questionmark.bubble' },
  { id: 'failure', label: 'Failures', icon: 'exclamationmark.triangle' },
  { id: 'routine', label: 'Routines', icon: 'clock.arrow.circlepath' },
  { id: 'review', label: 'Reviews', icon: 'doc.text.magnifyingglass' },
]

export const attentionAges: { id: number; label: string }[] = [
  { id: 0, label: 'Any age' },
  { id: 3_600_000, label: 'Over 1 hour' },
  { id: 86_400_000, label: 'Over 1 day' },
]

export const attentionActionLabels: Record<AttentionAction, string> = {
  approve: 'Approve', reject: 'Reject', snooze: 'Snooze', wake: 'Wake', retry: 'Retry',
}

/** Snoozes end in an hour or at 9:00 the next morning. */
export function snoozeUntil(choice: 'hour' | 'tomorrow', now: Date): number {
  if (choice === 'hour') return now.getTime() + 3_600_000
  const next = new Date(now)
  next.setDate(next.getDate() + 1)
  next.setHours(9, 0, 0, 0)
  return next.getTime()
}

/** The `datetime-local` value for an hour from `now`, in this computer's wall time (`YYYY-MM-DDTHH:MM`). */
export function defaultSnoozeInput(now: Date): string {
  const next = new Date(now.getTime() + 3_600_000)
  const pad = (n: number) => String(n).padStart(2, '0')
  return `${next.getFullYear()}-${pad(next.getMonth() + 1)}-${pad(next.getDate())}T${pad(next.getHours())}:${pad(next.getMinutes())}`
}

/** The batch actions every selected item takes: an action shows only when each of them offers it. */
export function sharedActions(items: AttentionItem[], snoozedView: boolean): AttentionAction[] {
  if (!items.length) return []
  const offered = (item: AttentionItem): AttentionAction[] =>
    snoozedView ? ['wake'] : item.actions.filter((action) => action !== 'wake')
  return offered(items[0]).filter((action) => items.every((item) => offered(item).includes(action)))
}

/** A filter as the request body: empty parts are left out. */
export function filterBody(filter: AttentionFilter): Record<string, unknown> {
  return {
    ...(filter.kinds.length ? { kinds: filter.kinds } : {}),
    ...(filter.botIds.length ? { botIds: filter.botIds } : {}),
    ...(filter.minAgeMs > 0 ? { minAgeMs: filter.minAgeMs } : {}),
    ...(filter.snoozed ? { snoozed: true } : {}),
  }
}
