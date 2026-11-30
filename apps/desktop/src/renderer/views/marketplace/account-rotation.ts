/**
 * The saved account choice stays selected while the host saves it (OpenBot triage-18351).
 *
 * OpenBot's "Use accounts" choice (Fill first / Spread) reverted because a decoded copy dropped the
 * saved strategy. Codync's account rotation is the same choice: `onRateLimit` is Fill first and
 * `roundRobin` is Spread. The desk shows the picked mode at once and only lets the newest save's
 * answer replace it, so an older answer or a parent refresh can never snap the choice back.
 */

export type RotationMode = 'manual' | 'roundRobin' | 'onRateLimit'

export interface RotationChoice {
  mode: RotationMode
  accountId: string | null
}

/** The choice as picked, shown before the host answers. */
export function chosenRotation<T extends RotationChoice>(current: T, mode: RotationMode, accountId: string | null): T {
  return { ...current, mode, accountId }
}

/** The host's saved policy replaces the shown choice only when it is the newest save. */
export function settledRotation<T extends RotationChoice>(chosen: T, saved: T | null, latest: boolean): T {
  return latest && saved ? saved : chosen
}
