import { useEffect, useState } from 'react'
import { ARTIFACT_APPROVAL_LABELS, reviewCompareSummary, type ArtifactReviewItem, type ArtifactReviewRoom } from '@shared/artifacts'
import { Button, ChoicePicker, Spinner } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import type { BotStore } from '../../store/bot-store'
import { relativeTime } from '../thread/chat-items'

/**
 * The design review room (`artifactReviewRoom`): what this revision changed against a saved version, the comments left
 * on the page (answered by this revision or still open), and the verdict. Requesting changes sends the bot the open
 * comments and the note (`requestArtifactRevision`); its next revision comes back here in review.
 */
export function ReviewRoomSheet({ store, item, onClose }: { store: BotStore; item: ArtifactReviewItem; onClose: () => void }) {
  const tr = useTr()
  const [room, setRoom] = useState<ArtifactReviewRoom | null>(null)
  const [compareAt, setCompareAt] = useState<number | undefined>(undefined)
  const [note, setNote] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  useEffect(() => {
    let live = true
    setError(null)
    store.ready()
      .then((client) => {
        if (!client) throw new Error(tr('Connect to this computer to open the review room'))
        return client.artifactReviewRoom(item.botId, item.artifactId, compareAt)
      })
      .then((loaded) => { if (live) setRoom(loaded) })
      .catch((failure: unknown) => { if (live) setError(failure instanceof Error ? failure.message : String(failure)) })
    return () => { live = false }
  }, [store, item.botId, item.artifactId, compareAt, tr])
  const act = async (run: () => Promise<void>) => {
    setBusy(true)
    setError(null)
    try {
      await run()
      onClose()
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure))
    } finally {
      setBusy(false)
    }
  }
  const approve = () => act(async () => store.artifacts.approve(await store.ready(), item.botId, item.artifactId))
  const requestChanges = () => act(async () => store.artifacts.requestRevision(await store.ready(), item.botId, item.artifactId, note))
  return (
    <Sheet open onClose={onClose} width={620}>
      <SheetPage>
        <ModalHeader title={tr('Review room')} subtitle={item.title} onClose={onClose} closeTitle={tr('Close')} />
        <VStack gap={10} className="channel-sheet">
          {error ? <Text size="caption" tone="danger" role="alert">{error}</Text> : null}
          {!room ? (error ? null : <Spinner />) : (
            <>
              <HStack gap={8}>
                <Text size="callout" weight="semibold" grow>{tr(reviewCompareSummary(room.compare))}</Text>
                <Text size="caption" tone="secondary">{tr(ARTIFACT_APPROVAL_LABELS[room.artifact.approval ?? 'approved'])}</Text>
                {room.versions.length > 0 ? (
                  <ChoicePicker
                    selection={room.compare?.at ?? room.versions[0].at}
                    options={room.versions.map((version) => ({ id: version.at, label: relativeTime.day(version.at) }))}
                    onChange={(at) => setCompareAt(at)}
                  />
                ) : null}
              </HStack>
              {room.compare && !room.compare.identical ? (
                <VStack gap={2} className="outlined-card">
                  {room.compare.added.map((line, index) => <Text key={`a${index}`} size="caption" tone="added" mono>+ {line}</Text>)}
                  {room.compare.removed.map((line, index) => <Text key={`r${index}`} size="caption" tone="removed" mono>− {line}</Text>)}
                </VStack>
              ) : null}
              <Text size="callout" weight="semibold">{tr('Comments · {count} open').replace('{count}', String(room.openComments))}</Text>
              {room.comments.length === 0 ? (
                <Text size="caption" tone="secondary">{tr('No comments on this artifact yet.')}</Text>
              ) : room.comments.map((comment) => (
                <HStack key={comment.id} gap={8} className="outlined-card library-row">
                  <Icon name={comment.addressed ? 'checkmark.circle.fill' : 'circle'} size={14} color="var(--secondary)" />
                  <VStack gap={1} grow shrink>
                    <Text size="callout">{comment.text}</Text>
                    <Text size="caption2" tone="tertiary" truncate>{comment.selector} · {relativeTime.day(comment.at)}</Text>
                  </VStack>
                </HStack>
              ))}
              <textarea
                className="field-box"
                rows={3}
                value={note}
                maxLength={2000}
                placeholder={tr('What should change?')}
                aria-label={tr('What should change?')}
                onChange={(e) => setNote(e.target.value)}
              />
              <HStack gap={8} justify="flex-end">
                {busy ? <Spinner size={12} /> : null}
                <Button kind="secondary" disabled={busy || (!note.trim() && room.openComments === 0)} onClick={() => void requestChanges()}>
                  {tr('Request changes')}
                </Button>
                <Button disabled={busy} onClick={() => void approve()}>{tr('Approve')}</Button>
              </HStack>
            </>
          )}
        </VStack>
      </SheetPage>
    </Sheet>
  )
}
