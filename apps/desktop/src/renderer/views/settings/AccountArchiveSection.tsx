import { useEffect, useRef, useState } from 'react'
import type { AccountImportPreview, AccountImportReport, AccountPreviewSection } from '@shared/account-archive'
import { Button, CardSection, Spinner, Switch, ValueRow } from '../../components/Controls'
import { VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useModel } from '../../lib/observable'
import type { BotStore } from '../../store/bot-store'
import { useTr } from '../../lib/use-language'
import { errorText, liveClient } from './parts'

/** The whole account as one portable file: export it, or preview and import one (proposal 38). */
export function AccountArchiveSection({ store }: { store: BotStore }) {
  const tr = useTr()
  useModel(store)
  const [exporting, setExporting] = useState(false)
  const [importing, setImporting] = useState(false)
  const [file, setFile] = useState<{ name: string; archive: unknown } | null>(null)
  const [preview, setPreview] = useState<AccountImportPreview | { error: string } | null>(null)
  const [report, setReport] = useState<AccountImportReport | null>(null)
  const [included, setIncluded] = useState<Set<string>>(new Set())
  const [resolution, setResolution] = useState<'skip' | 'keepBoth'>('skip')
  const [cwd, setCwd] = useState('')
  const [attempt, setAttempt] = useState(0)
  const previewRequest = useRef(0)
  const online = store.connection.kind === 'online'

  const exportAccount = async () => {
    setExporting(true)
    try {
      const client = liveClient(store)
      if (!client) throw new Error('Connect to this computer to export your account')
      const archive = await client.call<unknown>('exportAccount', {}, 120_000)
      const saved = await window.codync.archive.save('Codync Account.json', JSON.stringify(archive, null, 2))
      if (saved) store.setError(null)
    } catch (e) {
      store.setError(errorText(e))
    } finally {
      setExporting(false)
    }
  }

  const chooseFile = async () => {
    try {
      const picked = await window.codync.archive.open()
      if (!picked) return
      setFile({ name: picked.name, archive: JSON.parse(picked.text) })
      setIncluded(new Set())
      setPreview(null)
      setReport(null)
      setCwd(store.hello?.home ?? '')
      store.setError(null)
    } catch (e) {
      store.setError(errorText(e))
    }
  }

  useEffect(() => {
    const request = ++previewRequest.current
    if (!file) return
    // A successful preview stays while every section is off; an offline error retries when the computer answers.
    if (included.size === 0 && preview !== null && !('error' in preview)) return
    const client = liveClient(store)
    if (!client) {
      // The first file may be chosen before this computer answers; say so instead of spinning forever.
      if (online) setPreview({ error: 'Connect to this computer to preview an account file' })
      return
    }
    void (async () => {
      try {
        const sections = ['bots', 'routines', 'memory', 'artifacts', 'settings'].filter((s) => included.has(s))
        const answer = await client.call<AccountImportPreview>(
          'previewAccountImport',
          { archive: file.archive, sections, resolution, cwd },
          30_000,
        )
        if (request !== previewRequest.current) return
        setPreview(answer)
        if (included.size === 0) setIncluded(new Set(answer.sections.map((s) => s.section)))
      } catch (e) {
        if (request === previewRequest.current) setPreview({ error: errorText(e) })
      }
    })()
    // `preview` is read only to keep one when every section is off; including it would re-request forever.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [attempt, file, included, online, resolution, store])

  const importAccount = async () => {
    if (!file) return
    setImporting(true)
    try {
      const client = liveClient(store)
      if (!client) throw new Error('Connect to this computer to import an account')
      const sections = ['bots', 'routines', 'memory', 'artifacts', 'settings'].filter((s) => included.has(s))
      setReport(await client.call<AccountImportReport>('importAccount', { archive: file.archive, sections, resolution, cwd }, 120_000))
      setPreview(null)
      setFile(null)
      setIncluded(new Set())
      store.setError(null)
    } catch (e) {
      store.setError(errorText(e))
    } finally {
      setImporting(false)
    }
  }

  const bots = !preview || 'error' in preview ? undefined : preview.sections.find((s) => s.section === 'bots')
  const needsFolder = included.has('bots') && (bots?.imported ?? 0) > 0 && !cwd.trim()
  const offline = !online

  return (
    <>
      <CardSection
        title="Account archive"
        footer="Bots, their instructions and settings, routines, memory and artifact metadata in one file. Folders, accounts, connectors, keys, conversations and artifact contents stay on this computer."
      >
        <VStack className="settings-stack">
          <Text size="caption" tone="secondary">
            {tr("Give the file to nobody you don't trust: memory and bot instructions are readable in it.")}
          </Text>
          <Button kind="secondary" disabled={exporting || offline} onClick={() => void exportAccount()}>
            {exporting ? tr('Preparing…') : tr('Export account file')}
          </Button>
        </VStack>
      </CardSection>
      <CardSection title="Import an account file" footer={!preview || 'error' in preview ? undefined : preview.notice}>
        <VStack className="settings-stack">
          <Text size="caption" tone="secondary">
            {tr('Choose a file this computer or another Codync made. Nothing is written until you import.')}
          </Text>
          <Button kind="secondary" disabled={offline} onClick={() => void chooseFile()}>
            {tr('Choose account file')}
          </Button>
          {file ? <ValueRow label="File"><span>{file.name}</span></ValueRow> : null}
          {preview === null && file ? <Spinner /> : null}
          {'error' in (preview ?? {}) ? <Text tone="danger">{preview && 'error' in preview ? preview.error : ''}</Text> : null}
          {preview && 'error' in preview && file ? (
            <Button kind="secondary" disabled={offline} onClick={() => setAttempt((value) => value + 1)}>
              {tr('Try again')}
            </Button>
          ) : null}
          {preview && !('error' in preview) ? (
            <>
              {preview.sections.map((section) => (
                <VStack key={section.section} className="settings-stack">
                  <Switch
                    on={included.has(section.section)}
                    onChange={(on) =>
                      setIncluded((now) => {
                        const next = new Set(now)
                        if (on) next.add(section.section)
                        else next.delete(section.section)
                        return next
                      })
                    }
                  >
                    {sectionTitle(section.section, tr)}
                  </Switch>
                  <Text size="caption" tone="secondary">{summary(section, tr)}</Text>
                  {section.items.map((item) => (
                    <div key={`${item.title}-${item.status}-${item.detail}`} className="settings-row">
                      <Text grow>{tr(item.title)}</Text>
                      <Text size="caption" tone={item.status === 'conflict' ? 'danger' : 'tertiary'}>{tr(item.detail)}</Text>
                    </div>
                  ))}
                </VStack>
              ))}
              {preview.sections.length === 0 ? (
                <Text tone="secondary">{tr('This file has nothing to import.')}</Text>
              ) : null}
              {included.has('bots') && (bots?.imported ?? 0) > 0 ? (
                <input
                  className="settings-field"
                  aria-label={tr('Folder for new bots')}
                  placeholder={tr('An absolute path on this computer')}
                  value={cwd}
                  spellCheck={false}
                  onChange={(e) => setCwd(e.target.value)}
                />
              ) : null}
              <ValueRow label="When an item exists here">
                <Switch on={resolution === 'keepBoth'} onChange={(on) => setResolution(on ? 'keepBoth' : 'skip')}>
                  {tr('Keep both')}
                </Switch>
              </ValueRow>
              <Button
                kind="primary"
                disabled={importing || included.size === 0 || needsFolder}
                onClick={() => void importAccount()}
              >
                {importing ? tr('Importing…') : tr('Import account')}
              </Button>
            </>
          ) : null}
          {report ? (
            <>
              {report.sections.map((section) => (
                <ValueRow key={section.section} label={sectionTitle(section.section, tr)}>
                  <span>{`${section.imported} ${tr('imported')} · ${section.skipped} ${tr('skipped')}`}</span>
                </ValueRow>
              ))}
              {report.failed.map((failure) => (
                <Text key={`${failure.section}-${failure.title}`} size="caption" tone="danger">
                  {`${tr(failure.title)}: ${failure.error}`}
                </Text>
              ))}
            </>
          ) : null}
        </VStack>
      </CardSection>
    </>
  )
}

function sectionTitle(section: AccountPreviewSection['section'], tr: (text: string) => string) {
  switch (section) {
    case 'bots': return tr('Bots')
    case 'routines': return tr('Routines')
    case 'memory': return tr('Memory')
    case 'artifacts': return tr('Artifact metadata')
    case 'settings': return tr('Settings')
  }
}

function summary(section: AccountPreviewSection, tr: (text: string) => string) {
  return `${section.new} ${tr('new')} · ${section.conflicts} ${tr('conflicts')} · ${section.same} ${tr('already here')} · ${section.unavailable} ${tr('unavailable')}`
}
