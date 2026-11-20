import { useEffect, useState } from 'react'
import type { Artifact, ArtifactOutline } from '@shared/artifacts'
import { Spinner } from '../../components/Controls'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'

/**
 * An artifact as a screen reader moves through it (`pageOutline`): its headings in order, the landmarks it offers and
 * how many images name themselves. Read by the host from the published HTML, so it describes the page, not a render.
 */
export function ArtifactOutlineSheet({ artifact, onClose }: { artifact: Artifact; onClose: () => void }) {
  const tr = useTr()
  const store = useStore()
  const [outline, setOutline] = useState<ArtifactOutline | null>(null)
  const [error, setError] = useState<string | null>(null)
  useEffect(() => {
    let live = true
    store.artifacts.outline(store.client, artifact.botId, artifact.id).then(
      (answer) => live && (setOutline(answer), setError(null)),
      (e: unknown) => live && setError(e instanceof Error ? e.message : String(e)),
    )
    return () => {
      live = false
    }
  }, [store, store.client, artifact.botId, artifact.id])
  return (
    <Sheet open onClose={onClose} width={560}>
      <SheetPage>
        <ModalHeader title={tr('Accessibility outline')} subtitle={artifact.title} onClose={onClose} closeTitle={tr('Close')} />
        {error ? (
          <Text size="caption" tone="danger" role="alert">{error}</Text>
        ) : outline === null ? (
          <Spinner size={16} />
        ) : (
          <VStack gap={16}>
            <VStack gap={6}>
              <Text size="caption" tone="secondary" weight="semibold">{tr('Headings')}</Text>
              {outline.headings.length === 0 ? (
                <Text size="callout" tone="secondary">{tr('No headings. Add them so the page has an outline.')}</Text>
              ) : (
                outline.headings.map((heading, index) => (
                  <HStack key={index} gap={8} style={{ paddingLeft: (heading.level - 1) * 14 }}>
                    <Text size="caption2" tone="tertiary" style={{ width: 18, flex: 'none' }}>{`H${heading.level}`}</Text>
                    <Text size="callout" grow truncate title={heading.text}>{heading.text || tr('(empty heading)')}</Text>
                    {heading.id ? <Text size="caption2" tone="tertiary" truncate>{`#${heading.id}`}</Text> : null}
                  </HStack>
                ))
              )}
            </VStack>
            <VStack gap={6}>
              <Text size="caption" tone="secondary" weight="semibold">{tr('Landmarks')}</Text>
              {outline.landmarks.length === 0 ? (
                <Text size="callout" tone="secondary">{tr('No landmarks. Use nav, main and footer so a reader can jump between regions.')}</Text>
              ) : (
                outline.landmarks.map((landmark, index) => (
                  <HStack key={index} gap={8}>
                    <Text size="callout" weight="medium" style={{ width: 104, flex: 'none' }}>{landmark.role}</Text>
                    <Text size="callout" tone={landmark.label ? 'text' : 'tertiary'} grow truncate>
                      {landmark.label || tr('(no label)')}
                    </Text>
                  </HStack>
                ))
              )}
            </VStack>
            <VStack gap={3}>
              <Text size="caption" tone="secondary" weight="semibold">{tr('Images')}</Text>
              <Text size="callout" tone={outline.images.missingAlt ? 'attention' : 'text'}>
                {outline.images.missingAlt
                  ? `${outline.images.total} ${tr('images')} · ${outline.images.missingAlt} ${tr('without alt text')}`
                  : `${outline.images.total} ${tr('images')} · ${tr('all named')}`}
              </Text>
            </VStack>
          </VStack>
        )}
      </SheetPage>
    </Sheet>
  )
}
