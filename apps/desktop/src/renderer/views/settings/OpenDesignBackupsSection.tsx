import { useEffect, useState } from 'react'
import type { OpenDesignBackups } from '@shared/design'
import { bytesText } from '@shared/health'
import { Button, CardSection, Spinner, ValueRow } from '../../components/Controls'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { backupLabel } from '../../lib/backup-label'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { errorText } from './parts'

/**
 * Settings → OpenDesign → Backups: the zips Codync writes before a managed update replaces the
 * studio's build, plus one the person asks for (`backupOpenDesign`). A running studio keeps writing
 * its database, so the card asks for it to be stopped before a manual backup.
 */
export function OpenDesignBackupsSection({ running }: { running: boolean }) {
  const store = useStore()
  const tr = useTr()
  const [backups, setBackups] = useState<OpenDesignBackups | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [notice, setNotice] = useState<string | null>(null)
  const [supported, setSupported] = useState(true)

  const fail = (e: unknown) => {
    const message = errorText(e)
    // An older host doesn't know the methods: the card stays out instead of showing a red error.
    if (/unknown method/i.test(message)) setSupported(false)
    else setError(message)
  }

  const load = () =>
    store.ready().then(async (client) => {
      setError(null)
      setNotice(null)
      try {
        setBackups(await client.call<OpenDesignBackups>('openDesignBackups', {}))
        setSupported(true)
      } catch (e) {
        fail(e)
      }
    })

  useEffect(() => {
    let alive = true
    void (async () => {
      try {
        const answer = await (await store.ready()).call<OpenDesignBackups>('openDesignBackups', {})
        if (alive) setBackups(answer)
      } catch (e) {
        if (alive) fail(e)
      }
    })()
    return () => {
      alive = false
    }
  }, [running, store])

  const backUp = () =>
    store.ready().then(async (client) => {
      setBusy(true)
      setError(null)
      setNotice(null)
      try {
        const answer = await client.call<OpenDesignBackups>('backupOpenDesign', {}, 300_000)
        setBackups(answer)
        const name = answer.created?.split(/[\\/]/).pop()
        setNotice(name ? tr('Saved {name}').replace('{name}', name) : tr('Backup saved.'))
      } catch (e) {
        fail(e)
      } finally {
        setBusy(false)
      }
    })

  const rows = backups?.backups ?? []
  if (!supported) return null

  return (
    <CardSection
      title="Backups"
      footer="Each managed update zips the studio's data folder before it switches builds. Five are kept; the oldest is removed after a new one."
    >
      {rows.length ? (
        rows.map((backup) => (
          <ValueRow
            key={backup.path}
            label={backupLabel(backup.name)}
            detail={[
              bytesText(backup.size),
              typeof backup.createdAt === 'number' ? new Date(backup.createdAt).toLocaleString() : null,
            ]
              .filter(Boolean)
              .join(' · ')}
          >
            <Button kind="secondary" onClick={() => window.codync.app.copy(backup.path)}>
              {tr('Copy path')}
            </Button>
          </ValueRow>
        ))
      ) : backups === null && !error ? (
        <HStack gap={8}>
          <Spinner size={12} />
          <Text tone="secondary">{tr('Checking…')}</Text>
        </HStack>
      ) : (
        <Text tone="secondary">
          {backups?.message ?? tr('No studio data has been backed up yet.')}
        </Text>
      )}
      <HStack gap={8}>
        <Button kind="secondary" disabled={busy || running} onClick={() => void backUp()}>
          {busy ? tr('Backing up…') : tr('Back up now')}
        </Button>
        <Button kind="secondary" disabled={busy || !backups?.path} onClick={() => window.codync.app.copy(backups?.path ?? '')}>
          {tr('Copy folder')}
        </Button>
        <Button kind="secondary" disabled={busy} onClick={() => void load()}>
          {tr('Refresh')}
        </Button>
        {busy ? <Spinner size={12} /> : null}
      </HStack>
      {running ? (
        <Text size="caption" tone="secondary">
          {tr('Stop OpenDesign to write a backup; a running studio keeps writing its database.')}
        </Text>
      ) : null}
      {notice ? <Text size="caption" tone="secondary">{notice}</Text> : null}
      {error ? (
        <Text size="footnote" tone="danger" className="fade-in">
          {error}
        </Text>
      ) : null}
    </CardSection>
  )
}
