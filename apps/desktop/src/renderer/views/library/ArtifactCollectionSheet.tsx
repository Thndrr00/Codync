import { useState } from 'react'
import type { Artifact, ArtifactCollection } from '@shared/artifacts'
import { Button, Spinner } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'

/**
 * Picking the collections an artifact belongs to (`setCollection`): each row adds or removes it, and a new
 * collection starts with it. Each change is saved at once, so closing the sheet keeps what the user did.
 */
export function ArtifactCollectionSheet({ artifact, botId, collections, onClose, onSaved }: {
  artifact: Artifact
  /** The chat whose collections these are (a group's own, even for a member's artifact). */
  botId: string
  collections: ArtifactCollection[]
  onClose: () => void
  onSaved: (collections: ArtifactCollection[]) => void
}) {
  const tr = useTr()
  const store = useStore()
  const [name, setName] = useState('')
  const [busy, setBusy] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)
  const save = (collection: ArtifactCollection, ids: string[]) => {
    setBusy(collection.name)
    setError(null)
    store.artifacts.setCollection(store.client, botId, collection.name, ids).then(
      (list) => {
        setBusy(null)
        onSaved(list)
      },
      (e: unknown) => {
        setBusy(null)
        setError(e instanceof Error ? e.message : String(e))
      },
    )
  }
  const create = () => {
    const chosen = name.trim()
    if (!chosen || busy) return
    setBusy(chosen)
    setError(null)
    store.artifacts.setCollection(store.client, botId, chosen, [artifact.id]).then(
      (list) => {
        setBusy(null)
        setName('')
        onSaved(list)
      },
      (e: unknown) => {
        setBusy(null)
        setError(e instanceof Error ? e.message : String(e))
      },
    )
  }
  return (
    <Sheet open onClose={onClose} width={520}>
      <SheetPage>
        <ModalHeader title={tr('Collections')} subtitle={artifact.title} onClose={onClose} closeTitle={tr('Close')} />
        <VStack gap={8} className="channel-sheet">
          {error ? <Text size="caption" tone="danger" role="alert">{error}</Text> : null}
          {collections.length === 0 ? (
            <Text size="callout" tone="secondary">{tr('No collections yet. Name one below to keep this artifact in it.')}</Text>
          ) : (
            collections.map((collection) => {
              const included = collection.artifactIds.includes(artifact.id)
              const ids = collection.rules ? [] : included ? collection.artifactIds.filter((id) => id !== artifact.id) : [artifact.id, ...collection.artifactIds]
              return (
                <HStack key={collection.name} gap={10} className="outlined-card library-row">
                  <Icon name={included ? 'checkmark.circle.fill' : 'rectangle.stack'} size={16} color="var(--secondary)" />
                  <VStack gap={1} grow shrink>
                    <Text size="callout" truncate>{collection.name}</Text>
                    <Text size="caption2" tone="tertiary">{collection.rules ?? `${collection.artifactIds.length} ${tr('artifacts')}`}</Text>
                  </VStack>
                  {busy === collection.name ? <Spinner size={12} /> : null}
                  <Button kind="secondary" disabled={busy !== null} onClick={() => save(collection, ids)}>
                    {collection.rules ? tr('Delete') : included ? tr('Remove') : tr('Add')}
                  </Button>
                </HStack>
              )
            })
          )}
          <VStack gap={6} className="artifact-comment-add">
            <input
              className="field-box"
              value={name}
              maxLength={1063}
              placeholder={tr('Name | state:in_review kind:page')}
              aria-label={tr('New collection')}
              onChange={(e) => setName(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter') create()
              }}
            />
            <HStack justify="flex-end">
              <Button kind="secondary" disabled={busy !== null || !name.trim()} onClick={create}>{tr('Create')}</Button>
            </HStack>
          </VStack>
        </VStack>
      </SheetPage>
    </Sheet>
  )
}
