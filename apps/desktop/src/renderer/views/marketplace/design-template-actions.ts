import { isGroup, type Bot } from '@shared/models'
import { isBelow } from '@shared/compat'
import type { HostClient } from '../../client/host-client'
import type { BotStore } from '../../store/bot-store'
import { TEMPLATES_HOST, templatePrompt, withTemplateDraft, type DesignTemplate } from './design-templates'

// Where templates come from and where a template's message goes.

/** Whether this computer can offer templates. */
export const hasDesignTemplates = (hostVersion: string | undefined) => !!hostVersion && !isBelow(hostVersion, TEMPLATES_HOST)

/** The catalog, or none from a host that doesn't answer. */
export async function designTemplates(client: HostClient): Promise<DesignTemplate[]> {
  const answer = await client.call<{ templates?: DesignTemplate[] }>('designTemplates', {})
  return answer.templates ?? []
}

/** The bot a template's message goes to: the open one on this computer, else its first chat. */
export function templateBot(store: BotStore, open: { computerId: string; botId: string } | null): Bot | null {
  const chosen = open && open.computerId === store.computer.id ? store.bots.get(open.botId) : undefined
  if (chosen) return chosen
  return store.roster.find((b) => !isGroup(b) && b.backend !== 'external') ?? store.roster[0] ?? null
}

/**
 * Starts a chat from a template: its message goes into that bot's draft, after anything already
 * there. The bot's id comes back so the caller can open its chat; null with no bot to start one.
 */
export function startFromTemplate(store: BotStore, open: { computerId: string; botId: string } | null, template: DesignTemplate): string | null {
  const bot = templateBot(store, open)
  if (!bot) return null
  const draft = store.composerDrafts.get(bot.id) ?? ''
  store.composerDrafts.set(bot.id, withTemplateDraft(draft, templatePrompt(template)))
  return bot.id
}
