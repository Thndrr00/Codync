/**
 * Brand kits as the host reads and writes them (`brandKits`, `brandKit`): logos, fonts, colors
 * and rules in one place, with `tokens.css` and `DESIGN.md` generated from the same values.
 * A kit's id is also the design system id bots follow, so `designSystems` lists it like any other.
 */

export interface BrandKitLogo {
  kind: string
  url: string
}

export interface BrandKitFont {
  family: string
  /** `heading` or `body`. */
  role: string
  /** Whether this computer has the family; only the host can know. */
  available?: boolean
  fallback?: string
}

export interface BrandKitBot {
  id: string
  name: string
  /** `bot`, or `group` for a group chat that follows the kit. */
  kind?: string
}

export interface BrandKitSwatch {
  background: string
  surface: string
  text: string
  accent: string
}

/** A token edit over the kit's base system. */
export interface BrandKitPatch {
  colors?: Record<string, string>
  typeScale?: Record<string, string>
  shape?: Record<string, string>
}

export interface BrandKit {
  id: string
  name: string
  description: string
  sourceUrl?: string | null
  /** The design system the kit starts from. */
  base: string
  /** The kit's own token edits; fonts fill the heading and body families. */
  overrides?: BrandKitPatch
  dark?: BrandKitPatch
  rules: string[]
  logos: BrandKitLogo[]
  fonts: BrandKitFont[]
  /** The bots and groups that follow it. */
  bots: BrandKitBot[]
  /** Equal to `id`; the design system bots follow. */
  systemId: string
  createdAt: number
  updatedAt: number
  swatch: BrandKitSwatch
  licenseWarning?: string
}

/** The resolved tokens a kit reads, by group. */
export interface BrandKitTokenGroups {
  colors: Record<string, string>
  type: Record<string, string>
  shape: Record<string, string>
  layout: Record<string, string>
}

/** `brandKit {id}`: the kit, what it resolves to and both generated documents. */
export interface BrandKitDetail {
  kit: BrandKit
  tokens: BrandKitTokenGroups
  baseTokens: BrandKitTokenGroups
  css: string
  designMd: string
  filenames?: { tokens?: string; design?: string }
  licenseWarning?: string
}

/** `extractBrandAssets {url}`: the marks and families a public page advertises. */
export interface BrandKitSiteAssets {
  url: string
  host: string
  logos: BrandKitLogo[]
  fonts: BrandKitFont[]
  licenseWarning?: string
}

/** `brandKits`: every kit, most useful to show as a row. */
export function brandKitsOf(raw: unknown): BrandKit[] {
  const list = isRecord(raw) && Array.isArray(raw.kits) ? raw.kits : []
  return list.flatMap((item) => {
    const kit = brandKitOf(item)
    return kit ? [kit] : []
  })
}

/** One kit from a `brandKits` row or `brandKit`'s `kit` key; an older host's row is left out. */
export function brandKitOf(raw: unknown): BrandKit | null {
  if (!isRecord(raw)) return null
  const id = text(raw.id)
  if (!id) return null
  const swatch = isRecord(raw.swatch) ? raw.swatch : {}
  return {
    id,
    name: text(raw.name) || id,
    description: text(raw.description),
    sourceUrl: text(raw.sourceUrl) || null,
    base: text(raw.base) || 'neutral',
    overrides: patchOf(raw.overrides),
    dark: patchOf(raw.dark),
    rules: stringsOf(raw.rules),
    logos: logosOf(raw.logos),
    fonts: fontsOf(raw.fonts),
    bots: botsOf(raw.bots),
    systemId: text(raw.systemId) || id,
    createdAt: number(raw.createdAt),
    updatedAt: number(raw.updatedAt),
    swatch: {
      background: text(swatch.background) || '#ffffff',
      surface: text(swatch.surface) || '#f4f4f4',
      text: text(swatch.text) || '#141414',
      accent: text(swatch.accent) || '#000000',
    },
    licenseWarning: text(raw.licenseWarning) || undefined,
  }
}

/** `brandKit`'s answer, with its tokens and documents; null from an older host. */
export function brandKitDetailOf(raw: unknown): BrandKitDetail | null {
  if (!isRecord(raw)) return null
  const kit = brandKitOf(raw.kit)
  if (!kit) return null
  return {
    kit,
    tokens: tokenGroupsOf(raw.tokens),
    baseTokens: tokenGroupsOf(raw.baseTokens),
    css: text(raw.css),
    designMd: text(raw.designMd),
    filenames: isRecord(raw.filenames)
      ? { tokens: text(raw.filenames.tokens) || undefined, design: text(raw.filenames.design) || undefined }
      : undefined,
    licenseWarning: text(raw.licenseWarning) || undefined,
  }
}

/** `extractBrandAssets`'s answer, keeping only the marks and families a person can add. */
export function brandKitSiteAssetsOf(raw: unknown): BrandKitSiteAssets | null {
  if (!isRecord(raw)) return null
  const url = text(raw.url)
  if (!url) return null
  return {
    url,
    host: text(raw.host),
    logos: logosOf(raw.logos),
    fonts: fontsOf(raw.fonts),
    licenseWarning: text(raw.licenseWarning) || undefined,
  }
}

