import { useEffect, useState } from 'react'
import type { ComfyBackup, ComfyState, ComfyUpdate } from '@shared/models'
import { Button, CardSection, Spinner, ValueRow } from '../../components/Controls'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { errorText } from './parts'

/** ComfyUI's own updates: a backup of the person's workflows first, then a fast-forward of the checkout. */
export function ComfyUpdateSection({
  live,
  online,
  onLive,
  onError,
}: {
  live: ComfyState | null
  online: boolean
  onLive: (state: ComfyState) => void
  onError: (message: string | null) => void
}) {
  const store = useStore()
  const tr = useTr()
  const [update, setUpdate] = useState<ComfyUpdate | null>(null)
  const [backups, setBackups] = useState<ComfyBackup[]>([])
  const [busy, setBusy] = useState(false)
  const [note, setNote] = useState<string | null>(null)

  const load = () =>
    store.ready().then(async (client) => {
      try {
        const [info, list] = await Promise.all([
          client.call<ComfyUpdate>('comfyUpdate', {}, 30_000),
          client.call<{ backups: ComfyBackup[] }>('comfyBackups', {}, 20_000),
        ])
        setUpdate(info)
        setBackups(list.backups)
      } catch (e) {
        onError(errorText(e))
      }
    })

  useEffect(() => {
    if (!online) return
    void load()
  }, [online, live?.path])

  const act = (method: string, body: object, timeout = 30_000) =>
    store.ready().then(async (client) => {
      setBusy(true)
      onError(null)
      setNote(null)
      try {
        const next = await client.call<ComfyUpdate>(method, body, timeout)
        setUpdate(next)
        onLive(await client.call<ComfyState>('comfyStatus', {}, 20_000))
        await load()
        if (method === 'backupComfy') setNote(tr('Backup written.'))
        if (method === 'comfyUpdateApply') setNote(tr('ComfyUI updated and restarted.'))
        if (method === 'comfyRollback') setNote(tr('ComfyUI returned to the previous commit and restarted.'))
      } catch (e) {
        onError(errorText(e))
      } finally {
        setBusy(false)
      }
    })

  const backup = () => {
    setBusy(true)
    onError(null)
    void store
      .ready()
      .then((client) => client.call<{ backups: ComfyBackup[]; created?: string | null }>('backupComfy', {}, 120_000))
      .then(async (answer) => {
        setBackups(answer.backups)
        setNote(answer.created ? tr('Backup written.') : tr('ComfyUI has no user folder to back up yet.'))
        setUpdate(await clientCall(store, 'comfyUpdate'))
      })
      .catch((e) => onError(errorText(e)))
      .finally(() => setBusy(false))
  }

  return (
    <CardSection
      title="Updates and backups"
      footer="A backup keeps user workflows, settings and extra_model_paths.yaml, never models. Updates fast-forward the checkout's git upstream."
    >
      <ValueRow label="Checkout" detail={update?.message ?? (update?.installed ? `${update.installed} → ${update.latest}` : tr('Reading…'))} />
      {update?.upstream ? <ValueRow label="Upstream" detail={update.upstream} /> : null}
      {update?.updateAvailable ? <Text size="caption" tone="secondary">{tr('A newer commit is on the upstream.')}</Text> : null}
      {backups[0] ? (
        <ValueRow label="Last backup" detail={`${backups[0].name} · ${size(backups[0].size)}`} />
      ) : (
        <Text size="caption" tone="secondary">{tr('No backup yet.')}</Text>
      )}
      <HStack gap={6} wrap>
        <Button kind="secondary" disabled={busy || !online || !live?.path} onClick={() => void act('comfyUpdateCheck', {}, 120_000)}>
          {tr('Check for updates')}
        </Button>
        <Button disabled={busy || !online || !update?.manageable || !update.updateAvailable} onClick={() => void act('comfyUpdateApply', {}, 10 * 60_000)}>
          {tr('Update now')}
        </Button>
        <Button kind="secondary" disabled={busy || !online || !update?.previous} onClick={() => void act('comfyRollback', {}, 10 * 60_000)}>
          {tr('Roll back')}
        </Button>
        <Button kind="secondary" disabled={busy || !online || !live?.path} onClick={backup}>
          {tr('Back up now')}
        </Button>
      </HStack>
      {note ? <Text size="footnote" tone="secondary" className="fade-in">{note}</Text> : null}
      {busy ? (
        <HStack gap={8}>
          <Spinner size={13} />
          <Text size="caption" tone="secondary">{tr('Working…')}</Text>
        </HStack>
      ) : null}
    </CardSection>
  )
}

async function clientCall(store: ReturnType<typeof useStore>, method: string): Promise<ComfyUpdate> {
  const client = await store.ready()
  return client.call<ComfyUpdate>(method, {}, 30_000)
}

function size(bytes: number): string {
  if (bytes >= 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`
  if (bytes >= 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  if (bytes >= 1024) return `${Math.round(bytes / 1024)} KB`
  return `${bytes} B`
}
