/**
 * The host's `/` command catalog (`slashCommands`) and its check before a draft is sent
 * (`resolveSlashCommand`), plus the prompt templates of a project (`promptTemplates`).
 *
 * The host names each command once with its arguments, so the desktop, iPhone, Android and the
 * terminal offer the same completion and refuse the same input before anything is sent.
 */

/** One argument of a command: what to type, and the values the host offers for it. */
export interface SlashArgument {
  name: string
  placeholder: string
  required: boolean
  values: string[]
}

/** A command the host knows: a built-in one (`kind: 'builtin'`) or a skill (`kind: 'skill'`). */
export interface HostSlashCommand {
  name: string
  title: string
  detail: string
  kind: 'builtin' | 'skill'
  args: SlashArgument[]
}

/** What `resolveSlashCommand` answers for a draft that starts with `/`. */
export interface ResolvedSlashCommand {
  /** The command's name, without the `/`. */
  command: string
  /** Who answered. */
  kind?: 'builtin' | 'skill'
  /** The name, to carry into the action. */
  argument: string
  /** What the agent reads for a skill (the "read this skill first" note and the task). */
  expanded?: string
  /** The template a `/template` named. */
  templateId?: string
}

/** One variable a prompt template declares. */
export interface PromptVariable {
  name: string
  description: string
  required: boolean
}

/** A saved prompt of a project. */
export interface PromptTemplate {
  id: string
  /** The workspace folder it belongs to. */
  project: string
  name: string
  description: string
  text: string
  variables: PromptVariable[]
  /** The variables its text names that it still needs (filled by the host or the person). */
  missing?: string[]
}

/** What a person fills when saving one. */
export interface PromptTemplateDraft {
  id?: string
  name: string
  text: string
  description?: string
  variables?: { name: string; description?: string; required?: boolean }[]
}

/** One earlier version of a message the user edited (`messageEdits`). */
export interface MessageVersion {
  version: number
  at: number
  chars: number
  current: boolean
}

/** `previewPromptTemplate`: the text as it would be sent, and whether it is ready. */
export interface PromptPreview {
  text: string
  filled: { name: string; value: string }[]
  missing: string[]
  valid: boolean
  variables: PromptVariable[]
}

/**
 * What a draft that starts with `/` names and what follows it, when the rest is a single bare word
 * (the only state in which the host checks the argument). Otherwise null: the message goes as typed.
 */
export function slashDraft(text: string): { name: string; argument: string | null } | null {
  const match = /^\/(\S+)(?:\s+(.*))?$/s.exec(text.trim())
  if (!match) return null
  return { name: match[1]!, argument: match[2] ?? null }
}

/**
 * What the argument completion offers for `partial`, as plain words: the values a command names
 * (its `on`/`off`, its project's templates), filtered by what is being typed.
 */
export function argumentSuggestions(command: HostSlashCommand | undefined, partial: string): string[] {
  if (!command) return []
  const values = command.args.flatMap((argument) => argument.values)
  const needle = partial.trim().toLowerCase()
  const unique = [...new Set(values)]
  return unique.filter((value) => !needle || value.toLowerCase().includes(needle))
}
