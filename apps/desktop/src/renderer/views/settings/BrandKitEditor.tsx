import { useEffect, useState } from 'react'
import {
  brandKitFontDetail,
  brandKitLogoKind,
  brandKitOf,
  brandKitSiteAssetsOf,
  type BrandKitDetail,
  type BrandKitFont,
  type BrandKitLogo,
  type BrandKitPatch,
  type BrandKitSiteAssets,
  type BrandKitTokenGroups,
} from '@shared/brand-kits'
import type { DesignSystem } from '@shared/design'
import { Button, CardSection, ChoicePicker, IconButton, Spinner, ValueRow } from '../../components/Controls'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { ErrorText, Field } from '../marketplace/pieces'
import { errorText } from './parts'
import './brand-kits.css'

const LOGO_KINDS = ['logo', 'wordmark', 'mark', 'icon', 'apple-touch-icon', 'mask-icon', 'og:image', 'twitter:image', 'other']

/**
 * Full editing of one brand kit: its name, base system, token sheet, logos, fonts, rules and a
 * site to start from (`extractBrandAssets`). A new kit gets the base's tokens seeded, so its
 * first save already carries the whole look.
 */
export function BrandKitEditor({ detail, onClose, onSaved }: {
  detail: BrandKitDetail | null
  onClose: () => void
  onSaved: (id: string) => void
}) {
  const store = useStore()
  const tr = useTr()
  const kit = detail?.kit
  const [name, setName] = useState(kit?.name ?? '')
  const [description, setDescription] = useState(kit?.description ?? '')
  const [sourceUrl, setSourceUrl] = useState(kit?.sourceUrl ?? '')
  const [base, setBase] = useState(kit?.base ?? 'neutral')
  const [baseName, setBaseName] = useState<string | null>(null)
  const [systems, setSystems] = useState<DesignSystem[]>([])
  const [colors, setColors] = useState<Record<string, string>>(() => detail?.tokens.colors ?? {})
  const [typeScale, setTypeScale] = useState<Record<string, string>>(() => detail?.tokens.type ?? {})
  const [shape, setShape] = useState<Record<string, string>>(() => detail?.tokens.shape ?? {})
  const [layout, setLayout] = useState<Record<string, string>>(() => detail?.tokens.layout ?? {})
  const [dark, setDark] = useState<Record<string, string>>(() => ({ ...kit?.dark?.colors }))
  const [rules, setRules] = useState(() => (kit?.rules ?? []).join('\n'))
  const [logos, setLogos] = useState<BrandKitLogo[]>(() => [...(kit?.logos ?? [])])
  const [fonts, setFonts] = useState<BrandKitFont[]>(() => [...(kit?.fonts ?? [])])
  const [baseTokens, setBaseTokens] = useState<BrandKitTokenGroups | null>(detail?.baseTokens ?? null)
  const [seeded, setSeeded] = useState(Boolean(detail))
  const [siteUrl, setSiteUrl] = useState(kit?.sourceUrl ?? '')
  const [site, setSite] = useState<BrandKitSiteAssets | null>(null)
  const [reading, setReading] = useState(false)
  const [extraGroup, setExtraGroup] = useState<'colors' | 'type' | 'shape'>('colors')
  const [extraToken, setExtraToken] = useState('')
  const [extraValue, setExtraValue] = useState('')
  const [extraError, setExtraError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    let live = true
    store.ready()
      .then((client) => client.call<{ systems: DesignSystem[] }>('designSystems', {}))
      .then((answer) => {
        if (!live) return
        setSystems(answer.systems ?? [])
        setBaseName(answer.systems?.find((system) => system.id === base)?.name ?? null)
      })
      .catch(() => {
        if (live) setSystems([])
      })
    return () => {
      live = false
    }
    // The base is read from the first answer; changing it only relabels the picker.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [store])

  // The base's sheet tells the editor what an override is. A new kit also starts from it.
  useEffect(() => {
    if (detail && detail.kit.base === base) {
      setBaseTokens(detail.baseTokens)
      return
    }
    let live = true
    store.ready()
      .then((client) => client.call<{ tokens: BrandKitTokenGroups }>('brandKitBaseTokens', { base }))
      .then((answer) => {
        if (!live) return
        const groups = answer.tokens
        setBaseTokens(groups)
        if (!detail && !seeded) {
          setColors(groups.colors)
          setTypeScale(groups.type)
          setShape(groups.shape)
          setLayout(groups.layout)
          setSeeded(true)
        }
      })
      .catch(() => {
        if (live) setBaseTokens(null)
      })
    return () => {
      live = false
    }
  }, [base, detail, seeded, store])

  /// Adds a token the base doesn't carry (a status color, a third font, a pill radius). The host
  /// validates the same prefixes again when the kit is saved.
  const addToken = () => {
    const token = extraToken.trim().replace(/^--/, '')
    const value = extraValue.trim()
    if (!token || !value) {
      setExtraError(tr('Give the token a name and a value.'))
      return
    }
    const valid =
      extraGroup === 'colors'
        ? token.startsWith('color-')
        : extraGroup === 'type'
          ? /^(font|text|weight|tracking)-/.test(token)
          : /^(radius|shadow|border)-/.test(token)
    if (!valid) {
      setExtraError(
        extraGroup === 'colors'
          ? tr('A color token starts with color-.')
          : extraGroup === 'type'
            ? tr('A type token starts with font-, text-, weight- or tracking-.')
            : tr('A shape token starts with radius-, shadow- or border-.'),
      )
      return
    }
    if (extraGroup === 'colors') setColors((current) => ({ ...current, [token]: value }))
    else if (extraGroup === 'type') setTypeScale((current) => ({ ...current, [token]: value }))
    else setShape((current) => ({ ...current, [token]: value }))
    setExtraError(null)
    setExtraToken('')
    setExtraValue('')
  }

  const readSite = async () => {
    const url = siteUrl.trim()
    if (!url || reading) return
    setReading(true)
    setError(null)
    try {
      const client = await store.ready()
      const answer = await client.call<unknown>('extractBrandAssets', { url }, 30_000)
      const assets = brandKitSiteAssetsOf(answer)
      if (!assets) throw new Error(tr("The site didn't answer with any brand assets."))
      setSite(assets)
      if (!sourceUrl.trim()) setSourceUrl(url)
    } catch (e) {
      setError(errorText(e))
    } finally {
      setReading(false)
    }
  }

  const addLogo = (logo: BrandKitLogo) => {
    setLogos((list) => (list.some((item) => item.url === logo.url) || list.length >= 12 ? list : [...list, logo]))
  }

  const addFont = (family: string, role: string) => {
    setFonts((list) => {
      if (!family.trim() || list.length >= 6) return list
      if (list.some((font) => font.family.toLowerCase() === family.toLowerCase() && font.role === role)) return list
      return [...list, { family: family.trim(), role }]
    })
  }

  /// Takes a role's font out of the token sheet when the row that filled it is removed or changes
  /// role, so the base family comes back instead of the old stack staying as a hidden override.
  const resetFontToken = (role: string, family: string) => {
    const token = role === 'heading' ? 'font-heading' : 'font-body'
    setTypeScale((current) => {
      const value = current[token]
      if (!value || !family || !value.toLowerCase().startsWith(family.toLowerCase())) return current
      return { ...current, [token]: baseTokens?.type[token] ?? '' }
    })
  }

  const save = async () => {
    if (busy) return
    if (!name.trim()) {
      setError(tr('Give the kit a name.'))
      return
    }
    setBusy(true)
    setError(null)
    try {
      const client = await store.ready()
      const baseColors = baseTokens?.colors ?? {}
      const baseType = baseTokens?.type ?? {}
      const baseShape = baseTokens?.shape ?? {}
      const overrides: BrandKitPatch = {}
      const changed = (values: Record<string, string>, against: Record<string, string>) => {
        const group: Record<string, string> = {}
        for (const [token, value] of Object.entries(values)) {
          const next = value.trim()
          if (next && next !== against[token]) group[token] = next
        }
        return group
      }
      const colorPatch = changed(colors, baseColors)
      const typePatch = changed(typeScale, baseType)
      const shapePatch = changed(shape, baseShape)
      if (Object.keys(colorPatch).length) overrides.colors = colorPatch
      if (Object.keys(typePatch).length) overrides.typeScale = typePatch
      if (Object.keys(shapePatch).length) overrides.shape = shapePatch
      const darkColors = Object.fromEntries(Object.entries(dark).filter(([, value]) => value.trim()))
      const body: Record<string, unknown> = {
        name: name.trim(),
        description: description.trim(),
        sourceUrl: sourceUrl.trim() || null,
        base,
        overrides,
        dark: Object.keys(darkColors).length ? { colors: darkColors } : null,
        rules: rules.split('\n').map((line) => line.trim()).filter(Boolean),
        logos: logos.filter((logo) => logo.url.trim()).map((logo) => ({ kind: logo.kind, url: logo.url.trim() })),
        fonts: fonts
          .filter((font) => font.family.trim())
          .map((font) => ({ family: font.family.trim(), role: font.role })),
      }
      if (kit) body.id = kit.id
      const answer = await client.call<unknown>('saveBrandKit', body, 20_000)
      const saved = brandKitOf(answer && typeof answer === 'object' ? (answer as { kit?: unknown }).kit : null)
      onSaved(saved?.id ?? kit?.id ?? '')
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Sheet open onClose={onClose} width={760}>
      <SheetPage>
        <ModalHeader
          title={kit ? tr('Edit brand kit') : tr('New brand kit')}
          subtitle={kit?.name ?? tr('Logos, fonts, colors and rules in one place')}
          icon="paintpalette"
          onClose={onClose}
          trailing={<Button disabled={busy} onClick={() => void save()}>{busy ? tr('Saving…') : tr('Save')}</Button>}
        />
        <div className="card-form">
          <div className="card-form-content brand-kit-editor">
            {error ? <ErrorText text={error} /> : null}
            <CardSection title="Identity" footer="The kit's id is also its design system, so every bot picker lists it.">
              <Field label="Name" value={name} onChange={setName} placeholder="e.g. Acme" autofocus />
              <Field label="Description" value={description} onChange={setDescription} placeholder="What this brand is for" lines={[2, 4]} />
              <ValueRow label="Base system" detail={baseName ?? undefined}>
                <ChoicePicker
                  selection={base}
                  options={systemChoices(systems, base, kit?.id)}
                  onChange={(id) => {
                    setBase(id)
                    setBaseName(systems.find((system) => system.id === id)?.name ?? null)
                  }}
                />
              </ValueRow>
              <Text size="caption2" tone="tertiary">
                {tr('Changing the base keeps the current token values as overrides; clear a value to inherit the new base.')}
              </Text>
              <Field label="Source site" value={sourceUrl} onChange={setSourceUrl} placeholder="https://acme.example" />
            </CardSection>
            <CardSection title="Colors" footer="Each value is a token in tokens.css. A value equal to the base is inherited and leaves the sheet alone.">
              {Object.keys(colors).length === 0 ? (
                <Text tone="secondary">{tr('Reading the base palette…')}</Text>
              ) : (
                <TokenRows colors values={colors} against={baseTokens?.colors} onChange={(token, value) => setColors((current) => ({ ...current, [token]: value }))} />
              )}
            </CardSection>
            <CardSection title="Type" footer="A font listed below fills font-heading or font-body unless you edit that token here.">
              <TokenRows values={typeScale} against={baseTokens?.type} onChange={(token, value) => setTypeScale((current) => ({ ...current, [token]: value }))} />
            </CardSection>
            <CardSection title="Shape">
              <TokenRows values={shape} against={baseTokens?.shape} onChange={(token, value) => setShape((current) => ({ ...current, [token]: value }))} />
            </CardSection>
            <CardSection title="Layout" footer="Spacing belongs to the document, not the brand, so a kit keeps its base's layout.">
              {Object.entries(layout).map(([token, value]) => (
                <ValueRow key={token} label={`--${token}`} detail={value} />
              ))}
            </CardSection>
            <CardSection
              title="Add a token"
              footer="For a value the base doesn't carry, such as color-success, font-accent or radius-pill. It joins the group above."
            >
              <HStack gap={8} className="brand-kit-row">
                <ChoicePicker
                  selection={extraGroup}
                  options={[{ id: 'colors', label: 'Color' }, { id: 'type', label: 'Type' }, { id: 'shape', label: 'Shape' }]}
                  onChange={setExtraGroup}
                />
                <Field label="Token name" value={extraToken} onChange={setExtraToken} placeholder="color-success" />
                <Field label="Token value" value={extraValue} onChange={setExtraValue} placeholder="#1a7f37" />
                <Button kind="secondary" onClick={addToken}>{tr('Add')}</Button>
              </HStack>
              {extraError ? <Text size="caption" tone="danger" role="alert">{extraError}</Text> : null}
            </CardSection>
            <CardSection title="Dark palette" footer="Overrides for the dark sheet; an empty value follows the light palette.">
              {Object.keys(colors).length === 0 ? (
                <Text tone="secondary">{tr('The dark palette appears with the base palette.')}</Text>
              ) : (
                Object.keys(colors).map((token) => (
                  <div className="brand-kit-token" key={token}>
                    <span className="brand-kit-chip" style={{ background: dark[token] || colors[token] }} aria-hidden="true" />
                    <Text size="caption" mono className="brand-kit-token-name">--{token}</Text>
                    <Field label={`Dark ${token}`} value={dark[token] ?? ''} onChange={(value) => setDark((current) => ({ ...current, [token]: value }))} placeholder="Inherit" />
                  </div>
                ))
              )}
            </CardSection>
            <CardSection title="Fonts" footer="A role picks the family the token sheet names for headings or body text. The host checks this computer's fonts.">
              {fonts.map((font, index) => (
                <HStack key={`${font.family}-${font.role}-${index}`} gap={8} className="brand-kit-row">
                  <Field
                    label="Font family"
                    value={font.family}
                    onChange={(family) => {
                      resetFontToken(font.role, font.family)
                      setFonts((list) => list.map((item, at) => (at === index ? { ...item, family } : item)))
                    }}
                    placeholder="e.g. Inter"
                  />
                  <ChoicePicker
                    selection={font.role}
                    options={[{ id: 'heading', label: 'Heading' }, { id: 'body', label: 'Body' }]}
                    onChange={(role) => {
                      resetFontToken(font.role, font.family)
                      setFonts((list) => list.map((item, at) => (at === index ? { ...item, role } : item)))
                    }}
                  />
                  <IconButton
                    title="Remove font"
                    icon="minus.circle"
                    onClick={() => {
                      resetFontToken(font.role, font.family)
                      setFonts((list) => list.filter((_, at) => at !== index))
                    }}
                  />
                  <Text size="caption2" tone="secondary" className="brand-kit-row-note">{tr(brandKitFontDetail(font))}</Text>
                </HStack>
              ))}
              <HStack>
                <Button kind="secondary" onClick={() => setFonts((list) => (list.length >= 6 ? list : [...list, { family: '', role: 'body' }]))}>
                  {tr('Add font')}
                </Button>
              </HStack>
            </CardSection>
            <CardSection title="Logos" footer={detail?.licenseWarning ?? "Logos and fonts belong to their owners. A logo may be a trademark and a font may be licensed per use; check the site's terms before shipping either."}>
              {logos.map((logo, index) => (
                <HStack key={`${logo.url}-${index}`} gap={8} className="brand-kit-row">
                  <ChoicePicker
                    selection={logo.kind}
                    options={LOGO_KINDS.map((kind) => ({ id: kind, label: brandKitLogoKind(kind) }))}
                    onChange={(kind) => setLogos((list) => list.map((item, at) => (at === index ? { ...item, kind } : item)))}
                  />
                  <Field
                    label="Logo address"
                    value={logo.url}
                    onChange={(url) => setLogos((list) => list.map((item, at) => (at === index ? { ...item, url } : item)))}
                    placeholder="https://example.com/logo.svg"
                  />
                  <IconButton title="Remove logo" icon="minus.circle" onClick={() => setLogos((list) => list.filter((_, at) => at !== index))} />
                </HStack>
              ))}
              <HStack>
                <Button kind="secondary" onClick={() => setLogos((list) => (list.length >= 12 ? list : [...list, { kind: 'logo', url: '' }]))}>
                  {tr('Add logo')}
                </Button>
              </HStack>
            </CardSection>
            <CardSection title="Rules" footer="What the brand does and doesn't do. One rule per line; the bot hears them in its profile.">
              <textarea
                className="field-box brand-kit-rules"
                rows={5}
                value={rules}
                maxLength={6000}
                placeholder={tr('Use the accent for actions only.')}
                aria-label={tr('Brand rules')}
                onChange={(e) => setRules(e.target.value)}
              />
            </CardSection>
            <CardSection title="Start from a site" footer="Read a public page's icons and font families. Nothing is downloaded: each row adds an address or a family for you to review.">
              <HStack gap={8} className="brand-kit-row">
                <Field label="Site address" value={siteUrl} onChange={setSiteUrl} placeholder="https://acme.example" />
                <Button kind="secondary" disabled={reading || !siteUrl.trim()} onClick={() => void readSite()}>
                  {reading ? tr('Reading…') : tr('Read site')}
                </Button>
              </HStack>
              {site ? (
                <VStack gap={8} className="brand-kit-site">
                  <Text size="caption" tone="secondary">{tr('Marks on {host}').replace('{host}', site.host || site.url)}</Text>
                  <HStack wrap gap={8}>
                    {site.logos.map((logo) => (
                      <Button key={logo.url} kind="secondary" onClick={() => addLogo(logo)}>
                        {tr('Add {kind}').replace('{kind}', brandKitLogoKind(logo.kind))}
                      </Button>
                    ))}
                    {site.logos.length === 0 ? <Text size="caption" tone="secondary">{tr('No marks found.')}</Text> : null}
                  </HStack>
                  <Text size="caption" tone="secondary">{tr('Families on the page')}</Text>
                  <VStack gap={6}>
                    {site.fonts.map((font) => (
                      <HStack key={`${font.family}-${font.role}`} gap={8}>
                        <Text size="caption" grow>{font.family}</Text>
                        <Button kind="secondary" onClick={() => addFont(font.family, 'heading')}>{tr('Heading')}</Button>
                        <Button kind="secondary" onClick={() => addFont(font.family, 'body')}>{tr('Body')}</Button>
                      </HStack>
                    ))}
                    {site.fonts.length === 0 ? <Text size="caption" tone="secondary">{tr('No font families found.')}</Text> : null}
                  </VStack>
                  {site.licenseWarning ? <Text size="caption2" tone="tertiary">{site.licenseWarning}</Text> : null}
                </VStack>
              ) : null}
            </CardSection>
            <HStack gap={8} justify="flex-end">
              {busy ? <Spinner size={12} /> : null}
              <Button kind="secondary" disabled={busy} onClick={onClose}>{tr('Cancel')}</Button>
              <Button disabled={busy} onClick={() => void save()}>{busy ? tr('Saving…') : tr('Save kit')}</Button>
            </HStack>
          </div>
        </div>
      </SheetPage>
    </Sheet>
  )
}

/** Every system the base picker offers, keeping the current base even before the catalog loads. */
function systemChoices(systems: DesignSystem[], base: string, own?: string) {
  const choices = systems.filter((system) => system.id !== own).map((system) => ({ id: system.id, label: system.name }))
  if (!choices.some((choice) => choice.id === base)) choices.unshift({ id: base, label: base })
  return choices
}

/** One token group's rows: a color chip where it applies, the token name and its value. */
function TokenRows({ colors = false, values, against, onChange }: {
  colors?: boolean
  values: Record<string, string>
  against?: Record<string, string>
  onChange: (token: string, value: string) => void
}) {
  const tr = useTr()
  return (
    <>
      {Object.entries(values).map(([token, value]) => (
        <div className="brand-kit-token" key={token}>
          {colors ? <span className="brand-kit-chip" style={{ background: value }} aria-hidden="true" /> : null}
          <Text size="caption" mono className="brand-kit-token-name">--{token}</Text>
          <Field label={token} value={value} onChange={(next) => onChange(token, next)} />
          {against && against[token] !== value ? <Text size="caption2" tone="tertiary">{tr('own')}</Text> : null}
        </div>
      ))}
    </>
  )
}
