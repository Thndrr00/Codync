/**
 * The chat's row order and its working row (OpenBot 0.81.2, `t3-stuck-thinking-replies`). A host
 * can send a reply whose sequence is lower than a row the chat already appended; the reply belongs
 * under the message it answers, not at the end. And once the turn's final reply is on screen, the
 * "Thinking" row has nothing left to say and must go, even if the bot's status lags one event.
 */

interface Sequenced {
  seq: number
  createdAt?: number
}

/**
 * Chat entries in the host's own order: by sequence, then time, then the order they arrived. A
 * local row (sequence 0, still being sent) keeps its place at the end until the host replaces it.
 */
export function chat_order<T extends Sequenced>(entries: readonly T[]): T[] {
  const last = entries.length
  return entries
    .map((entry, index) => ({
      entry,
      index,
      key: entry.seq > 0 && entry.seq < Number.MAX_SAFE_INTEGER
        ? entry.seq
        : Number.MAX_SAFE_INTEGER - last + index,
    }))
    .sort((a, b) => a.key - b.key || (a.entry.createdAt ?? 0) - (b.entry.createdAt ?? 0) || a.index - b.index)
    .map(({ entry }) => entry)
}

export interface LastChatRow {
  kind: string
  final?: boolean
  createdAt?: number
}

/**
 * Whether the working row still belongs under the chat. A final agent reply that arrived during
 * this turn is the answer: the dots and activity line are removed at once. A final reply from an
 * earlier turn (the bot started again with no new answer yet) leaves the row in place.
 */
export function working_row_visible(working: boolean, last: LastChatRow | null | undefined, startedAt?: number | null): boolean {
  if (!working || !last) return working
  if (last.kind !== 'agent' || last.final !== true) return true
  // No start time means the turn's age is unknown: keep the row rather than hide a working bot.
  if (!startedAt) return true
  return (last.createdAt ?? 0) < startedAt
}
