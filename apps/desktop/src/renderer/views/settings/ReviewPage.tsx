import { useEffect, useState } from 'react'
import { ARTIFACT_APPROVAL_LABELS, type ArtifactApproval, type ArtifactReviewItem } from '@shared/artifacts'
import { Button, CardSection, IconButton } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useModels } from '../../lib/observable'
import { useTr } from '../../lib/use-language'
import { useApp } from '../../store/context'
import type { BotStore } from '../../store/bot-store'
import { relativeTime } from '../thread/chat-items'
import { ReviewRoomSheet } from './ReviewRoomSheet'

/**
 * The review inbox (`reviewItems`): every artifact waiting for the user's look, across this app's computers, newest
 * first, with Approve and the review room (`ReviewRoomSheet`). A draft or an artifact in review shows here until it is approved; a new version sends an approved
 * one back here.
 */
export function ReviewPage() {
  const app = useApp()
  const tr = useTr()
  const stores = [...app.stores.values()].filter((store) => store.isLoopback)
  useModels(stores)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState<string | null>(null)
  const [room, setRoom] = useState<{ store: BotStore; item: ArtifactReviewItem } | null>(null)
  useEffect(() => {
    for (const store of stores) void store.ready().then((client) => store.artifacts.loadReview(client)).catch(() => {})
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [app])
  const approve = async (store: BotStore, item: ArtifactReviewItem, approval: ArtifactApproval = 'approved') => {
    setBusy(`${item.botId}/${item.artifactId}`)
    setError(null)
    try {
      await store.artifacts.approve(await store.ready(), item.botId, item.artifactId, approval)
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : String(failure))
    } finally {
      setBusy(null)
    }
  }
  const waiting = stores.reduce((total, store) => total + store.artifacts.review.length, 0)
  return (
    <VStack gap={12}>
      <CardSection title={tr('Artifacts to review')} footer={error ?? undefined}>
        <HStack gap={8}>
          <Text size="caption" tone="secondary" grow>
            {waiting ? tr('{count} waiting for your review').replace('{count}', String(waiting)) : tr('Nothing is waiting for your review.')}
          </Text>
          <IconButton title={tr('Refresh')} icon="arrow.clockwise" onClick={() => {
            for (const store of stores) void store.ready().then((client) => store.artifacts.loadReview(client)).catch(() => {})
          }} />
        </HStack>
        {stores.filter((store) => store.artifacts.review.length > 0).map((store) => (
          <VStack key={store.computer.id} gap={4}>
            <Text size="caption" tone="tertiary">{store.computer.name ?? store.hostName}</Text>
            {store.artifacts.review.map((item) => (
              <div key={`${item.botId}/${item.artifactId}`} className="settings-row">
                <VStack grow className="settings-stack">
                  <Text truncate>{item.title}</Text>
                  <Text size="caption" tone="secondary">
                    {item.author} · {tr(ARTIFACT_APPROVAL_LABELS[item.approval])} · {relativeTime.day(item.at)}
                  </Text>
                </VStack>
                <IconButton title={tr('Review room')} icon="eye" onClick={() => setRoom({ store, item })} />
                <Button kind="secondary" disabled={busy !== null} onClick={() => void approve(store, item, 'changes_requested')}>{tr('Request changes')}</Button>
                <Button kind="secondary" disabled={busy !== null} onClick={() => void approve(store, item, 'in_review')}>{tr('Send for review')}</Button>
                <Button kind="secondary" disabled={busy !== null} onClick={() => void approve(store, item)}>
                  {tr('Approve')}
                </Button>
              </div>
            ))}
          </VStack>
        ))}
      </CardSection>
      {room ? <ReviewRoomSheet store={room.store} item={room.item} onClose={() => setRoom(null)} /> : null}
    </VStack>
  )
}
