import { useEffect, useMemo, useRef, useState } from 'react'
import { ChoicePicker, Button, IconButton } from '../components/Controls'
import { ModalHeader, Sheet } from '../components/Overlay'
import { HStack, VStack } from '../components/Stack'
import { Text } from '../components/Text'
import { useModel } from '../lib/observable'
import { rosterFilters, type RosterFilter, type RosterGrouping, type RosterView } from '../lib/roster-query'
import type { RosterItem } from '../store/app-model'
import { RosterQuery, openRosterHit } from '../store/roster-query'
import './roster-controls.css'
import './roster-views.css'
import './attention-inbox.css'
import { SavedHistorySearches } from './SavedHistorySearches'
import type { SearchScope } from '../store/search-shortcuts'

export function RosterControls({ query, setQuery, filter, setFilter, grouping, setGrouping, attention, inbox, openInbox, active, stopAll,
  views, viewsBusy, viewsLoading, viewsError, activeView, viewModels, viewSections, viewComputers, currentView, applyView, clearView, saveView, deleteView }: {
  query: string; setQuery: (value: string) => void; filter: RosterFilter; setFilter: (value: RosterFilter) => void
  grouping: RosterGrouping; setGrouping: (value: RosterGrouping) => void; attention: number
  /** Items in the attention inbox, on every computer shown. */
  inbox: number; openInbox: () => void
  /** Bots working or waiting on the user, across the computers shown. */
  active: number; stopAll: () => void
  /** Saved roster views, their live badges and the choices a new one can narrow. */
  views: RosterView[]; viewsBusy: boolean; viewsLoading: boolean; viewsError: string | null; activeView: string | null
  viewModels: string[]; viewSections: string[]; viewComputers: { id: string; name: string }[]
  currentView: { filter: RosterFilter; model?: string; section?: string; computerId?: string }
  applyView: (view: RosterView) => void; clearView: () => void
  saveView: (name: string, choices?: { filter?: RosterFilter; model?: string; section?: string; computerId?: string }) => Promise<boolean>
  deleteView: (id: string) => Promise<void>
}) {
  const [viewsOpen, setViewsOpen] = useState(false)
  const selected = views.find((view) => view.id === activeView)
  return <VStack gap={8} className="roster-controls">
    <input className="roster-search" aria-label="Filter bots by name, project or agent" placeholder="Name, project or agent" value={query} onChange={(event) => setQuery(event.target.value)} />
    <HStack gap={8}>
      <ChoicePicker selection={filter} options={rosterFilters.map((f) => ({ ...f, label: f.id === 'attention' ? `${f.label} (${attention})` : f.label }))} onChange={setFilter} />
      <ChoicePicker selection={grouping} options={[{ id: 'manual', label: 'Manual order' }, { id: 'project', label: 'By project' }]} onChange={setGrouping} />
      <Button kind="secondary" onClick={() => setViewsOpen(true)} title="Saved roster views">
        {selected ? `${selected.name}${selected.count ? ` (${selected.count})` : ''}` : 'Views'}
      </Button>
      <HStack gap={2}>
        <IconButton title={`Attention (${inbox})`} icon="tray" onClick={openInbox} />
        {inbox ? <Text className="attention-badge" aria-hidden>{inbox > 99 ? '99+' : String(inbox)}</Text> : null}
      </HStack>
      {active ? <IconButton title={`Stop all (${active})`} icon="stop.fill" onClick={stopAll} /> : null}
    </HStack>
    <Sheet open={viewsOpen} onClose={() => setViewsOpen(false)} width={460} height={560}>
      <RosterViewsSheet key={JSON.stringify(currentView)} views={views} busy={viewsBusy} loading={viewsLoading} error={viewsError} activeView={activeView}
        models={viewModels} sections={viewSections} computers={viewComputers} currentView={currentView}
        apply={(view) => { applyView(view); setViewsOpen(false) }}
        clear={() => { clearView(); setViewsOpen(false) }} save={saveView} remove={deleteView} close={() => setViewsOpen(false)} />
    </Sheet>
  </VStack>
}

