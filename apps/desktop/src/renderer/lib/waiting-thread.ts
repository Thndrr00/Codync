/**
 * A side thread that waits for the person (OpenBot 0.81.3, `triage-18405`). An agent whose thread
 * holds an unanswered approval or member question needs the person just as much as one whose main
 * chat does, but the bot's own status may still say "working". The roster reads the loaded entries
 * and opens that thread instead of the main chat.
 */
export interface ThreadWaitSource {
  id: string
  botId?: string
  threadId?: string | null
  kind: string
  createdAt: number
  data: {
    status?: string
    memberQuestion?: { status: string }
  }
}

export interface WaitingThread {
  threadId: string
  entry: ThreadWaitSource
}

const waitsForPerson = (entry: ThreadWaitSource): boolean =>
  (entry.kind === 'permission' && entry.data.status === 'pending') || entry.data.memberQuestion?.status === 'pending'

/**
 * The newest side thread with an unanswered question or approval, or null. Only entries the chat
 * already loaded count; a thread whose card has not arrived cannot ask the roster to open it.
 * `botId` narrows the search to one agent's entries.
 */
export function waiting_thread(entries: readonly ThreadWaitSource[], botId?: string): WaitingThread | null {
  let found: WaitingThread | null = null
  for (const entry of entries) {
    if (botId !== undefined && entry.botId !== undefined && entry.botId !== botId) continue
    if (!entry.threadId || !waitsForPerson(entry)) continue
    if (!found || entry.createdAt > found.entry.createdAt) found = { threadId: entry.threadId, entry }
  }
  return found
}
