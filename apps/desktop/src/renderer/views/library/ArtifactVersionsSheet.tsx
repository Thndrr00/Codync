import { useEffect, useState } from 'react'
import type { Artifact, ArtifactVersion } from '@shared/artifacts'
import { Button, Spinner } from '../../components/Controls'
import { Dialog, ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { byteCount } from '../thread/Attachments'
import { relativeTime } from '../thread/chat-items'

/**
 * An artifact's saved versions (Grok Bot's version history), newest first: each publish keeps the HTML it replaced,
 * so the user can go back (and forward again, since restoring saves what it replaced). Restoring asks first.
 */
export function ArtifactVersionsSheet({ artifact, onClose, onRestored }: { artifact: Artifact; onClose: () => void; onRestored?: () => void }) {
  const tr = useTr()
  const store = useStore()
  const [versions, setVersions] = useState<ArtifactVersion[] | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [restoring, setRestoring] = useState<ArtifactVersion | null>(null)
  const [busy, setBusy] = useState(false)
  const [reload, setReload] = useState(0)
  useEffect(() => {
    let live = true
    store.artifacts.versions(store.client, artifact.botId, artifact.id).then(
      (list) => live && (setVersions(list), setError(null)),
      (e: unknown) => live && setError(e instanceof Error ? e.message : String(e)),
    )
    return () => {
      live = false
    }
  }, [store, store.client, artifact.botId, artifact.id, reload])
  const restore = () => {
    const target = restoring
    if (!target) return
    setBusy(true)
    store.artifacts.restore(store.client, artifact.botId, artifact.id, target.at).then(
      () => {
        setBusy(false)
        setRestoring(null)
        setError(null)
        // The restored state is a new version itself, so the list is read again.
        setReload((n) => n + 1)
        onRestored?.()
      },
      (e: unknown) => {
        setBusy(false)
        setRestoring(null)
        setError(e instanceof Error ? e.message : String(e))
      },
    )
  }
  return (
    <Sheet open onClose={onClose} width={560}>
      <SheetPage>
        <ModalHeader title={tr('Versions')} subtitle={artifact.title} onClose={onClose} closeTitle={tr('Close')} />
        <VStack gap={8} className="channel-sheet">
          {error ? <Text size="caption" tone="danger" role="alert">{error}</Text> : null}
          {versions === null ? (
            <Spinner size={16} />
          ) : versions.length === 0 ? (
            <Text size="callout" tone="secondary">{tr('No earlier versions yet. Each publish keeps the one it replaces.')}</Text>
          ) : (
            versions.map((version) => (
              <HStack key={version.at} gap={10} className="outlined-card library-row">
                <VStack gap={1} grow shrink>
                  <Text size="callout" weight="medium" truncate title={version.title}>{version.title}</Text>
                  <Text size="caption2" tone="tertiary" truncate>{`${relativeTime.short(version.at)} · ${byteCount(version.size)}`}</Text>
                </VStack>
                <Button kind="secondary" disabled={busy} onClick={() => setRestoring(version)}>{tr('Restore')}</Button>
              </HStack>
            ))
          )}
        </VStack>
      </SheetPage>
      <Dialog
        open={restoring !== null}
        title={tr('Restore this version?')}
        message={tr('The version shown now is kept as a version too, so this can be undone.')}
        onClose={() => setRestoring(null)}
        actions={[{ title: 'Restore', action: restore }]}
      />
    </Sheet>
  )
}