/** "Mika, Owen" or "No bot follows it yet". */
export function brandKitBotsLine(kit: BrandKit): string {
  if (!kit.bots.length) return 'No bot follows it yet'
  return kit.bots.map((bot) => bot.name).join(', ')
}

/** "3 logos" or "No logo listed". */
export function brandKitLogosLine(kit: BrandKit): string {
  return kit.logos.length ? `${kit.logos.length} ${kit.logos.length === 1 ? 'logo' : 'logos'}` : 'No logo listed'
}

/** "Inter (heading), Source Serif (body)". */
export function brandKitFontsLine(kit: BrandKit): string {
  if (!kit.fonts.length) return 'No font listed'
  return kit.fonts.map((font) => `${font.family} (${font.role})`).join(', ')
}

/** The family line a font row shows: availability checked where the host could. */
export function brandKitFontDetail(font: BrandKitFont): string {
  if (font.available === undefined) return font.role
  return font.available ? `${font.role} · installed` : `${font.role} · not installed; use ${font.fallback ?? 'a fallback'}`
}

/** A logo's role as its row says it: "Icon", "Wordmark". */
export function brandKitLogoKind(kind: string): string {
  return kind ? kind.charAt(0).toUpperCase() + kind.slice(1) : 'Logo'
}

/** A `tokens.css` sheet as token groups, so an editor can seed a kit from its base system. */
export function cssTokenGroups(css: string): BrandKitTokenGroups {
  const groups: BrandKitTokenGroups = { colors: {}, type: {}, shape: {}, layout: {} }
  for (const match of css.matchAll(/--([a-z0-9-]+)\s*:\s*([^;]+);/gi)) {
    const token = match[1]
    const value = match[2].trim()
    if (!token || !value) continue
    if (token.startsWith('color-')) groups.colors[token] = value
    else if (/^(font|text|weight|tracking)-/.test(token)) groups.type[token] = value
    else if (/^(radius|shadow|border)-/.test(token)) groups.shape[token] = value
    else groups.layout[token] = value
  }
  return groups
}

function patchOf(raw: unknown): BrandKitPatch | undefined {
  if (!isRecord(raw)) return undefined
  const patch: BrandKitPatch = {}
  const colors = tokenRecordOf(raw.colors)
  const typeScale = tokenRecordOf(raw.typeScale)
  const shape = tokenRecordOf(raw.shape)
  if (Object.keys(colors).length) patch.colors = colors
  if (Object.keys(typeScale).length) patch.typeScale = typeScale
  if (Object.keys(shape).length) patch.shape = shape
  return Object.keys(patch).length ? patch : undefined
}

function tokenGroupsOf(raw: unknown): BrandKitTokenGroups {
  const groups = isRecord(raw) ? raw : {}
  return {
    colors: tokenRecordOf(groups.colors),
    type: tokenRecordOf(groups.type),
    shape: tokenRecordOf(groups.shape),
    layout: tokenRecordOf(groups.layout),
  }
}

function tokenRecordOf(raw: unknown): Record<string, string> {
  if (!isRecord(raw)) return {}
  return Object.fromEntries(Object.entries(raw).filter((entry): entry is [string, string] => typeof entry[1] === 'string'))
}

function logosOf(raw: unknown): BrandKitLogo[] {
  if (!Array.isArray(raw)) return []
  return raw.flatMap((item) => {
    if (typeof item === 'string') return item.trim() ? [{ kind: 'logo', url: item.trim() }] : []
    if (!isRecord(item)) return []
    const url = text(item.url)
    if (!url) return []
    return [{ kind: text(item.kind) || 'logo', url }]
  })
}

function fontsOf(raw: unknown): BrandKitFont[] {
  if (!Array.isArray(raw)) return []
  return raw.flatMap((item) => {
    if (typeof item === 'string') return item.trim() ? [{ family: item.trim(), role: 'body' }] : []
    if (!isRecord(item)) return []
    const family = text(item.family)
    if (!family) return []
    return [
      {
        family,
        role: text(item.role) || 'body',
        available: typeof item.available === 'boolean' ? item.available : undefined,
        fallback: text(item.fallback) || undefined,
      },
    ]
  })
}

function botsOf(raw: unknown): BrandKitBot[] {
  if (!Array.isArray(raw)) return []
  return raw.flatMap((item) => {
    if (!isRecord(item)) return []
    const id = text(item.id)
    if (!id) return []
    return [{ id, name: text(item.name) || id, kind: text(item.kind) || undefined }]
  })
}

function stringsOf(raw: unknown): string[] {
  if (!Array.isArray(raw)) return []
  return raw.flatMap((item) => (typeof item === 'string' && item.trim() ? [item.trim()] : []))
}

function text(value: unknown): string {
  return typeof value === 'string' ? value.trim() : ''
}

function number(value: unknown): number {
  return typeof value === 'number' && Number.isFinite(value) ? value : 0
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null
}
