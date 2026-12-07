import type { NotificationDigestItem } from '@shared/sync'

/** The most lines a summary carries, as the host's `digest_summary` keeps. */
const MAX_LINES = 3
/** The most bots a title names before it says "your bots", as the host does. */
const MAX_BOTS = 3

/**
 * What a summary would say for these held alerts: the same title and lines the host
 * builds in `sync::notifications::digest_summary`, so the preview matches the push.
 */
export function digestPreviewLines(pending: NotificationDigestItem[]): { title: string; lines: string[] } {
  if (pending.length === 0) return { title: '', lines: [] }
  const bots: string[] = []
  for (const item of pending) {
    if (!bots.includes(item.botName)) bots.push(item.botName)
  }
  const named = bots.slice(0, MAX_BOTS)
  const count = pending.length
  const title = named.length === 1 ? `${named[0]} · ${count} ${count === 1 ? 'update' : 'updates'}` : `${count} ${count === 1 ? 'update' : 'updates'} from your bots`
  const lines = [...pending]
    .reverse()
    .slice(0, MAX_LINES)
    .map((item) => (item.body ? item.body : `${item.botName}: ${item.title}`))
  return { title, lines }
}

/** "1 alert" / "12 alerts", for the sheet's waits line. */
export function countLabel(count: number): string {
  return `${count} ${count === 1 ? 'alert' : 'alerts'}`
}
