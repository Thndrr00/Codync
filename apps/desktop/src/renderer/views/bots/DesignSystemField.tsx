import { useCallback, useEffect, useState } from 'react'
import type { DesignSystem, ImportedDesignFolder } from '@shared/design'
import { isBelow } from '@shared/compat'
import { Button, ChoicePicker, ValueRow } from '../../components/Controls'
import { FolderPicker } from '../../components/FolderPicker'
import { Sheet } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useApp, useStore } from '../../store/context'
import { ErrorText } from '../marketplace/pieces'
import { errorText } from './drafts'
import { Field } from './parts'
import './bots.css'

/** The folder being imported and, once the host says it has no name, a field to give it one. */
type ImportForm = {
  path: string
  name: string
  needsName: boolean
  busy: boolean
}

/** The first host with `importDesignFolder`; an older one keeps the picker but not the action. */
const IMPORT_FOLDER_HOST = '2.54.0'

/**
 * The bot's **Design system** row (`designSystems`): the picker plus **Import folder…**, which reads a
 * folder on this computer (`importDesignFolder`), refreshes the catalog and selects what it imported.
 * A folder whose manifest or DESIGN.md has no name asks for one instead of failing.
 */
export function DesignSystemField({ value, onChange, detail }: {
  value: string | null
  onChange: (id: string | null) => void
  /** What the row says under its label; a group explains that its members inherit it. */
  detail?: string
}) {
  const app = useApp()
  const store = useStore()
  const tr = useTr()
  const [systems, setSystems] = useState<DesignSystem[] | null>(null)
  const [picking, setPicking] = useState(false)
  const [form, setForm] = useState<ImportForm | null>(null)
  const [error, setError] = useState<string | null>(null)

  const reload = useCallback(async () => {
    try {
      const answer = await (await store.ready()).call<{ systems: DesignSystem[] }>('designSystems', {})
      setSystems(answer.systems ?? [])
    } catch {
      // An older host has no catalog: the row and the import action stay out.
      setSystems([])
    }
  }, [store])

  useEffect(() => {
    void reload()
  }, [reload])

  const pick = (path: string) => {
    setPicking(false)
    setError(null)
    setForm({ path, name: '', needsName: false, busy: false })
  }

  const importFolder = async () => {
    if (!form || form.busy) return
    const current = form
    setForm({ ...form, busy: true })
    setError(null)
    try {
      const client = await store.ready()
      const body: { path: string; name?: string } = { path: current.path }
      const name = current.name.trim()
      if (name) body.name = name
      const answer = await client.call<ImportedDesignFolder>('importDesignFolder', body, 30_000)
      try {
        const catalog = await client.call<{ systems: DesignSystem[] }>('designSystems', {})
        setSystems(catalog.systems ?? [])
      } catch {
        // The system is already saved; keep it selectable even if the catalog refresh failed.
        setSystems((list) => [...(list ?? []).filter((system) => system.id !== answer.system.id), answer.system])
      }
      onChange(answer.system.id)
      setForm(null)
    } catch (e) {
      const message = errorText(e)
      // A nameless DESIGN.md is the one refusal this form can fix: show the optional name field
      // instead of leaving the person at a dead end. Everything else is a real error.
      if (/has no name/i.test(message)) {
        setForm((open) => (open ? { ...open, needsName: true, busy: false } : open))
      } else {
        setForm((open) => (open ? { ...open, busy: false } : open))
        setError(message)
      }
    }
  }

  if (systems === null || systems.length === 0) return null

  const hostVersion = store.hello?.version
  // A folder import reads this computer's disk (`LOCAL_ONLY`), so a bot on another computer lists
  // the system but cannot import one from a folder this window can browse.
  const canImport = app.local === store && !!hostVersion && !isBelow(hostVersion, IMPORT_FOLDER_HOST)
  const choices = [
    { id: '', label: 'None' },
    ...systems.map((system) => ({
      id: system.id,
      label: system.name,
      leading: <span className="design-swatch" style={{ background: system.swatch.accent }} aria-hidden="true" />,
    })),
  ]

  return (
    <>
      <Field
        label="Design system"
        detail={detail ?? 'The look its artifacts, slides and emails follow: palette, type, layout and rules. Clear it for no shared look.'}
      >
        <VStack gap={8} className="settings-stack">
          <ChoicePicker selection={value ?? ''} options={choices} onChange={(id) => onChange(id || null)} />
          {canImport && form ? (
            <VStack gap={8} className="settings-stack">
              <ValueRow label="Folder" detail={form.path}>
                <Button kind="secondary" disabled={form.busy} onClick={() => setPicking(true)}>
                  {tr('Choose…')}
                </Button>
              </ValueRow>
              {form.needsName ? (
                <>
                  <Text size="caption" tone="secondary">
                    {tr(`This folder's design files don't name it. Give the system a name.`)}
                  </Text>
                  <input
                    className="field-box"
                    value={form.name}
                    placeholder={tr('e.g. Acme')}
                    aria-label={tr('Design system name')}
                    onChange={(e) => setForm((open) => (open ? { ...open, name: e.target.value } : open))}
                  />
                </>
              ) : null}
              <HStack gap={8}>
                <Button disabled={form.busy || (form.needsName && !form.name.trim())} onClick={() => void importFolder()}>
                  {form.busy ? tr('Importing…') : tr('Import')}
                </Button>
                <Button
                  kind="secondary"
                  disabled={form.busy}
                  onClick={() => {
                    setForm(null)
                    setError(null)
                  }}
                >
                  {tr('Cancel')}
                </Button>
              </HStack>
              {error ? <ErrorText text={error} /> : null}
            </VStack>
          ) : null}
          {canImport && !form ? (
            <HStack>
              <Button kind="secondary" onClick={() => setPicking(true)}>
                {tr('Import folder…')}
              </Button>
            </HStack>
          ) : null}
        </VStack>
      </Field>
      {canImport ? (
        <Sheet open={picking} onClose={() => setPicking(false)} width={460} height={520}>
          <FolderPicker start={store.hello?.home ?? null} onPick={pick} />
        </Sheet>
      ) : null}
    </>
  )
}
