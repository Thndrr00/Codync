/**
 * OpenBot t3-usage-lines-hover-toggles: the even-spend mark on a usage bar is hidden by default.
 * Each provider has an eye button; the choice is kept on this computer, per provider. Pure so the
 * default, the toggle and an unreadable saved value are one tested rule.
 */
export type PaceChoices = Record<string, boolean>

/** A provider's pace line shows only after its eye button was turned on. */
export function paceShown(choices: PaceChoices | null | undefined, provider: string): boolean {
  return choices?.[provider] === true
}

/** Turns one provider's pace line on or off, leaving every other provider as it was. */
export function togglePace(choices: PaceChoices | null | undefined, provider: string): PaceChoices {
  const next: PaceChoices = { ...(choices ?? {}) }
  if (paceShown(next, provider)) delete next[provider]
  else next[provider] = true
  return next
}
