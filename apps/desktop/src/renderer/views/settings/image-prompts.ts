// The image prompt catalog (`designPrompts`): attribution-free briefs a person starts from. A
// prompt is only ever text, sent to a bot's `generate_image`; the client copies it.

import { isBelow } from '@shared/compat'

/** One brief a person can start from. */
export interface DesignPrompt {
  id: string
  name: string
  /** One of `categories`. */
  category: string
  /** The shape to ask the image model for, as `width:height`. */
  aspect: string
  /** The brief itself; `[subject]` is the part the person replaces. */
  prompt: string
}

export interface DesignPromptCatalog {
  prompts: DesignPrompt[]
  categories: string[]
}

/** The first host with `designPrompts`; an older one has no method, so Settings leaves it out. */
export const PROMPTS_HOST = '2.39.0'

export const hasDesignPrompts = (hostVersion: string | undefined) => !!hostVersion && !isBelow(hostVersion, PROMPTS_HOST)

const CATEGORY_LABELS: Record<string, string> = {
  editorial: 'Editorial',
  cinematic: 'Cinematic',
  product: 'Product',
  portrait: 'Portrait',
  infographic: 'Infographic',
  '3d': '3D',
}

/** A category's name; one this app doesn't know shows as it came. */
export const promptCategoryLabel = (category: string) =>
  CATEGORY_LABELS[category] ?? category.slice(0, 1).toUpperCase() + category.slice(1)
