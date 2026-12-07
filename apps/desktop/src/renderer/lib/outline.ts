/** The conversation outline (`conversationOutline`): turns, their steps and where the time went. */

export interface OutlineTool {
  kind: string
  title: string
  status: string
}

export interface OutlineArtifact {
  id: string
  title: string
}

export type OutlineTurnStatus = 'done' | 'working' | 'queued' | 'error'

export interface OutlineTurn {
  turn: number
  title: string
  entryId: string | null
  lastEntryId: string | null
  startedAt: number
  endedAt: number
  durationMs: number
  status: OutlineTurnStatus
  userMessages: number
  agentReplies: number
  tools: OutlineTool[]
  artifacts: OutlineArtifact[]
  approvals: number
  pendingApprovals: number
  errors: string[]
}

export interface OutlineTotals {
  turns: number
  durationMs: number
  tools: number
  artifacts: number
  approvals: number
  errors: number
}

export interface Outline {
  turns: OutlineTurn[]
  totals: OutlineTotals
}

export const outlineIcon: Record<OutlineTurnStatus, string> = {
  done: 'checkmark.circle', working: 'circle.dotted', queued: 'clock', error: 'exclamationmark.triangle',
}

/** Whether `turn` holds `needle` (a case-insensitive match in its title, a tool, an artifact or an error). */
export function outlineMatches(turn: OutlineTurn, needle: string): boolean {
  const query = needle.trim().toLowerCase()
  if (!query) return true
  if (turn.title.toLowerCase().includes(query)) return true
  if (turn.tools.some((tool) => tool.kind.toLowerCase().includes(query) || tool.title.toLowerCase().includes(query))) return true
  if (turn.artifacts.some((artifact) => artifact.title.toLowerCase().includes(query))) return true
  return turn.errors.some((error) => error.toLowerCase().includes(query))
}

/** `1:05`, `12:03`, `1:02:03`: the time one turn or the whole conversation took. */
export function outlineDuration(ms: number): string {
  const seconds = Math.max(0, Math.floor(ms / 1000))
  const hours = Math.floor(seconds / 3600)
  const minutes = Math.floor((seconds % 3600) / 60)
  return hours > 0
    ? `${hours}:${String(minutes).padStart(2, '0')}:${String(seconds % 60).padStart(2, '0')}`
    : `${minutes}:${String(seconds % 60).padStart(2, '0')}`
}
