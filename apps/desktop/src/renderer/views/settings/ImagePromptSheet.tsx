import { useEffect, useState } from 'react'
import { Button, CardForm, CardSection, Spinner } from '../../components/Controls'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { ErrorText } from '../marketplace/pieces'
import { errorText } from './parts'
import { promptCategoryLabel, type DesignPrompt, type DesignPromptCatalog } from './image-prompts'

/**
 * The image prompt catalog in its own sheet, grouped by category: the aspect and the whole brief.
 * Copying one puts the text on the clipboard and closes; nothing is generated here.
 */
export function ImagePromptSheet({ open, onClose }: { open: boolean; onClose: () => void }) {
  const tr = useTr()
  const store = useStore()
  const [catalog, setCatalog] = useState<DesignPromptCatalog | null>(null)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    if (!open) return
    let live = true
    void (async () => {
      try {
        const answer = await (await store.ready()).call<DesignPromptCatalog>('designPrompts', {}, 30_000)
        if (live) setCatalog({ prompts: answer.prompts ?? [], categories: answer.categories ?? [] })
      } catch (e) {
        if (live) setError(errorText(e))
      }
    })()
    return () => {
      live = false
    }
  }, [open, store])

  const copy = async (prompt: DesignPrompt) => {
    try {
      await navigator.clipboard.writeText(prompt.prompt)
      onClose()
    } catch (e) {
      setError(errorText(e))
    }
  }

  const groups = catalog
    ? catalog.categories
      .map((category) => ({ category, prompts: catalog.prompts.filter((p) => p.category === category) }))
      .filter((group) => group.prompts.length > 0)
    : []

  return (
    <Sheet open={open} onClose={onClose} width={600} height={640}>
      <SheetPage>
        <ModalHeader icon="photo" title={tr('Image prompts')} />
        <CardForm>
          {!catalog && !error ? (
            <CardSection>
              <HStack gap={8}><Spinner /><Text tone="secondary">{tr('Reading the catalog…')}</Text></HStack>
            </CardSection>
          ) : null}
          {groups.map((group) => (
            <CardSection key={group.category} title={tr(promptCategoryLabel(group.category))}>
              {group.prompts.map((prompt) => (
                <VStack key={prompt.id} gap={6} className="settings-stack">
                  <HStack gap={8} align="center">
                    <Text weight="medium" tone="text">{prompt.name}</Text>
                    <Text size="caption" tone="tertiary">{prompt.aspect}</Text>
                    <Spacer />
                    <Button kind="secondary" onClick={() => void copy(prompt)}>{tr('Copy')}</Button>
                  </HStack>
                  <Text size="subheadline" tone="secondary">{prompt.prompt}</Text>
                </VStack>
              ))}
            </CardSection>
          ))}
          {catalog && !groups.length ? (
            <CardSection><Text tone="secondary">{tr('The catalog is empty.')}</Text></CardSection>
          ) : null}
          {error ? <CardSection><ErrorText text={error} /></CardSection> : null}
        </CardForm>
      </SheetPage>
    </Sheet>
  )
}
