// Render templates (host/src/design/templates.rs): the shapes a bot starts from when it makes
// something visual. A template only changes the message a chat starts with.

/** One template the computer offers (`designTemplates`). */
export interface DesignTemplate {
  id: string
  name: string
  /** `page`, `deck`, `email` or `video`: how the result renders. */
  mode: string
  /** `design`, `marketing`, `operation`, `engineering`, `product`, `finance`, `hr`, `sale` or `personal`. */
  scenario: string
  /** What the bot makes from it, in one sentence. */
  description: string
  /** The sections the bot should produce, in order. */
  outline: string[]
  /** Video only: the frame it is shot for (`16:9`, `9:16`, `1:1`). */
  aspect?: string
  /** Video only: how long the clip runs, in seconds. */
  duration?: { min: number; max: number }
  /** A small JSON shape the bot fills with the user's facts; an older host leaves it out. */
  sample?: unknown
}

/** The first host with `designTemplates`; an older one has no method, so Extensions leaves Templates out. */
export const TEMPLATES_HOST = '2.39.0'

/** The scenarios the host groups by, in its order. */
export const TEMPLATE_SCENARIOS = ['design', 'marketing', 'operation', 'engineering', 'product', 'finance', 'hr', 'sale', 'personal'] as const

const SCENARIO_LABELS: Record<string, string> = {
  design: 'Design',
  marketing: 'Marketing',
  operation: 'Operations',
  engineering: 'Engineering',
  product: 'Product',
  finance: 'Finance',
  hr: 'HR',
  sale: 'Sales',
  personal: 'Personal',
}

const MODE_LABELS: Record<string, string> = { page: 'Page', deck: 'Deck', email: 'Email', video: 'Video' }

/** A scenario's name; one this app doesn't know shows as it came. */
export const scenarioLabel = (scenario: string) =>
  SCENARIO_LABELS[scenario] ?? scenario.slice(0, 1).toUpperCase() + scenario.slice(1)

/** How a template renders: a page, a deck or an email. */
export const modeLabel = (mode: string) => MODE_LABELS[mode] ?? mode

/** A template's first message: what to use it for, by name and id, with the sample it fills. */
export function templatePrompt(template: DesignTemplate): string {
  const sentence = template.description.trim()
  const end = /[.!?]$/.test(sentence) ? '' : '.'
  const asked = `Use the ${template.name} template (${template.id}) and make ${sentence}${end}`
  if (template.sample === undefined) return asked
  return `${asked} Fill this sample with the user's real facts, keeping its shape, and replace every placeholder:\n${JSON.stringify(template.sample, null, 2)}`
}

/** The draft once a template goes into it: after what was typed, with nothing lost. */
export function withTemplateDraft(existing: string, prompt: string): string {
  return existing.trim() ? `${existing.trimEnd()}\n\n${prompt}` : prompt
}
