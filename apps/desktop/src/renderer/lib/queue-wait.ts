/**
 * A queued message behind a message that was not sent (OpenBot 0.81.3, `triage-17727`). These
 * rows are the person's own messages, oldest first; when a failed one comes before a queued one,
 * the queue says what it waits for. Retrying or dismissing the failed row is the only thing that
 * lets the rest move.
 */
export interface QueueEntry {
  id: string
  kind: string
  threadId?: string | null
  data: { status?: string }
}

/** The failed message the first queued message in `threadId` waits behind, or null. */
export function queue_held_by<T extends QueueEntry>(entries: readonly T[], threadId: string | null): T | null {
  let failed: T | null = null
  for (const entry of entries) {
    if ((entry.threadId ?? null) !== threadId || entry.kind !== 'user') continue
    if (entry.data.status === 'failed') failed = entry
    else if (entry.data.status === 'queued' && failed) return failed
    else if (entry.data.status === 'sent') failed = null
  }
  return null
}
