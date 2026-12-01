import { useEffect, useState } from 'react'
import type { Artifact, ArtifactVersion } from '@shared/artifacts'
import { Button, ChoicePicker, Spinner } from '../../components/Controls'
import { Dialog, ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { diffCounts, lineDiff, type DiffRow } from '../../lib/line-diff'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { byteCount } from '../thread/Attachments'
import { relativeTime } from '../thread/chat-items'

/**
 * An artifact's saved versions (Grok Bot's version history), newest first: each publish keeps the HTML it replaced,
 * so the user can go back (and forward again, since restoring saves what it replaced). Restoring asks first, and any
 * two versions (or a version and the one shown) can be compared side by side.
 */
export function ArtifactVersionsSheet({ artifact, onClose, onRestored }: { artifact: Artifact; onClose: () => void; onRestored?: () => void }) {
  const tr = useTr()
  const store = useStore()
  const [versions, setVersions] = useState<ArtifactVersion[] | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [restoring, setRestoring] = useState<ArtifactVersion | null>(null)
  const [busy, setBusy] = useState(false)
  const [reload, setReload] = useState(0)
  // Two sides of the diff: 0 is the version shown now, another number is a saved version's `at`.
  const [comparing, setComparing] = useState(false)
  const [leftAt, setLeftAt] = useState(0)
  const [rightAt, setRightAt] = useState(0)
  const [diff, setDiff] = useState<{ rows: DiffRow[]; truncated: boolean } | null>(null)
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
  useEffect(() => {
    if (!comparing) return
    let live = true
    setDiff(null)
    setError(null)
    const read = (at: number) =>
      at === 0
        ? store.artifacts.newestHTML(store.client, artifact)
        : store.artifacts.versionHTML(store.client, artifact.botId, artifact.id, at)
    Promise.all([read(leftAt), read(rightAt)]).then(
      ([before, after]) => live && setDiff(lineDiff(before, after)),
      (e: unknown) => live && setError(e instanceof Error ? e.message : String(e)),
    )
    return () => {
      live = false
    }
  }, [comparing, leftAt, rightAt, store, store.client, artifact.botId, artifact.id])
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
  const choices = [
    { id: 0, label: tr('Version shown now') },
    ...(versions ?? []).map((version) => ({ id: version.at, label: `${relativeTime.short(version.at)} · ${version.title}` })),
  ]
  const counts = diff ? diffCounts(diff.rows) : null
  return (
    <Sheet open onClose={onClose} width={comparing ? 1040 : 560}>
      <SheetPage>
        <ModalHeader
          title={comparing ? tr('Compare versions') : tr('Versions')}
          subtitle={artifact.title}
          onClose={comparing ? () => setComparing(false) : onClose}
          closeTitle={tr(comparing ? 'Back to versions' : 'Close')}
        />
        <VStack gap={8} className="channel-sheet">
          {error ? <Text size="caption" tone="danger" role="alert">{error}</Text> : null}
          {comparing ? (
            <VStack gap={10} className="version-diff">
              <HStack gap={10} wrap>
                <Text size="caption" tone="secondary">{tr('Before')}</Text>
                <ChoicePicker selection={leftAt} options={choices} onChange={setLeftAt} />
                <Text size="caption" tone="secondary">{tr('After')}</Text>
                <ChoicePicker selection={rightAt} options={choices} onChange={setRightAt} />
                {counts ? (
                  <Text size="caption2" tone="tertiary">
                    {`+${counts.added} · −${counts.removed}` + (counts.changed ? ` · ${counts.changed} ${tr('changed')}` : '')}
                  </Text>
                ) : null}
              </HStack>
              {diff === null ? (
                <Spinner size={16} />
              ) : (
                <div className="version-diff-scroll" role="table" aria-label={tr('Version differences')}>
                  {diff.truncated ? <Text size="caption2" tone="tertiary" className="version-diff-note">{tr('Large documents: the two ends and the first changed lines are compared.')}</Text> : null}
                  {diff.rows.map((row, index) => (
                    <div key={index} className={`version-diff-row ${row.kind}`} role="row">
                      <span className="version-diff-number" aria-hidden="true">{row.left ?? ''}</span>
                      <span className="version-diff-text">{row.leftText ?? ''}</span>
                      <span className="version-diff-number" aria-hidden="true">{row.right ?? ''}</span>
                      <span className="version-diff-text">{row.rightText ?? ''}</span>
                    </div>
                  ))}
                </div>
              )}
            </VStack>
          ) : versions === null ? (
            <Spinner size={16} />
          ) : versions.length === 0 ? (
            <Text size="callout" tone="secondary">{tr('No earlier versions yet. Each publish keeps the one it replaces.')}</Text>
          ) : (
            versions.map((version) => (
              <HStack key={version.at} gap={10} className="outlined-card library-row">
                <VStack gap={1} grow shrink>
                  <Text size="callout" weight="medium" truncate title={version.title}>{version.title}</Text>
                  <Text size="caption2" tone="tertiary" truncate>{`${relativeTime.short(version.at)} · ${byteCount(version.size)}${version.turn ? ` · ${tr('Turn {n}').replace('{n}', String(version.turn))}` : ''}`}</Text>
                </VStack>
                <Button kind="secondary" onClick={() => { setLeftAt(version.at); setRightAt(0); setComparing(true) }}>{tr('Compare')}</Button>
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
