import { useState } from 'react'
import type { Entry } from '@shared/models'
import { Button } from '../../components/Controls'
import { ModalHeader, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useStore } from '../../store/context'
import { QuoteRow } from './ChatRows'
import { quoteOf } from '@shared/models'
import './edit-message.css'

/**
 * Answers a message in a thread of its own (a branch seeded with it): the main chat keeps one line
 * for the thread, and when it closes the person gets one aggregated alert (`replyInThread`).
 */
export function ThreadReplySheet({ entry, close, onOpened }: { entry: Entry; close: () => void; onOpened?: (rootId: string) => void }) {
  const store = useStore()
  const [text, setText] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const send = async () => {
    if (busy || !text.trim()) return
    setBusy(true); setError(null)
    try {
      const { branch } = await store.replyInThread(entry.botId, entry.id, text.trim())
      onOpened?.(`branch:${branch.id}`)
      close()
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  return <SheetPage className="thread-reply-sheet">
    <ModalHeader title="Reply in a thread" subtitle="Kept apart from the chat; one alert when it closes" onClose={close} />
    <QuoteRow quote={quoteOf(entry)} />
    <textarea className="thread-reply-field" aria-label="Thread reply" rows={4} value={text} autoFocus
      placeholder="Write the reply…" onChange={(e) => setText(e.target.value)}
      onKeyDown={(e) => { if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) void send() }} />
    {error ? <Text tone="danger" role="alert">{error}</Text> : null}
    <HStack gap={8}>
      <Button disabled={busy || !text.trim()} onClick={() => void send()}>Reply in thread</Button>
      <Button kind="secondary" onClick={close}>Cancel</Button>
    </HStack>
  </SheetPage>
}
