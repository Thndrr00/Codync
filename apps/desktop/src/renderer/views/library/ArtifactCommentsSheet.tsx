import { useEffect, useState } from 'react'
import type { Artifact, ArtifactComment } from '@shared/artifacts'
import { Button, Spinner } from '../../components/Controls'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { relativeTime } from '../thread/chat-items'
import '../bots/bots.css'

/**
 * An artifact's anchored comments (newest first): what to change at one node (a CSS selector) or on the page, and a box
 * to add one. The bot reads them as surgical edits (`read_artifact_comments`).
 */
export function ArtifactCommentsSheet({ artifact, onClose, initialSelector = '' }: { artifact: Artifact; onClose: () => void; initialSelector?: string }) {
  const tr = useTr()
  const store = useStore()
  const [comments, setComments] = useState<ArtifactComment[] | null>(null)
  const [text, setText] = useState('')
  const [selector, setSelector] = useState(initialSelector)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [reload, setReload] = useState(0)
  useEffect(() => {
    let live = true
    store.artifacts.comments(store.client, artifact.botId, artifact.id).then(
      (list) => live && (setComments(list), setError(null)),
      (e: unknown) => live && setError(e instanceof Error ? e.message : String(e)),
    )
    return () => {
      live = false
    }
  }, [store, store.client, artifact.botId, artifact.id, reload])
  const add = () => {
    if (!text.trim() || busy) return
    setBusy(true)
    store.artifacts.addComment(store.client, artifact.botId, artifact.id, selector.trim() || 'body', text.trim()).then(
      () => {
        setBusy(false)
        setText('')
        setSelector('')
        setError(null)
        setReload((n) => n + 1)
      },
      (e: unknown) => {
        setBusy(false)
        setError(e instanceof Error ? e.message : String(e))
      },
    )
  }
  return (
    <Sheet open onClose={onClose} width={580}>
      <SheetPage>
        <ModalHeader title={tr('Comments')} subtitle={artifact.title} onClose={onClose} closeTitle={tr('Close')} />
        <VStack gap={10} className="artifact-comments">
          {error ? <Text size="caption" tone="danger" role="alert">{error}</Text> : null}
          <VStack gap={8} className="artifact-comment-list">
            {comments === null ? (
              <Spinner size={16} />
            ) : comments.length === 0 ? (
              <Text size="callout" tone="secondary">{tr('No comments yet. Point at a node and say what to change.')}</Text>
            ) : (
              comments.map((comment) => (
                <VStack key={comment.id} gap={3} className="outlined-card artifact-comment">
                  <Text size="callout">{comment.text}</Text>
                  <HStack gap={8}>
                    <Text size="caption2" tone="tertiary" truncate grow className="artifact-comment-selector">{comment.selector}</Text>
                    <Text size="caption2" tone="tertiary">{relativeTime.short(comment.at)}</Text>
                  </HStack>
                </VStack>
              ))
            )}
          </VStack>
          <VStack gap={6} className="artifact-comment-add">
            <textarea
              className="field-box"
              rows={2}
              maxLength={4000}
              value={text}
              placeholder={tr('What to change here')}
              aria-label={tr('Comment')}
              onChange={(e) => setText(e.target.value)}
            />
            <input
              className="field-box"
              maxLength={500}
              value={selector}
              placeholder={tr('Selector (optional), e.g. #pricing .card')}
              aria-label={tr('Selector')}
              spellCheck={false}
              onChange={(e) => setSelector(e.target.value)}
            />
            <HStack justify="flex-end">
              <Button kind="secondary" disabled={busy || !text.trim()} onClick={add}>{busy ? tr('Adding…') : tr('Add comment')}</Button>
            </HStack>
          </VStack>
        </VStack>
      </SheetPage>
    </Sheet>
  )
}