/** The saved-views list and the form that captures the current status, model, section and computer. */
function RosterViewsSheet({ views, busy, loading, error, activeView, models, sections, computers, currentView, apply, clear, save, remove, close }: {
  views: RosterView[]; busy: boolean; loading: boolean; error: string | null; activeView: string | null
  models: string[]; sections: string[]; computers: { id: string; name: string }[]
  currentView: { filter: RosterFilter; model?: string; section?: string; computerId?: string }
  apply: (view: RosterView) => void; clear: () => void
  save: (name: string, choices?: { filter?: RosterFilter; model?: string; section?: string; computerId?: string }) => Promise<boolean>
  remove: (id: string) => Promise<void>; close: () => void
}) {
  const [name, setName] = useState('')
  const [filter, setFilter] = useState<RosterFilter>(currentView.filter)
  const [model, setModel] = useState(currentView.model ?? '')
  const [section, setSection] = useState(currentView.section ?? '')
  const [computer, setComputer] = useState(currentView.computerId ?? '')
  return <VStack gap={12} className="roster-views">
    <ModalHeader title="Saved views" subtitle="Kept on this device and shown on every computer" onClose={close} />
    {error ? <Text tone="danger">{error}</Text> : null}
    {views.length ? <VStack gap={6}>
      {views.map((view) => <HStack key={view.id} gap={8} className={view.id === activeView ? 'roster-view-row on' : 'roster-view-row'}>
        <button className="roster-view-open" onClick={() => apply(view)}>
          <Text as="div" weight="semibold">{view.name}</Text>
          <Text as="div" size="caption" tone="secondary">{viewDescription(view)}</Text>
        </button>
        {view.count ? <Text className="attention-badge" aria-label={`${view.count} bots`}>{view.count > 99 ? '99+' : view.count}</Text> : null}
        <Button kind="secondary" disabled={busy} onClick={() => void remove(view.id)}>Delete</Button>
      </HStack>)}
    </VStack> : <Text tone="secondary">{loading ? 'Loading saved views…' : 'No saved views yet. Narrow the roster below and save it.'}</Text>}
    <VStack gap={6} className="roster-view-form">
      <Text weight="semibold">Save a view</Text>
      <input className="roster-search" aria-label="View name" placeholder="For example: my reviewers" maxLength={40} value={name} onChange={(event) => setName(event.target.value)} />
      <ChoicePicker selection={filter} options={rosterFilters} onChange={setFilter} />
      <HStack gap={8} wrap>
        <ChoicePicker selection={model} options={[{ id: '', label: 'Every model' }, ...models.map((id) => ({ id, label: id }))]} onChange={setModel} />
        <ChoicePicker selection={section} options={[{ id: '', label: 'Every section' }, ...sections.map((id) => ({ id, label: id }))]} onChange={setSection} />
        <ChoicePicker selection={computer} options={[{ id: '', label: 'Every computer' }, ...computers.map((c) => ({ id: c.id, label: c.name }))]} onChange={setComputer} />
      </HStack>
      <HStack gap={8}>
        <Button disabled={busy || !name.trim()} onClick={() => {
          void save(name, { filter, ...(model ? { model } : {}), ...(section ? { section } : {}), ...(computer ? { computerId: computer } : {}) })
            .then((ok) => { if (ok) setName('') })
        }}>Save view</Button>
        <Button kind="secondary" onClick={() => { clear(); close() }}>Clear filters</Button>
      </HStack>
    </VStack>
  </VStack>
}

function viewDescription(view: RosterView): string {
  return [rosterFilters.find((f) => f.id === view.filter)?.label, view.model, view.section, view.computerId ? 'one computer' : null].filter(Boolean).join(' · ')
}

