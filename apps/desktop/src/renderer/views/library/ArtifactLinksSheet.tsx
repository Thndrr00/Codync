import { useEffect, useState } from 'react'
import type { Artifact, ArtifactLinkCheck } from '@shared/artifacts'
import { Button, Spinner } from '../../components/Controls'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'

/**
 * An artifact's links as the network answers them (`checkLinks`): the host probes each absolute http(s) `href` and
 * `src` under its egress policy and reports the ones that don't answer. The page is never opened in a browser.
 */
export function ArtifactLinksSheet({ artifact, onClose }: { artifact: Artifact; onClose: () => void }) {
  const tr = useTr()
  const store = useStore()
  const [check, setCheck] = useState<ArtifactLinkCheck | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [round, setRound] = useState(0)
  useEffect(() => {
    let live = true
    setCheck(null)
    setError(null)
    store.artifacts.links(store.client, artifact.botId, artifact.id).then(
      (answer) => live && setCheck(answer),
      (e: unknown) => live && setError(e instanceof Error ? e.message : String(e)),
    )
    return () => {
      live = false
    }
  }, [store, store.client, artifact.botId, artifact.id, round])
  return (
    <Sheet open onClose={onClose} width={580}>
      <SheetPage>
        <ModalHeader title={tr('Check links')} subtitle={artifact.title} onClose={onClose} closeTitle={tr('Close')} />
        {error ? (
          <VStack gap={10}>
            <Text size="caption" tone="danger" role="alert">{error}</Text>
            <HStack justify="flex-end">
              <Button kind="secondary" onClick={() => setRound((n) => n + 1)}>{tr('Try again')}</Button>
            </HStack>
          </VStack>
        ) : check === null ? (
          <HStack gap={8}>
            <Spinner size={16} />
            <Text size="callout" tone="secondary">{tr('Checking the links…')}</Text>
          </HStack>
        ) : (
          <VStack gap={10}>
            {check.ok ? (
              <Text size="callout" tone="secondary">
                {check.checked === 0 ? tr('This artifact has no links to check.') : `${tr('Every link answers')} · ${check.checked} ${tr('checked')}`}
              </Text>
            ) : (
              <>
                <Text size="callout" tone="danger">{`${check.broken.length} ${tr(check.broken.length === 1 ? 'link is broken' : 'links are broken')}`}</Text>
                {check.broken.map((link) => (
                  <HStack key={link.url} gap={10} className="outlined-card library-row">
                    <VStack gap={1} grow shrink>
                      <Text size="callout" truncate title={link.url}>{link.url}</Text>
                      <Text size="caption2" tone="tertiary">{link.status === 0 ? tr('No answer') : `${tr('Status')} ${link.status}`}</Text>
                    </VStack>
                  </HStack>
                ))}
              </>
            )}
            {check.truncated ? (
              <Text size="caption2" tone="tertiary">{tr('Only the first 20 links are checked.')}</Text>
            ) : null}
            <HStack justify="flex-end">
              <Button kind="secondary" onClick={() => setRound((n) => n + 1)}>{tr('Check again')}</Button>
            </HStack>
          </VStack>
        )}
      </SheetPage>
    </Sheet>
  )
}
