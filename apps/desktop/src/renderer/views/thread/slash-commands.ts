// The composer's `/` commands, listed while the draft is just `/partial`: Fast mode runs here
// through the host's `updateBot` (a new session is in the bot's menu); a skill fills in `/<id> `, and the host turns that message into "read this skill first"
// (host/src/market/skills.rs `expand_command`); `/template` opens the project's prompt templates. A
// group lists its members' commands: Fast mode for all of them, and every skill one of them has.
// The host's own catalog (`slashCommands`, `host/src/chat/slash.rs`) names the arguments each takes,
// so the completion and the check before sending are the same on every client.
// docs/features/chat-commands.md, "Commands".
import { fastModeDetail, fastModeShown, fastModeState, groupFastMode, type FastModeState } from '../../../shared/fast-mode.ts'
import type { Bot } from '../../../shared/models.ts'
import type { HostSlashCommand } from '../../../shared/slash.ts'

export type SlashAction = { kind: 'fast' } | { kind: 'replies' } | { kind: 'template' } | { kind: 'skill'; id: string }

export interface SlashCommand {
  /** What follows the `/`. */
  name: string
  icon: string
  title: string
  detail: string
  warning: boolean
  action: SlashAction
}

/** The command name being typed after a leading `/`, before any space; otherwise null. */
export function slashQuery(draft: string): string | null {
  return /^\/\S*$/.test(draft) ? draft.slice(1) : null
}

/** The bot's built-in commands; a group's Fast mode is its members' (`groupFastMode`). */
function builtIn(bot: Bot, members: Bot[]): SlashCommand[] {
  const replies: SlashCommand = { name: 'replies', icon: 'text.bubble', title: 'Saved replies', detail: 'Insert or save text, prompts and code', warning: false, action: { kind: 'replies' } }
  const template: SlashCommand = { name: 'template', icon: 'text.justify.left', title: 'Prompt template', detail: 'Fill a saved prompt of this project', warning: false, action: { kind: 'template' } }
  const fast = bot.kind === 'group' ? groupFastMode(members) : ownFastMode(bot)
  return fast ? [replies, template, { name: 'fast', icon: 'bolt', title: 'Fast mode', detail: fast.detail, warning: fast.state === 'refused', action: { kind: 'fast' } }] : [replies, template]
}

/** A bot's own Fast mode, while it shows it. */
function ownFastMode(bot: Bot): { state: FastModeState; detail: string } | null {
  return fastModeShown(bot) ? { state: fastModeState(bot), detail: fastModeDetail(bot) } : null
}

/**
 * Built-in commands, then the bot's skills (ids in `bot.skills`; a group's `members` have them),
 * whose name or title holds `query`.
 */
export function slashCommands(bot: Bot | null, query: string, installedSkills: { id: string; name: string; description: string }[], members: Bot[] = []): SlashCommand[] {
  if (!bot) return []
  const enabled = bot.kind === 'group' ? members.flatMap((m) => m.skills) : bot.skills
  const skills = installedSkills
    .filter((s) => enabled.includes(s.id))
    .map((s): SlashCommand => ({ name: s.id, icon: 'book.pages', title: s.name, detail: s.description, warning: false, action: { kind: 'skill', id: s.id } }))
  const q = query.toLowerCase()
  return [...builtIn(bot, members), ...skills].filter((c) => c.name.includes(q) || c.title.toLowerCase().includes(q))
}

/** A draft that is just a built-in command (`/fast`): sending it runs the command. */
export function builtInCommand(bot: Bot | null, draft: string, members: Bot[] = []): SlashCommand | null {
  const name = slashQuery(draft.trim())
  return bot && name !== null ? (builtIn(bot, members).find((c) => c.name === name) ?? null) : null
}

/**
 * What Return does with `picked` highlighted: run it, except a skill whose name is already
 * typed out, which sends, and `/template`, which always opens the picker.
 */
export function returnRuns(picked: SlashCommand, draft: string): boolean {
  if (picked.action.kind === 'template') return false
  return picked.action.kind !== 'skill' || draft !== `/${picked.name}`
}

/**
 * The host's argument completion for a command being typed with room for an argument
 * (`/fast o`): the values it names, filtered by what follows the space. Empty while the draft is
 * still the bare command, or when the command takes no listed values.
 */
export function argumentCommands(catalog: HostSlashCommand[], draft: string): { command: HostSlashCommand; partial: string; values: string[] } | null {
  const match = /^\/(\S+)\s+(\S*)$/.exec(draft)
  if (!match) return null
  const command = catalog.find((c) => c.name === match[1])
  if (!command) return null
  const partial = match[2]!.toLowerCase()
  const values = [...new Set(command.args.flatMap((argument) => argument.values))].filter((value) => !partial || value.toLowerCase().includes(partial))
  return values.length ? { command, partial: match[2]!, values } : null
}
