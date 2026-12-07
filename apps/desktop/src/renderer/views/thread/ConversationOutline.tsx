import { useEffect, useState } from 'react'
import { Button, ChipChoice, SearchField } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { ModalHeader, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { outlineDuration, outlineIcon, outlineMatches, type Outline, type OutlineTurn } from '../../lib/outline'
import { useStore } from '../../store/context'
import { relativeTime } from './chat-items'
import './outline.css'

type Filter = 'all' | 'tools' | 'artifacts' | 'approvals' | 'errors'

/**
 * The conversation's turn map: what each turn asked, the tools and artifacts it used, approvals and errors
 * it hit, and how long it took. A row jumps to that turn in the chat.
 */
export function ConversationOutline({ botId, thread = null, close, jump }: {
  botId: string
  thread?: string | null
  close: () => void
  /** Scrolls the chat to a turn's first entry; absent when the outline has no transcript behind it. */
  jump?: (entryId: string) => void
}) {
  const store = useStore()
  const [outline, setOutline] = useState<Outline | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [filter, setFilter] = useState<Filter>('all')
  const [query, setQuery] = useState('')
  const [folded, setFolded] = useState<Set<number>>(new Set())
  const [retry, setRetry] = useState(0)
  const entries = store.allEntries(botId).length

  useEffect(() => {
    let active = true
    setError(null)
    void store.outline(botId, thread).then((next) => { if (active) setOutline(next) })
      .catch((e: unknown) => { if (active) setError(e instanceof Error ? e.message : String(e)) })
    return () => { active = false }
  }, [store, botId, thread, entries, retry])
  useEffect(() => {
    const running = outline?.turns.find((turn) => turn.status === 'working')
    if (running) setFolded((list) => { const next = new Set(list); next.delete(running.turn); return next })
  }, [outline])

  const turns = (outline?.turns ?? []).filter((turn) => (filter === 'all'
    || (filter === 'tools' && turn.tools.length > 0)
    || (filter === 'artifacts' && turn.artifacts.length > 0)
    || (filter === 'approvals' && turn.approvals > 0)
    || (filter === 'errors' && turn.errors.length > 0)) && outlineMatches(turn, query))
  const totals = outline?.totals
  return <SheetPage>
    <ModalHeader title="Conversation outline" subtitle={totals ? `${totals.turns} turns · ${outlineDuration(totals.durationMs)} · ${totals.tools} tools` : undefined} onClose={close} />
    <VStack gap={12} className="outline">
      <SearchField value={query} onChange={setQuery} prompt="Search turns, tools, artifacts and errors" />
      <ChipChoice label="Show" selection={filter} onChange={setFilter} options={[
        { id: 'all' as const, label: 'All' }, { id: 'tools' as const, label: 'Tools' },
        { id: 'artifacts' as const, label: 'Artifacts' }, { id: 'approvals' as const, label: 'Approvals' },
        { id: 'errors' as const, label: 'Errors' },
      ]} />
      {totals ? <HStack gap={12} className="outline-totals">
        <Text size="caption" tone="secondary">{`${totals.turns} turns`}</Text>
        <Text size="caption" tone="secondary">{`${outlineDuration(totals.durationMs)} spent`}</Text>
        <Text size="caption" tone="secondary">{`${totals.artifacts} artifacts`}</Text>
        <Text size="caption" tone="secondary">{`${totals.approvals} approvals`}</Text>
        {totals.errors ? <Text size="caption" tone="danger">{`${totals.errors} errors`}</Text> : null}
      </HStack> : null}
      {error ? <HStack gap={8}><Text tone="danger" grow>{error}</Text><Button kind="secondary" onClick={() => setRetry((n) => n + 1)}>Retry</Button></HStack> : null}
      {!outline && !error ? <Text tone="secondary" role="status">Mapping the conversation…</Text> : null}
      {outline && !turns.length ? <Text tone="secondary">{filter === 'all' ? 'No turns yet.' : 'No turns match this filter.'}</Text> : null}
      <VStack gap={6}>
        {turns.map((turn) => <TurnRow key={turn.turn} turn={turn} folded={folded.has(turn.turn)} jump={jump}
          toggle={() => setFolded((list) => {
            const next = new Set(list)
            if (!next.delete(turn.turn)) next.add(turn.turn)
            return next
          })} />)}
      </VStack>
    </VStack>
  </SheetPage>
}

function TurnRow({ turn, folded, toggle, jump }: { turn: OutlineTurn; folded: boolean; toggle: () => void; jump?: (id: string) => void }) {
  const details = turn.tools.length + turn.artifacts.length + turn.approvals + turn.errors.length
  return <div className={`outline-turn status-${turn.status}`}>
    <HStack gap={8}>
      <Icon name={outlineIcon[turn.status]} size={12} color={turn.status === 'error' ? 'var(--danger)' : 'var(--secondary)'} />
      <button className="outline-title" onClick={toggle} aria-expanded={!folded}>
        <Text as="span" weight="semibold" truncate>{turn.title}</Text>
      </button>
      <Text size="caption" tone="tertiary">{outlineDuration(turn.durationMs)}</Text>
      {jump && turn.entryId ? <Button kind="secondary" onClick={() => jump(turn.entryId!)}>Jump</Button> : null}
      <button className="outline-fold" aria-label={folded ? 'Unfold turn' : 'Fold turn'} aria-expanded={!folded} disabled={!details} onClick={toggle}>
        <Icon name={folded ? 'chevron.right' : 'chevron.down'} size={9} weight="semibold" />
      </button>
    </HStack>
    <Text as="div" size="caption" tone="tertiary" className="outline-meta">
      {[`Turn ${turn.turn}`, turn.startedAt ? relativeTime.time(turn.startedAt) : null,
        turn.tools.length ? `${turn.tools.length} tools` : null,
        turn.artifacts.length ? `${turn.artifacts.length} artifacts` : null,
        turn.approvals ? `${turn.approvals} approvals` : null,
        turn.pendingApprovals ? 'waiting on you' : null].filter(Boolean).join(' · ')}
    </Text>
    {!folded ? <VStack gap={4} className="outline-details">
      {turn.tools.map((tool, i) => <Text as="div" key={`t${i}`} size="caption" tone={tool.status === 'failed' ? 'danger' : 'secondary'}>
        {`${tool.kind} · ${tool.title || 'Tool'}${tool.status === 'failed' ? ' · failed' : ''}`}
      </Text>)}
      {turn.artifacts.map((artifact) => <Text as="div" key={artifact.id} size="caption" tone="secondary">{`Artifact · ${artifact.title}`}</Text>)}
      {turn.errors.map((message, i) => <Text as="div" key={`e${i}`} size="caption" tone="danger">{message}</Text>)}
    </VStack> : null}
  </div>
}
