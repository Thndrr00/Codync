/**
 * A custom MCP server that no bot on this computer has on (OpenBot triage-17427).
 *
 * OpenBot keeps a server-level switch, so a disabled custom server is still installed. Codync turns
 * an installed connector on for every existing bot instead; a server with no bot using it is the
 * same state, and it stays in the installed library rather than disappearing. Turning it on means
 * adding it to every bot, which is what installing it did.
 */

import type { InstalledConnector } from './market-models'

export const OFF_TAG = 'Off'
export const DISABLED_LABEL = 'Disabled'

/** A server the person described themselves: no registry entry, marketplace app or Composio app. */
export function isCustomServer(c: InstalledConnector): boolean {
  return c.kind !== 'composio' && !c.registryName && !c.catalog
}

/** Whether a custom server is off for every bot on the computer. */
export function customServerOff(c: InstalledConnector, bots: readonly { connectors: readonly string[] }[]): boolean {
  return isCustomServer(c) && !bots.some((bot) => bot.connectors.includes(c.id))
}