export function RosterHistory({ items, onPick, onClose }: { items: RosterItem[]; onPick: (item: RosterItem) => void; onClose: () => void }) {
  const model = useMemo(() => new RosterQuery(), [])
  useModel(model)
  const [query, setQuery] = useState('')
  const [scope, setScope] = useState<SearchScope>('all')
  const windows = window.codync.platform === 'win32'
  const stores = [...new Set(items.map((item) => item.store))]
  const [opening, setOpening] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const key = JSON.stringify(items.map((i) => [i.store.contextId, i.ref.computerId, i.bot.id]))
  const request = useRef(0)
  useEffect(() => {
    request.current++
    setOpening(false)
    model.find(query, items, false, scope)
    return () => { request.current++; model.dispose() }
  }, [model, query, key, scope])
  const result = model.result
  return <VStack gap={12} className="roster-history">
    <input autoFocus className="roster-search" value={query} aria-label="Search full message history" placeholder="Search message history" onChange={(e) => setQuery(e.target.value)} />
    {windows ? <SavedHistorySearches stores={stores} query={query} scope={scope} restore={(value, filter) => { setQuery(value); setScope(filter) }} /> : null}
    {items.some((i) => i.store.connection.kind !== 'online') ? <Text tone="attention">Connect to search the computer's full history.</Text> : null}
    {error ? <Text tone="danger">{error}</Text> : null}
    {result.kind === 'idle' ? <Text tone="secondary">Search messages, including threads.</Text> : null}
    {result.kind === 'loading' ? <Text tone="secondary">Searching…</Text> : null}
    {result.kind === 'error' ? <HStack gap={8}><Text tone="danger">{result.message}</Text>{windows ? <Button kind="secondary" onClick={() => model.find(query, items, false, scope)}>Retry search</Button> : null}</HStack> : null}
    {result.kind === 'ready' ? <>
      {windows && result.warning ? <HStack gap={8}><Text tone="attention">{result.warning}</Text><Button kind="secondary" onClick={() => model.find(query, items, false, scope)}>Retry search</Button></HStack> : null}
      {!result.hits.length ? <Text tone="secondary">No matching messages</Text> : null}
      {result.hits.map(({ hit, item }) => <button className="roster-hit" key={`${item.ref.computerId}:${hit.id}`} disabled={opening} onClick={() => {
        setOpening(true)
        const token = ++request.current
        void openRosterHit(item, hit, () => request.current === token).then((opened) => { if (opened) { onPick(item); onClose() } }).catch((e: unknown) => {
          if (request.current !== token) return
          setError(e instanceof Error ? e.message : String(e)); setOpening(false)
        })
      }}><Text as="div" weight="semibold">{item.bot.name} · {hit.threadId ? 'Thread' : 'Main chat'}</Text><Text as="div" tone="secondary">{hit.text}</Text></button>)}
      {[...result.cursors.values()].some((v) => v !== null) ? <Button kind="secondary" onClick={() => model.find(query, items, true, scope)}>More messages</Button> : null}
    </> : null}
  </VStack>
}

export function RosterPreview({ item, close, open }: { item: RosterItem; close: () => void; open: () => void }) {
  const model = useMemo(() => new RosterQuery(), [item.store, item.bot.id])
  useModel(model)
  useEffect(() => { void model.showPreview(item); return () => model.dispose() }, [model])
  return <Sheet open onClose={close} width={480} dismissOnDim>
    <ModalHeader title={item.bot.name} subtitle="Main chat preview · unread unchanged" onClose={close} />
    <VStack gap={12} className="roster-history">
      {model.previewError ? <Text tone="attention">{model.previewError}</Text> : model.preview === null ? <Text tone="secondary">Loading preview…</Text>
        : model.preview.length === 0 ? <Text tone="secondary">No messages yet</Text>
        : model.preview.map((entry) => <Text as="div" key={entry.id} className="roster-preview-message">{entry.data.text}</Text>)}
      <Button kind="secondary" onClick={open}>Open chat</Button>
    </VStack>
  </Sheet>
}
