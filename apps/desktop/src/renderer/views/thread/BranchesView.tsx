import { useCallback, useEffect, useState } from 'react'
import { Button, ChipChoice, IconButton, SearchField } from '../../components/Controls'
import { ModalHeader, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { branchIsOpen, branchStateLabel, branchThread, type Branch } from '../../lib/branches'
import { avatarColor } from '../../lib/theme'
import { useStore } from '../../store/context'
import { relativeTime } from './chat-items'
import { RepliesView } from './RepliesView'
import './branches.css'

/**
 * A bot's conversation branches: named side conversations with their own session. Open one to work in
 * parallel, then bring its result back as a summary in the main chat.
 */
export function BranchesView({ botId, close }: { botId: string; close: () => void }) {
  const store = useStore()
  const [branches, setBranches] = useState<Branch[] | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [open, setOpen] = useState<Branch | null>(null)
  const [name, setName] = useState('')
  const [color, setColor] = useState('blue')
  const [filter, setFilter] = useState<'open' | 'all'>('open')
  const [query, setQuery] = useState('')

  const load = useCallback(async () => {
    try {
      setBranches(await store.branches(botId))
      setError(null)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }, [store, botId])
  useEffect(() => { void load() }, [load])
  // A branch's own turn adds entries to this bot, so the list refreshes with the conversation.
  const entries = store.allEntries(botId).length
  useEffect(() => { void load() }, [entries, load])

  const change = async (branch: Branch, action: 'merge' | 'archive' | 'reopen') => {
    if (busy) return
    setBusy(true)
    setError(null)
    try {
      const next = await store.updateBranch(botId, branch.id, action)
      setBranches((list) => list?.map((item) => item.id === next.id ? next : item) ?? null)
      setOpen((current) => current?.id === next.id ? next : current)
      if (action === 'merge') setOpen(null)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  const create = async () => {
    if (busy || !name.trim()) return
    setBusy(true)
    setError(null)
    try {
      const branch = await store.createBranch(botId, null, name, color)
      setBranches((list) => [branch, ...(list ?? [])])
      setOpen(branch)
      setName('')
      void store.loadThread(botId, branchThread(branch.id))
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  if (open) {
    return <RepliesView botId={botId} rootId={branchThread(open.id)} close={() => setOpen(null)} branch={open}
      onBranch={(next) => {
        setOpen(next)
        setBranches((list) => list?.map((item) => item.id === next.id ? next : item) ?? null)
      }} />
  }

  const shown = (branches ?? []).filter((branch) => (filter === 'all' || branchIsOpen(branch)) && branch.name.toLowerCase().includes(query.toLowerCase()))
  return <SheetPage>
    <ModalHeader title="Branches" subtitle="Work in parallel without changing the main chat" onClose={close} />
    <VStack gap={12} className="branches">
      <HStack gap={8}>
        <SearchField value={query} onChange={setQuery} prompt="Search branches" />
        <ChipChoice label="Show" selection={filter} onChange={setFilter} options={[
          { id: 'open' as const, label: 'Open' }, { id: 'all' as const, label: 'All' },
        ]} />
      </HStack>
      {error ? <HStack gap={8}><Text tone="danger" grow>{error}</Text><Button kind="secondary" onClick={() => void load()}>Retry</Button></HStack> : null}
      <VStack gap={6} className="branches-create">
        <Text weight="semibold">New branch</Text>
        <HStack gap={8}>
          <input className="branches-field" aria-label="Branch name" placeholder="For example: try the parser rewrite" maxLength={60}
            value={name} onChange={(event) => setName(event.target.value)} onKeyDown={(event) => { if (event.key === 'Enter') void create() }} />
          <Button disabled={busy || !name.trim()} onClick={() => void create()}>Start branch</Button>
        </HStack>
        <HStack gap={6} className="branches-colors" aria-label="Branch color">
          {['blue', 'violet', 'green', 'orange', 'red', 'cyan', 'yellow', 'magenta'].map((id) => <button key={id}
            className={id === color ? 'branches-color on' : 'branches-color'} style={{ background: avatarColor(id) }}
            aria-label={id} aria-pressed={id === color} onClick={() => setColor(id)} />)}
        </HStack>
      </VStack>
      {branches === null && !error ? <Text tone="secondary" role="status">Loading branches…</Text> : null}
      {branches !== null && !shown.length ? <Text tone="secondary">{query ? 'No branches match this search.' : filter === 'open' ? 'No open branches. Start one above.' : 'No branches yet.'}</Text> : null}
      <VStack gap={6}>
        {shown.map((branch) => <div key={branch.id} className={`branch-row state-${branch.state}`}>
          <button className="branch-open" onClick={() => { setOpen(branch); void store.loadThread(botId, branchThread(branch.id)) }}>
            <HStack gap={8}>
              <span className="branch-dot" style={{ background: avatarColor(branch.color) }} aria-hidden />
              <VStack gap={2} align="flex-start">
                <Text as="div" weight="semibold" truncate>{branch.name}</Text>
                <Text as="div" size="caption" tone="secondary" truncate>
                  {[branchStateLabel[branch.state], relativeTime.day(branch.updatedAt), branch.summary || branch.parentText].filter(Boolean).join(' · ')}
                </Text>
              </VStack>
            </HStack>
          </button>
          <HStack gap={4}>
            {branch.state === 'open' || branch.state === 'working' || branch.state === 'waiting' ? <>
              <IconButton title="Bring changes back" icon="arrow.uturn.left" disabled={busy} onClick={() => void change(branch, 'merge')} />
              <IconButton title="Archive branch" icon="archivebox" disabled={busy} onClick={() => void change(branch, 'archive')} />
            </> : branch.state === 'merged' || branch.state === 'archived' ? <IconButton title="Reopen branch" icon="arrow.clockwise" disabled={busy} onClick={() => void change(branch, 'reopen')} /> : null}
          </HStack>
        </div>)}
      </VStack>
    </VStack>
  </SheetPage>
}
