import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import { isWorkingIn, type Entry } from '@shared/models'
import { Button } from '../../components/Controls'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useStore } from '../../store/context'
import { branchStateLabel, branchThread, branchIsOpen, type Branch } from '../../lib/branches'
import { avatarColor } from '../../lib/theme'
import { UpdateNeededCard } from '../UpdateNeededCard'
import { buildChat, rowIn, useArrivals } from './chat-items'
import { ChatRow } from './ChatRows'
import { ForwardSheet } from './ForwardSheet'
import { WorkingIndicator } from './WorkingIndicator'
import { workingSteps } from './trace-turns'
import { Composer } from './Composer'
import { TraceView } from './TraceView'

/**
 * A document's own conversation (`doc:<id>`) or a branch's (`branch:<id>`): the bot answers in a session of
 * its own, kept out of the chat (the chat itself has no threads; a message there replies to another).
 */
export function RepliesView({ botId, rootId, close, documentTitle, branch, onBranch }: {
  botId: string; rootId: string; close: () => void; documentTitle?: string
  /** The branch this conversation belongs to; nil for a document's conversation. */
  branch?: Branch
  /** A branch changed state (brought back, archived, reopened) in its own conversation. */
  onBranch?: (branch: Branch) => void
}) {
  const store = useStore()
  const chat = store.bots.get(botId) ?? null
  const replies = store.allEntries(botId).filter((e) => e.threadId === rootId)
  const live = !!chat && isWorkingIn(chat, botId, rootId) && !store.isOffline
  const items = buildChat(replies)
  const arrivals = useArrivals([...items.map((i) => i.id), ...(live ? ['working'] : [])], true)
  const [showTrace, setShowTrace] = useState(false)
  const [forwardEntry, setForwardEntry] = useState<Entry | null>(null)
  const [loading, setLoading] = useState(true)
  const [loadError, setLoadError] = useState<string | null>(null)
  const [retry, setRetry] = useState(0)
  const [busy, setBusy] = useState(false)
  const [changeError, setChangeError] = useState<string | null>(null)
  const scroller = useRef<HTMLDivElement>(null)

  useEffect(() => {
    let active = true
    setLoading(true); setLoadError(null)
    void store.loadThread(botId, rootId).catch((error: unknown) => {
      if (active) setLoadError(error instanceof Error ? error.message : String(error))
    }).finally(() => { if (active) setLoading(false) })
    return () => { active = false }
  }, [store, botId, rootId, store.connection.kind, retry])

  useLayoutEffect(() => {
    const el = scroller.current
    if (el) el.scrollTop = el.scrollHeight
  }, [replies.length, replies[replies.length - 1]?.data.text, live])

  const openTrace = () => setShowTrace(true)
  const change = async (action: 'merge' | 'archive' | 'reopen') => {
    if (!branch || busy) return
    setBusy(true); setChangeError(null)
    try {
      onBranch?.(await store.updateBranch(botId, branch.id, action))
    } catch (error) {
      setChangeError(error instanceof Error ? error.message : String(error))
    } finally {
      setBusy(false)
    }
  }
  const title = branch ? `Branch · ${branch.name}` : documentTitle ? 'Document conversation' : 'Thread'
  return (
    <SheetPage>
      <ModalHeader title={title} subtitle={branch ? [branchStateLabel[branch.state], chat?.name].filter(Boolean).join(' · ') : [documentTitle, chat?.name].filter(Boolean).join(' · ')} onClose={close}
        closeTitle={branch ? 'Close branch' : documentTitle ? 'Close document conversation' : 'Close thread'} />
      <div className="thread-hairline" />
      {branch ? <HStack gap={8} className="branch-conversation-actions">
        <span className="branch-dot" style={{ background: avatarColor(branch.color) }} aria-hidden />
        {branch.state === 'open' || branch.state === 'working' || branch.state === 'waiting'
          ? <><Button kind="secondary" disabled={busy || !branchIsOpen(branch)} onClick={() => void change('merge')}>Bring changes back</Button>
            <Button kind="secondary" disabled={busy} onClick={() => void change('archive')}>Archive</Button></>
          : <><Text tone="secondary" grow>{branch.summary || `This branch is ${branchStateLabel[branch.state].toLowerCase()}.`}</Text>
            <Button kind="secondary" disabled={busy} onClick={() => void change('reopen')}>Reopen</Button></>}
      </HStack> : null}
      {changeError ? <Text tone="danger" role="alert">{changeError}</Text> : null}
      <div ref={scroller} className="thread-scroll">
        <div className="replies-content">
          {loading && <Text as="div" tone="secondary" role="status">Loading conversation…</Text>}
          {loadError && <div role="alert"><Text as="div" tone="danger">{loadError}</Text><Button kind="secondary" onClick={() => setRetry((n) => n + 1)}>Retry loading conversation</Button></div>}
          {!loading && !loadError && !items.length && !live && <Text as="div" tone="secondary">{branch
            ? 'This branch starts from the main chat. Send it a note to begin.'
            : 'Ask this bot about the saved document. This page has its own conversation.'}</Text>}
          {items.map((item) =>
            item.kind === 'entry' ? (
              <div key={item.id} className={arrivals.has(item.id) ? rowIn(item) : undefined}>
                <ChatRow entry={item.entry} groupStart={item.groupStart} chat={chat} openTrace={openTrace} onForward={store.mismatch ? undefined : setForwardEntry} />
              </div>
            ) : null,
          )}
          {chat && live ? (
            <div className={arrivals.has('working') ? 'chat-working row-in' : 'chat-working'}>
              <WorkingIndicator bot={chat} steps={workingSteps(replies)} />
            </div>
          ) : null}
          <div className="chat-end" />
        </div>
      </div>
      <div className="replies-composer">
        {store.mismatch ? (
          <div className="composer-update-needed">
            <UpdateNeededCard />
          </div>
        ) : branch && !branchIsOpen(branch) ? (
          <Text as="div" tone="secondary" className="branch-closed-note">
            {branch.state === 'merged' ? 'This branch came back to the main chat. Reopen it to keep working.' : 'This branch is archived. Reopen it to keep working.'}
          </Text>
        ) : (
          <Composer botId={botId} thread={branch ? branchThread(branch.id) : rootId} />
        )}
      </div>
      <Sheet open={showTrace} onClose={() => setShowTrace(false)} width={620} height={560}>
        <TraceView botId={botId} thread={rootId} />
      </Sheet>
      <Sheet open={forwardEntry !== null} onClose={() => setForwardEntry(null)} width={420} height={520}>
        {forwardEntry ? <ForwardSheet entry={forwardEntry} close={() => setForwardEntry(null)} /> : null}
      </Sheet>
    </SheetPage>
  )
}
