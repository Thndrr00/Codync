import { useCallback, useEffect, useState } from 'react'
import { isGroup } from '@shared/models'
import {
  brandKitBotsLine,
  brandKitDetailOf,
  brandKitFontDetail,
  brandKitFontsLine,
  brandKitLogoKind,
  brandKitLogosLine,
  brandKitsOf,
  type BrandKit,
  type BrandKitDetail,
} from '@shared/brand-kits'
import { Button, CardSection, SegmentedChoice, Spinner, Switch, ValueRow } from '../../components/Controls'
import { Dialog, ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useApp, useStore } from '../../store/context'
import { ErrorText } from '../marketplace/pieces'
import { errorText } from './parts'
import { BrandKitEditor } from './BrandKitEditor'
import './brand-kits.css'

/**
 * The brand kit workspace (`brandKits`, `brandKit`): logos, fonts, colors and rules in one place,
 * with `tokens.css` and `DESIGN.md` generated from the kit and the kit applied to bots. Editing
 * belongs to this page; iPhone, Android and the terminal show the same kits read-only.
 */
export function BrandKitSettings() {
  const store = useStore()
  const app = useApp()
  const tr = useTr()
  const [kits, setKits] = useState<BrandKit[] | null>(null)
  const [selected, setSelected] = useState<string | null>(null)
  const [detail, setDetail] = useState<BrandKitDetail | null>(null)
  const [loadingDetail, setLoadingDetail] = useState(false)
  const [unavailable, setUnavailable] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [notice, setNotice] = useState<string | null>(null)
  const [editing, setEditing] = useState(false)
  const [creating, setCreating] = useState(false)
  const [applyOpen, setApplyOpen] = useState(false)
  const [applyIds, setApplyIds] = useState<string[]>([])
  const [applying, setApplying] = useState(false)
  const [confirmDelete, setConfirmDelete] = useState(false)
  const [deleting, setDeleting] = useState(false)
  const [exporting, setExporting] = useState(false)
  const [preview, setPreview] = useState<'css' | 'design'>('css')
  const local = app.local === store
  const bots = store.roster.filter((bot) => !isGroup(bot))

  const load = useCallback(async () => {
    try {
      const answer = await (await store.ready()).call<unknown>('brandKits', {})
      const list = brandKitsOf(answer)
      setKits(list)
      setUnavailable(false)
      setSelected((current) => (current && list.some((kit) => kit.id === current) ? current : list[0]?.id ?? null))
    } catch {
      // An older host has no kit workspace: the page says so instead of showing an empty list.
      setKits([])
      setUnavailable(true)
    }
  }, [store])

  useEffect(() => {
    void load()
  }, [load])

  useEffect(() => {
    if (!selected) {
      setDetail(null)
      return
    }
    let live = true
    setDetail(null)
    setLoadingDetail(true)
    setError(null)
    store
      .ready()
      .then((client) => client.call<unknown>('brandKit', { id: selected }, 20_000))
      .then((answer) => {
        if (live) setDetail(brandKitDetailOf(answer))
      })
      .catch((failure: unknown) => {
        if (live) setError(errorText(failure))
      })
      .finally(() => {
        if (live) setLoadingDetail(false)
      })
    return () => {
      live = false
    }
  }, [selected, store])

  const openNew = () => {
    setCreating(true)
    setEditing(true)
  }

  const openEdit = () => {
    setCreating(false)
    setEditing(true)
  }

  const saved = (id: string) => {
    setEditing(false)
    setCreating(false)
    setNotice(tr('Brand kit saved.'))
    void load().then(() => {
      if (id) setSelected(id)
    })
  }

  const loadDetail = useCallback(async () => {
    if (!selected) return
    try {
      const answer = await (await store.ready()).call<unknown>('brandKit', { id: selected }, 20_000)
      setDetail(brandKitDetailOf(answer))
    } catch (failure) {
      setError(errorText(failure))
    }
  }, [selected, store])

  const openApply = () => {
    if (!detail) return
    setApplyIds(detail.kit.bots.filter((bot) => bots.some((candidate) => candidate.id === bot.id)).map((bot) => bot.id))
    setApplyOpen(true)
  }

  const applyKit = async () => {
    if (!detail || applying || applyIds.length === 0) return
    setApplying(true)
    setError(null)
    try {
      const answer = await (await store.ready()).call<{ applied?: number }>(
        'applyBrandKit',
        { id: detail.kit.id, botIds: applyIds },
        20_000,
      )
      setApplyOpen(false)
      setNotice(tr('Applied to {count} bots.').replace('{count}', String(answer.applied ?? applyIds.length)))
      await loadDetail()
      await load()
    } catch (failure) {
      setError(errorText(failure))
    } finally {
      setApplying(false)
    }
  }

  const removeKit = async () => {
    if (!detail || deleting) return
    setDeleting(true)
    setError(null)
    try {
      await (await store.ready()).call('deleteBrandKit', { id: detail.kit.id }, 20_000)
      setConfirmDelete(false)
      setDetail(null)
      setSelected(null)
      setNotice(tr('Brand kit deleted.'))
      await load()
    } catch (failure) {
      setConfirmDelete(false)
      setError(errorText(failure))
    } finally {
      setDeleting(false)
    }
  }

  const exportKit = async () => {
    if (!detail || exporting) return
    setExporting(true)
    setError(null)
    try {
      const answer = await (await store.ready()).call<{ path?: string }>('exportBrandKit', { id: detail.kit.id }, 30_000)
      setNotice(tr('Saved the brand kit to {path}').replace('{path}', answer.path ?? tr('Downloads')))
    } catch (failure) {
      setError(errorText(failure))
    } finally {
      setExporting(false)
    }
  }

  const copy = async (text: string, what: string) => {
    try {
      await navigator.clipboard.writeText(text)
      setNotice(tr('Copied {what}.').replace('{what}', what))
    } catch {
      setError(tr('The clipboard is unavailable; select the text and copy it.'))
    }
  }

  return (
    <>
      <VStack gap={14}>
        {error ? <ErrorText text={error} /> : null}
        {notice ? <Text size="caption" tone="secondary" role="status">{notice}</Text> : null}
        <CardSection
          title="Brand kits"
          footer={unavailable ? 'Update Codync on this computer to keep logos, fonts, colors and rules together here.' : 'A kit is also a design system, so every bot picker lists it. Applying it gives its system to the bots you choose.'}
          accessory={unavailable ? undefined : <Button onClick={openNew}>{tr('New kit')}</Button>}
        >
          {kits === null ? (
            <HStack gap={8}><Spinner size={12} /><Text tone="secondary">{tr('Reading this computer’s brand kits…')}</Text></HStack>
          ) : unavailable ? (
            <Text tone="secondary">{tr('The brand kits aren’t available from this computer yet.')}</Text>
          ) : kits.length === 0 ? (
            <Text tone="secondary">{tr('No brand kit yet. Make one from a site or from scratch.')}</Text>
          ) : (
            kits.map((kit) => (
              <button
                key={kit.id}
                className={`brand-kit-pick ${kit.id === selected ? 'selected' : ''}`}
                aria-pressed={kit.id === selected}
                onClick={() => setSelected(kit.id)}
              >
                <HStack gap={10} align="center">
                  <span className="brand-kit-swatch-fill" style={{ background: kit.swatch.accent, width: 26, height: 26, flex: 'none' }} aria-hidden="true" />
                  <VStack gap={2} grow>
                    <Text weight="medium" tone="text" truncate>{kit.name}</Text>
                    <Text size="caption" tone="secondary" truncate>
                      {[brandKitLogosLine(kit), brandKitFontsLine(kit), brandKitBotsLine(kit)].join(' · ')}
                    </Text>
                  </VStack>
                  {kit.id === selected ? <Text size="caption2" tone="tertiary">{tr('Selected')}</Text> : null}
                </HStack>
              </button>
            ))
          )}
        </CardSection>

        {loadingDetail ? (
          <CardSection><HStack gap={8}><Spinner size={12} /><Text tone="secondary">{tr('Reading the kit…')}</Text></HStack></CardSection>
        ) : detail ? (
          <KitDetail
            detail={detail}
            local={local}
            preview={preview}
            setPreview={setPreview}
            onEdit={openEdit}
            onApply={openApply}
            onExport={() => void exportKit()}
            exporting={exporting}
            onDelete={() => setConfirmDelete(true)}
            onCopy={(text, what) => void copy(text, what)}
          />
        ) : null}
      </VStack>

      {editing ? (
        <BrandKitEditor
          detail={creating ? null : detail}
          onClose={() => {
            setEditing(false)
            setCreating(false)
          }}
          onSaved={saved}
        />
      ) : null}

      <Sheet open={applyOpen} onClose={() => setApplyOpen(false)} width={460}>
        <SheetPage>
          <ModalHeader
            title={tr('Apply {name}').replace('{name}', detail?.kit.name ?? tr('brand kit'))}
            subtitle={tr('Each bot follows the kit’s design system from its next message.')}
            icon="paintpalette"
            onClose={() => setApplyOpen(false)}
          />
          <div className="card-form">
            <div className="card-form-content">
              {bots.length === 0 ? (
                <CardSection><Text tone="secondary">{tr('No bot on this computer yet.')}</Text></CardSection>
              ) : (
                <CardSection>
                  {bots.map((bot) => (
                    <Switch
                      key={bot.id}
                      on={applyIds.includes(bot.id)}
                      disabled={applying}
                      onChange={(on) => setApplyIds((ids) => (on ? [...ids, bot.id] : ids.filter((id) => id !== bot.id)))}
                    >
                      {bot.name}
                    </Switch>
                  ))}
                </CardSection>
              )}
              <HStack gap={8} justify="flex-end">
                {applying ? <Spinner size={12} /> : null}
                <Button kind="secondary" disabled={applying} onClick={() => setApplyOpen(false)}>{tr('Cancel')}</Button>
                <Button disabled={applying || applyIds.length === 0} data-autofocus onClick={() => void applyKit()}>
                  {applying ? tr('Applying…') : tr('Apply to {count}').replace('{count}', String(applyIds.length))}
                </Button>
              </HStack>
            </div>
          </div>
        </SheetPage>
      </Sheet>

      <Dialog
        open={confirmDelete}
        title={tr('Delete {name}?').replace('{name}', detail?.kit.name ?? tr('brand kit'))}
        message={tr('Its design system is removed too. Bots still following it keep an id that no longer resolves, so apply another kit or None first.')}
        actions={[{ title: deleting ? tr('Deleting…') : tr('Delete'), destructive: true, action: () => void removeKit() }]}
        onClose={() => setConfirmDelete(false)}
      />
    </>
  )
}

