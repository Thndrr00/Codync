import { useEffect } from 'react'
import { ARTIFACT_APPROVAL_LABELS, artifactApproval, artifactDeviceLabel, artifactSlides, type ArtifactCard as Card } from '@shared/artifacts'
import { Icon } from '../../components/Icon'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { useArtifactDevice } from './artifact-device'
import { ArtifactCardFrame } from './ArtifactDeviceFrame'
import { ArtifactFrame } from './ArtifactParts'

/**
 * An artifact in the chat (Grok Bot's artifact card): the top of its newest version over its title. Opens the artifact.
 * A deck's card shows its first slide and how many slides it has; the thumbnail takes the viewer's frame.
 */
export function ArtifactCard({ botId, card, open }: { botId: string; card: Card; open: () => void }) {
  const tr = useTr()
  const store = useStore()
  const [device] = useArtifactDevice()
  const artifact = store.artifacts.byId.get(card.id)
  const html = store.artifacts.html.get(card.id)
  const title = artifact?.title ?? card.title
  const deck = artifact ? artifactSlides(artifact) : card.kind === 'deck' ? (card.slides ?? []) : []
  const detail = deck.length ? `${tr('Deck')} · ${deck.length} ${tr(deck.length === 1 ? 'slide' : 'slides')}` : tr('Artifact')
  // A draft or an artifact in review says so on its card, under the title.
  const approval = artifactApproval(artifact ?? card)
  const review = approval === 'approved' ? null : tr(ARTIFACT_APPROVAL_LABELS[approval])
  const frame = device === 'none' ? null : artifactDeviceLabel(device)
  const newest = artifact?.updatedAt
  useEffect(() => store.artifacts.load(store.client, botId, card.id, card.updatedAt), [store, store.client, botId, card.id, card.updatedAt, newest])
  return (
    <button className="artifact-card" onClick={open} aria-label={`${title}, ${detail}${review ? `, ${review}` : ''}${frame ? `, ${frame}` : ''}`}>
      <div className={device === 'none' ? 'artifact-card-preview' : `artifact-card-preview framed ${device}`}>
        {html ? <ArtifactFrame id={card.id} html={html} title={title} preview reducedMotion={store.artifacts.reducedMotion} /> : null}
        <ArtifactCardFrame device={device} />
      </div>
      <HStack gap={12} className="artifact-card-footer">
        <Icon name="chart.bar.doc.horizontal" size={26} color="var(--secondary)" />
        <VStack shrink>
          <Text size="subheadline" weight="semibold" truncate>{title}</Text>
          <Text size="caption" tone="secondary">{detail}{review ? ` · ${review}` : ''}{frame ? ` · ${frame}` : ''}</Text>
        </VStack>
      </HStack>
    </button>
  )
}
