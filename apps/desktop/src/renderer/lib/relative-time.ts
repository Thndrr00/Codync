/**
 * How long ago a check ran, as a code the caller translates: the absolute time is there to compare
 * across machines, and this is what a person actually asks ("did it run today?").
 */

export type Ago = { unit: 'now' } | { unit: 'minute' | 'hour' | 'day'; count: number }

const MINUTE = 60_000
const HOUR = 60 * MINUTE
const DAY = 24 * HOUR

/** Null when there is no time to show. Never negative: a clock ahead of ours reads "now". */
export function ago(at: number | null | undefined, now: number = Date.now()): Ago | null {
  if (!at) return null
  const elapsed = Math.max(0, now - at)
  if (elapsed < MINUTE) return { unit: 'now' }
  if (elapsed < HOUR) return { unit: 'minute', count: Math.floor(elapsed / MINUTE) }
  if (elapsed < DAY) return { unit: 'hour', count: Math.floor(elapsed / HOUR) }
  return { unit: 'day', count: Math.floor(elapsed / DAY) }
}