function KitDetail({ detail, local, preview, setPreview, onEdit, onApply, onExport, exporting, onDelete, onCopy }: {
  detail: BrandKitDetail
  local: boolean
  preview: 'css' | 'design'
  setPreview: (preview: 'css' | 'design') => void
  onEdit: () => void
  onApply: () => void
  onExport: () => void
  exporting: boolean
  onDelete: () => void
  onCopy: (text: string, what: string) => void
}) {
  const tr = useTr()
  const kit = detail.kit
  const document = preview === 'css' ? detail.css : detail.designMd
  const filename = preview === 'css' ? detail.filenames?.tokens ?? 'tokens.css' : detail.filenames?.design ?? 'DESIGN.md'
  return (
    <>
      <CardSection
        title={kit.name}
        footer={kit.description || undefined}
        accessory={
          <HStack gap={6}>
            <Button kind="secondary" onClick={onEdit}>{tr('Edit')}</Button>
            <Button kind="secondary" onClick={onApply}>{tr('Apply to bots…')}</Button>
          </HStack>
        }
      >
        <HStack gap={8} wrap>
          {[
            ['Background', kit.swatch.background],
            ['Surface', kit.swatch.surface],
            ['Text', kit.swatch.text],
            ['Accent', kit.swatch.accent],
          ].map(([label, value]) => (
            <VStack key={label} gap={4} className="brand-kit-swatch">
              <span className="brand-kit-swatch-fill" style={{ background: value }} aria-hidden="true" />
              <Text size="caption2" tone="secondary">{tr(label)}</Text>
              <Text size="caption2" mono>{value}</Text>
            </VStack>
          ))}
        </HStack>
        <ValueRow label="Design system" detail={kit.systemId} />
        <ValueRow label="Base" detail={kit.base} />
        <ValueRow label="Followed by" detail={brandKitBotsLine(kit)} />
        <HStack gap={8} wrap>
          <Button kind="secondary" disabled={exporting || !local} onClick={onExport}>
            {exporting ? tr('Exporting…') : tr('Export zip…')}
          </Button>
          <Button kind="secondary" onClick={onDelete}>{tr('Delete')}</Button>
        </HStack>
        {!local ? <Text size="caption2" tone="tertiary">{tr('A zip is written on the computer itself; open Codync there to export it.')}</Text> : null}
      </CardSection>

      <CardSection title="Logos" footer={detail.licenseWarning ?? kit.licenseWarning}>
        {kit.logos.length === 0 ? (
          <Text tone="secondary">{tr('No logo listed.')}</Text>
        ) : (
          <VStack gap={6} className="brand-kit-list">
            {kit.logos.map((logo) => (
              <HStack key={`${logo.kind}-${logo.url}`} gap={8}>
                <Text size="caption" tone="secondary" className="brand-kit-token-name">{brandKitLogoKind(logo.kind)}</Text>
                <Text size="caption" mono className="brand-kit-url selectable" title={logo.url}>{logo.url}</Text>
              </HStack>
            ))}
          </VStack>
        )}
      </CardSection>

      <CardSection title="Fonts" footer="Installed means this computer has the family; a missing one falls back to the stack beside it.">
        {kit.fonts.length === 0 ? (
          <Text tone="secondary">{tr('No font listed; the base system’s type is used.')}</Text>
        ) : (
          kit.fonts.map((font) => (
            <ValueRow key={`${font.family}-${font.role}`} label={font.family} detail={brandKitFontDetail(font)} />
          ))
        )}
      </CardSection>

      <CardSection title="Rules">
        {kit.rules.length === 0 ? (
          <Text tone="secondary">{tr('No rule of its own; its base system’s rules apply.')}</Text>
        ) : (
          kit.rules.map((rule, index) => <Text key={`${index}-${rule}`} size="callout">• {rule}</Text>)
        )}
      </CardSection>

      <CardSection
        title="Documents"
        footer={`${filename} is generated from the kit’s current tokens, so it never lags behind an edit.`}
        accessory={
          <HStack gap={8}>
            <SegmentedChoice selection={preview} options={[{ id: 'css', label: 'tokens.css' }, { id: 'design', label: 'DESIGN.md' }]} onChange={setPreview} />
            <Button kind="secondary" onClick={() => onCopy(document, filename)}>{tr('Copy')}</Button>
          </HStack>
        }
      >
        <pre className="brand-kit-preview" aria-label={filename}>{document || tr('The document is empty.')}</pre>
      </CardSection>
    </>
  )
}
