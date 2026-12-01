import { useCallback, useEffect, useState } from 'react'
import type { BackupCadence, BackupKey, BackupRecord, BackupStatus } from '@shared/backup'
import type { AccountImportPreview, AccountImportReport } from '@shared/account-archive'
import { Button, CardSection, ChoicePicker, Spinner, Switch, ValueRow } from '../../components/Controls'
import { Dialog } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useModel } from '../../lib/observable'
import type { BotStore } from '../../store/bot-store'
import { useTr } from '../../lib/use-language'
import { errorText, liveClient } from './parts'

const WEEKDAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday']
const HOURS = Array.from({ length: 24 }, (_, hour) => ({ id: hour, label: `${String(hour).padStart(2, '0')}:00` }))

/** Encrypted cloud backups: a schedule, a manual run, restore with the same preview as an account file, and the recovery key. */
export function BackupSection({ store }: { store: BotStore }) {
  const tr = useTr()
  useModel(store)
  const [status, setStatus] = useState<BackupStatus | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [selected, setSelected] = useState('')
  const [preview, setPreview] = useState<AccountImportPreview | null>(null)
  const [report, setReport] = useState<AccountImportReport | null>(null)
  const [resolution, setResolution] = useState<'skip' | 'keepBoth'>('skip')
  const [cwd, setCwd] = useState(store.hello?.home ?? '')
  const [revealed, setRevealed] = useState<BackupKey | null>(null)
  const [recovery, setRecovery] = useState('')
  const online = store.connection.kind === 'online'

  const load = useCallback(async () => {
    const client = liveClient(store)
    if (!client) return
    try {
      setStatus(await client.call<BackupStatus>('backupStatus', {}, 30_000))
      setError(null)
    } catch (e) {
      setError(errorText(e))
    }
  }, [store])

  useEffect(() => void load(), [load, online, store.cloud?.owner?.userId])

  const save = async (change: { enabled?: boolean; cadence?: BackupCadence; hour?: number; weekday?: number }) => {
    if (!status || !online) return
    const client = liveClient(store)
    if (!client) return
    setBusy(true)
    try {
      setStatus(
        await client.call<BackupStatus>('setBackupSchedule', {
          enabled: change.enabled ?? status.enabled,
          cadence: change.cadence ?? status.cadence,
          hour: change.hour ?? status.hour,
          weekday: change.weekday ?? status.weekday,
        }),
      )
      setError(null)
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const run = async () => {
    const client = liveClient(store)
    if (!client) return
    setBusy(true)
    try {
      const answer = await client.call<{ status: BackupStatus }>('runBackup', {}, 180_000)
      setStatus(answer.status)
      setError(null)
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const refresh = async () => {
    const client = liveClient(store)
    if (!client) return
    setBusy(true)
    try {
      setStatus(await client.call<BackupStatus>('backupList', {}, 60_000))
      setError(null)
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const previewBackup = async () => {
    const client = liveClient(store)
    if (!client || !selected) return
    setBusy(true)
    try {
      setPreview(
        await client.call<AccountImportPreview>(
          'previewBackup',
          { id: selected, resolution, sections: ['bots', 'routines', 'memory', 'artifacts', 'settings'], cwd },
          180_000,
        ),
      )
      setReport(null)
      setError(null)
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const restore = async () => {
    const client = liveClient(store)
    if (!client || !selected) return
    setBusy(true)
    try {
      setReport(
        await client.call<AccountImportReport>(
          'restoreBackup',
          { id: selected, resolution, sections: ['bots', 'routines', 'memory', 'artifacts', 'settings'], cwd },
          180_000,
        ),
      )
      setPreview(null)
      setError(null)
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const reveal = async () => {
    const client = liveClient(store)
    if (!client) return
    try {
      setRevealed(await client.call<BackupKey>('revealBackupKey', {}))
      setError(null)
    } catch (e) {
      setError(errorText(e))
    }
  }

  const recover = async () => {
    const client = liveClient(store)
    if (!client || !recovery.trim()) return
    setBusy(true)
    try {
      await client.call('recoverBackupKey', { key: recovery.trim() }, 120_000)
      setRecovery('')
      await load()
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const backupOptions = (status?.backups ?? []).map((record) => ({
    id: record.id,
    label: `${new Date(record.createdAt).toLocaleString()} · ${formatSize(record.size)}`,
  }))
  const needsFolder = preview?.sections.some((section) => section.section === 'bots' && section.imported > 0) === true && !cwd.trim()

  return (
    <>
      <CardSection title="Encrypted cloud backup" footer={status?.notice} accessory={
        <Button kind="secondary" disabled={busy || !online} onClick={() => void load()}>{tr('Refresh')}</Button>
      }>
        {status === null ? (
          <Spinner />
        ) : (
          <>
            <Switch on={status.enabled} disabled={busy || !online} onChange={(enabled) => void save({ enabled })}>
              {tr('Back up on a schedule')}
            </Switch>
            <ValueRow label="How often">
              <ChoicePicker
                selection={status.cadence}
                options={[{ id: 'daily' as BackupCadence, label: 'Daily' }, { id: 'weekly' as BackupCadence, label: 'Weekly' }]}
                onChange={(cadence) => void save({ cadence })}
              />
            </ValueRow>
            <ValueRow label="At">
              <HStack gap={8}>
                {status.cadence === 'weekly' ? (
                  <ChoicePicker
                    selection={status.weekday}
                    options={WEEKDAYS.map((name, index) => ({ id: index + 1, label: name }))}
                    onChange={(weekday) => void save({ weekday })}
                  />
                ) : null}
                <ChoicePicker selection={status.hour} options={HOURS} onChange={(hour) => void save({ hour })} />
              </HStack>
            </ValueRow>
            <Text size="caption" tone="secondary">
              {status.lastRunAt
                ? `${tr('Last backup')}: ${new Date(status.lastRunAt).toLocaleString()}`
                : tr('No backup yet.')}
              {status.nextRunAt ? ` · ${tr('Next')}: ${new Date(status.nextRunAt).toLocaleString()}` : ''}
            </Text>
            <HStack gap={8}>
              <Button kind="primary" disabled={busy || !online || !status.cloudReady} onClick={() => void run()}>
                {busy ? tr('Working…') : tr('Back up now')}
              </Button>
              <Button kind="secondary" disabled={busy || !online} onClick={() => void refresh()}>
                {tr('Show backups in the cloud')}
              </Button>
            </HStack>
            {!status.cloudReady ? (
              <Text size="caption" tone="attention">
                {tr('Sign in and keep this computer in your account, with the Codync cloud on, to back it up.')}
              </Text>
            ) : null}
            {status.backups.length ? (
              status.backups.map((record) => <Text key={record.id} size="caption" tone="secondary">{recordLine(record, tr)}</Text>)
            ) : null}
          </>
        )}
        {error ? <Text tone="danger">{error}</Text> : null}
      </CardSection>

      <CardSection title="Restore a backup" footer={status?.restoreNotice}>
        {backupOptions.length === 0 ? (
          <Text tone="secondary">{tr('No backups in the cloud yet.')}</Text>
        ) : (
          <>
            <ValueRow label="Backup">
              <ChoicePicker selection={selected} options={backupOptions} onChange={setSelected} />
            </ValueRow>
            <ValueRow label="When an item exists here">
              <Switch on={resolution === 'keepBoth'} onChange={(on) => setResolution(on ? 'keepBoth' : 'skip')}>
                {tr('Keep both')}
              </Switch>
            </ValueRow>
            {preview?.sections.some((section) => section.section === 'bots' && section.imported > 0) ? (
              <input
                className="settings-field"
                aria-label={tr('Folder for new bots')}
                placeholder={tr('An absolute path on this computer')}
                value={cwd}
                spellCheck={false}
                onChange={(e) => setCwd(e.target.value)}
              />
            ) : null}
            <HStack gap={8}>
              <Button kind="secondary" disabled={!selected || busy || !online} onClick={() => void previewBackup()}>
                {tr('Preview')}
              </Button>
              <Button kind="primary" disabled={!preview || busy || needsFolder} onClick={() => void restore()}>
                {busy ? tr('Restoring…') : tr('Restore')}
              </Button>
            </HStack>
            {preview ? (
              <VStack className="settings-stack">
                {preview.sections.map((section) => (
                  <Text key={section.section} size="caption" tone="secondary">
                    {`${tr(section.section)}: ${section.new} ${tr('new')} · ${section.conflicts} ${tr('conflicts')} · ${section.same} ${tr('already here')}`}
                  </Text>
                ))}
              </VStack>
            ) : null}
            {report ? (
              <VStack className="settings-stack">
                {report.sections.map((section) => (
                  <Text key={section.section} size="caption" tone="secondary">
                    {`${tr(section.section)}: ${section.imported} ${tr('imported')} · ${section.skipped} ${tr('skipped')}`}
                  </Text>
                ))}
                {report.failed.map((failure) => (
                  <Text key={`${failure.section}-${failure.title}`} size="caption" tone="danger">
                    {`${failure.title}: ${failure.error}`}
                  </Text>
                ))}
              </VStack>
            ) : null}
          </>
        )}
      </CardSection>

      <CardSection
        title="Backup key"
        footer={status?.keyFingerprint ? `${tr('Key fingerprint')}: ${status.keyFingerprint}` : undefined}
      >
        <Text size="caption" tone="secondary">
          {tr('This computer keeps the key. Without it, nobody, not even Codync, can open these backups.')}
        </Text>
        <Button kind="secondary" disabled={!online} onClick={() => void reveal()}>{tr('Show recovery code')}</Button>
        <ValueRow label="Use a recovery code">
          <HStack gap={8}>
            <input
              className="settings-field"
              aria-label={tr('Recovery code')}
              placeholder={tr('Paste the code')}
              value={recovery}
              spellCheck={false}
              onChange={(e) => setRecovery(e.target.value)}
            />
            <Button kind="secondary" disabled={!recovery.trim() || busy || !online} onClick={() => void recover()}>
              {tr('Use it')}
            </Button>
          </HStack>
        </ValueRow>
      </CardSection>

      <Dialog
        open={revealed !== null}
        title={tr('Backup recovery code')}
        message={`${tr(revealed?.notice ?? '')}\n\n${revealed?.key ?? ''}`}
        actions={revealed ? [{ title: 'Copy code', action: () => { if (revealed) window.codync.app.copy(revealed.key) } }] : []}
        onClose={() => setRevealed(null)}
      />
    </>
  )
}

function recordLine(record: BackupRecord, tr: (text: string) => string) {
  return `${new Date(record.createdAt).toLocaleString()} · ${formatSize(record.size)} · ${tr('encrypted')}`
}

function formatSize(bytes: number) {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}
