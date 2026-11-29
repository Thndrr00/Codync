import type { Entry } from '../../shared/models.ts'

/**
 * The queued count is the messages actually waiting behind the turn (OpenBot 0.73.0). A message
 * already being sent is in flight, not queued, and must not be counted twice in the tray.
 */
export function queuedCount(entries: readonly Entry[]): number {
  return entries.filter((e) => e.kind === 'user' && e.data.status === 'queued').length
}
