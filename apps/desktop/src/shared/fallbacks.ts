import { AUTO_MODE } from './approvals.ts'
import { OMNIROUTE_OFF, omnirouteSupports } from './models.ts'
import type { Bot, BotDraft, Fallback, Resting } from './models'

/** The host refuses more. */
export const MAX_FALLBACKS = 3

/** `agent`'s rest, while it lasts. A routed step rests apart from the account it takes over from. */
export const restOf = (bot: Bot, agent: string, now: number, via?: string | null): Resting | null =>
  bot.resting.find((r) => r.agent === agent && (r.via ?? null) === (via ?? null) && r.until > now) ?? null

/** "3:00 PM" today, "Tue 3:00 PM" another day. */
export function clockTime(ms: number, now: number): string {
  const at = new Date(ms)
  const time = at.toLocaleTimeString(undefined, { hour: 'numeric', minute: '2-digit' })
  return at.toDateString() === new Date(now).toDateString() ? time : `${at.toLocaleDateString(undefined, { weekday: 'short' })} ${time}`
}

/** A resting agent's second line: "Usage resets 3:00 PM", or "Resting until 3:00 PM". */
export const restLine = (rest: Resting, now: number) =>
  `${rest.reason === 'usageLimit' ? 'Usage resets' : 'Resting until'} ${clockTime(rest.until, now)}`

/** The Agent card's first line while the bot runs on a fallback; null on its own agent. */
export function stepBanner(bot: Bot, name: (agent: string) => string, now: number): string | null {
  if (!bot.agentStep) return null
  const via = bot.agentStep.via ?? null
  const label = (agent: string, routed: boolean) => (routed ? `OmniRoute (${name(agent)})` : name(agent))
  const [to, own] = [label(bot.agentStep.agent, via === 'omniroute'), name(bot.backend)]
  const rest = restOf(bot, bot.backend, now)
  return rest ? `Using ${to} until ${own} resets at ${clockTime(rest.until, now)}` : `Using ${to} while ${own} can't answer`
}

/** The list with the fallback at `index` moved `by` places (clamped to the ends). */
export function moveFallback(list: Fallback[], index: number, by: number): Fallback[] {
  const next = [...list]
  const [moved] = next.splice(index, 1)
  if (moved) next.splice(Math.max(0, Math.min(next.length, index + by)), 0, moved)
  return next
}

/** The bot on agent `backend`: a fallback on that agent goes (an agent is in the chain once, as the host keeps it). */
export const withBackend = (d: BotDraft, backend: string): BotDraft => d.backend === backend ? d : ({
  ...d, backend, model: null, modelOptions: {}, fallbacks: d.fallbacks?.filter((f) => f.backend !== backend),
  // A picked mode becomes the new agent's Auto mode (or, without one, asking).
  mode: d.mode ? AUTO_MODE : d.mode,
  // OmniRoute only routes some agents: changing to another one turns the route off rather than failing the save.
  omniroute: omnirouteSupports(backend) ? d.omniroute : OMNIROUTE_OFF,
})
