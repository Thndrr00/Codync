import { useEffect, useState } from 'react'
import type { StudioProject } from '@shared/design'
import { Button, Spinner, ValueRow } from '../../components/Controls'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'

/** One project conversation as the studio lists it (`studioConversations`). */
interface StudioConversation {
  id?: string
  conversationId?: string
  title?: string
  name?: string
  subject?: string
  messageCount?: number
}

/** One comment as the studio sends it; builds differ in which keys they use. */
interface StudioComment {
  id?: string
  text?: string
  body?: string
  content?: string
  author?: string | { name?: string }
  user?: { name?: string }
  createdAt?: number | string
}

/**
 * Settings → OpenDesign → Projects → Files → Comments: the conversations of one studio project and
 * the comments pinned to the one chosen (`studioConversations`, `studioComments`). Read-only: the
 * studio window stays the place a comment is written or answered.
 */
export function StudioCommentsSheet({ project, onClose }: { project: StudioProject; onClose: () => void }) {
  const store = useStore()
  const tr = useTr()
  const [conversations, setConversations] = useState<StudioConversation[] | null>(null)
  const [selected, setSelected] = useState<StudioConversation | null>(null)
  const [comments, setComments] = useState<StudioComment[] | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)

  useEffect(() => {
    let alive = true
    void (async () => {
      try {
        const client = await store.ready()
        const answer = await client.call<{ conversations?: StudioConversation[] | { conversations?: StudioConversation[] } }>(
          'studioConversations',
          { projectId: project.id },
        )
        const list = Array.isArray(answer.conversations)
          ? answer.conversations
          : Array.isArray(answer.conversations?.conversations)
            ? answer.conversations.conversations
            : []
        if (alive) setConversations(list)
      } catch (e) {
        if (alive) setError(e instanceof Error ? e.message : String(e))
      }
    })()
    return () => {
      alive = false
    }
  }, [project.id, store])

  const open = async (conversation: StudioConversation) => {
    const id = conversation.id ?? conversation.conversationId
    if (!id) return
    setSelected(conversation)
    setComments(null)
    setError(null)
    setBusy(true)
    try {
      const client = await store.ready()
      const answer = await client.call<{ comments?: StudioComment[] }>('studioComments', {
        projectId: project.id,
        conversationId: id,
      })
      setComments(Array.isArray(answer.comments) ? answer.comments : [])
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Sheet open onClose={onClose} width={620} height={620}>
      <SheetPage>
        <ModalHeader icon="text.bubble" title={selected ? conversationTitle(selected, tr) : tr('Comments')} />
        <VStack gap={6} className="settings-stack">
          {selected ? (
            <HStack gap={6}>
              <Button
                kind="secondary"
                onClick={() => {
                  setSelected(null)
                  setComments(null)
                  setError(null)
                }}
              >
                {tr('← Conversations')}
              </Button>
              <Button
                kind="secondary"
                onClick={() => window.codync.app.copy(selected.id ?? selected.conversationId ?? '')}
              >
                {tr('Copy conversation ID')}
              </Button>
              <Button
                kind="secondary"
                disabled={!comments?.length}
                onClick={() =>
                  window.codync.app.copy(
                    (comments ?? [])
                      .map((comment) => `${commentAuthor(comment) || tr('Comment')}: ${commentText(comment)}`)
                      .join('\n'),
                  )
                }
              >
                {tr('Copy thread')}
              </Button>
            </HStack>
          ) : null}
          {error ? (
            <Text size="caption" tone="danger" className="selectable">
              {error}
            </Text>
          ) : null}
          {busy || (conversations === null && !error) ? (
            <HStack gap={8}>
              <Spinner size={12} />
              <Text tone="secondary">{tr('Checking…')}</Text>
            </HStack>
          ) : null}
          {selected ? (
            comments ? (
              comments.length ? (
                comments.map((comment, index) => (
                  <VStack key={comment.id ?? String(index)} gap={2}>
                    <Text size="caption" tone="secondary">
                      {[commentAuthor(comment), commentTime(comment)].filter(Boolean).join(' · ') || tr('Comment')}
                    </Text>
                    <Text className="selectable">{commentText(comment)}</Text>
                  </VStack>
                ))
              ) : (
                <Text tone="secondary">{tr('This conversation has no comments.')}</Text>
              )
            ) : null
          ) : conversations ? (
            conversations.length ? (
              conversations.map((conversation, index) => {
                const id = conversation.id ?? conversation.conversationId
                return (
                  <ValueRow
                    key={id ?? String(index)}
                    label={conversationTitle(conversation, tr)}
                    detail={
                      typeof conversation.messageCount === 'number'
                        ? tr('{count} messages').replace('{count}', String(conversation.messageCount))
                        : undefined
                    }
                  >
                    <Button kind="secondary" disabled={!id || busy} onClick={() => void open(conversation)}>
                      {tr('View')}
                    </Button>
                  </ValueRow>
                )
              })
            ) : (
              <Text tone="secondary">{tr('This project has no conversations yet.')}</Text>
            )
          ) : null}
        </VStack>
      </SheetPage>
    </Sheet>
  )
}

function conversationTitle(conversation: StudioConversation, tr: (text: string) => string): string {
  return conversation.title ?? conversation.name ?? conversation.subject ?? conversation.id ?? tr('Conversation')
}

function commentAuthor(comment: StudioComment): string {
  if (typeof comment.author === 'string') return comment.author
  return comment.author?.name ?? comment.user?.name ?? ''
}

function commentTime(comment: StudioComment): string {
  if (typeof comment.createdAt === 'number') return new Date(comment.createdAt).toLocaleString()
  if (typeof comment.createdAt === 'string') return comment.createdAt
  return ''
}

function commentText(comment: StudioComment): string {
  return comment.text ?? comment.body ?? comment.content ?? ''
}
