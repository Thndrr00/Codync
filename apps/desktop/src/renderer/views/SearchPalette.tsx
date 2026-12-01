import { useEffect, useMemo, useRef, useState } from 'react'
import { isGroup, type Bot } from '@shared/models'
import type { GlobalSearchResults, SearchAction } from '@shared/sync'
import { AvatarWithStatus } from '../components/Avatar'
import { Icon } from '../components/Icon'
import { Sheet } from '../components/Overlay'
import { HStack, VStack } from '../components/Stack'
import { Text } from '../components/Text'
import { refKey, type BotRef, type RosterItem } from '../store/app-model'
import './search-palette.css'
import { matchesRoster, rosterFilters, type RosterFilter } from '../lib/roster-query'
import { RosterHistory } from './RosterControls'
import { ChoicePicker } from '../components/Controls'
import { SearchActions, type SearchAction as PaletteAction } from './SearchActions'

const isMac = window.codync.platform === 'darwin'
const modifier = isMac ? '⌘' : 'Ctrl+'

/** Bots matching the query by name, description or last message; all bots for an empty query. */
export function matchBots(items: RosterItem[], query: string, filter: RosterFilter = 'all'): RosterItem[] {
  const q = query.trim().toLowerCase()
  if (!q && filter === 'all') return items
  return items.filter(({ bot }) => matchesRoster(bot, q, filter))
}

/** Grok Bot's bot search: a floating list over the window, arrows/Enter or ⌘1-9 to open a bot. */
export function SearchPalette({
  open,
  items,
  onPick,
  onClose,
  actions = [],
  allResults = null,
  onQuery,
  onAction,
}: {
  open: boolean
  items: RosterItem[]
  onPick: (ref: BotRef) => void
  onClose: () => void
  actions?: PaletteAction[]
  /** The host's global search: bots, messages, artifacts, files, routines and settings. */
  allResults?: GlobalSearchResults | null
  onQuery?: (query: string) => void
  onAction?: (action: SearchAction) => void
}) {
  return (
    <Sheet open={open} onClose={onClose} width={640} dismissOnDim>
      {open ? <PaletteBody items={items} onPick={onPick} onClose={onClose} actions={actions} allResults={allResults} onQuery={onQuery} onAction={onAction} /> : null}
    </Sheet>
  )
}

type Row = { key: string; title: string; subtitle: string; icon: string; action: SearchAction }

function flatten(results: GlobalSearchResults | null): Row[] {
  if (!results) return []
  const rows: Row[] = []
  for (const bot of results.bots) {
    rows.push({ key: `bot:${bot.id}`, title: bot.name, subtitle: bot.description || 'Bot', icon: 'bubble.left', action: bot.action })
  }
  for (const message of results.messages) {
    rows.push({ key: `message:${message.id}`, title: message.text || 'Message', subtitle: message.botName, icon: 'text.bubble', action: message.action })
  }
  for (const artifact of results.artifacts) {
    rows.push({ key: `artifact:${artifact.id}`, title: artifact.title, subtitle: `Artifact · ${artifact.botName}`, icon: 'doc.richtext', action: artifact.action })
  }
  for (const file of results.files) {
    rows.push({ key: `file:${file.path}`, title: file.name, subtitle: file.path, icon: 'doc', action: file.action })
  }
  for (const routine of results.routines) {
    rows.push({ key: `routine:${routine.id}`, title: routine.name, subtitle: `Routine · ${routine.botName}`, icon: 'clock.arrow.circlepath', action: routine.action })
  }
  for (const setting of results.settings) {
    rows.push({ key: `setting:${setting.id}`, title: setting.label, subtitle: setting.detail, icon: 'gearshape', action: setting.action })
  }
  return rows
}

function PaletteBody({
  items,
  onPick,
  onClose,
  actions,
  allResults,
  onQuery,
  onAction,
}: {
  items: RosterItem[]
  onPick: (ref: BotRef) => void
  onClose: () => void
  actions: PaletteAction[]
  allResults: GlobalSearchResults | null
  onQuery?: (query: string) => void
  onAction?: (action: SearchAction) => void
}) {

  const [query, setQuery] = useState('')
  const [mode, setMode] = useState<'all' | 'bots' | 'history' | 'actions'>(onQuery ? 'all' : 'bots')
  const [filter, setFilter] = useState<RosterFilter>('all')
  const [active, setActive] = useState(0)
  const list = useRef<HTMLDivElement>(null)
  const bots = matchBots(items, query, filter)
  const rows = useMemo(() => flatten(allResults), [allResults])
  const pick = (item: RosterItem | undefined) => {
    if (!item) return
    onPick(item.ref)
    onClose()
  }
  const run = (row: Row | undefined) => {
    if (!row || !onAction) return
    onAction(row.action)
    onClose()
  }

  useEffect(() => { onQuery?.('') }, [onQuery])
  useEffect(() => setActive(0), [query, filter, allResults])
  useEffect(() => {
    list.current?.children[active]?.scrollIntoView({ block: 'nearest' })
  }, [active])

  const onKey = (e: React.KeyboardEvent) => {
    if (e.nativeEvent.isComposing) return
    const length = mode === 'all' ? rows.length : bots.length
    const digit = Number(e.key)
    if ((isMac ? e.metaKey : e.ctrlKey) && digit >= 1 && digit <= 9) {
      e.preventDefault()
      if (mode === 'all') run(rows[digit - 1])
      else pick(bots[digit - 1])
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault()
      const step = e.key === 'ArrowDown' ? 1 : -1
      setActive((i) => (length ? (i + step + length) % length : 0))
    } else if (e.key === 'Enter') {
      e.preventDefault()
      if (mode === 'all') run(rows[active])
      else pick(bots[active])
    }
  }

  return (
    <div className="palette" onKeyDown={mode === 'all' || mode === 'bots' ? onKey : undefined}>
      <HStack gap={8} justify="space-between">
        <ChoicePicker
          selection={mode}
          options={[
            ...(onQuery ? [{ id: 'all' as const, label: 'Everything' }] : []),
            { id: 'bots' as const, label: 'Bots' },
            { id: 'history' as const, label: 'History' },
            ...(window.codync.platform === 'win32' ? [{ id: 'actions' as const, label: 'Actions' }] : []),
          ]}
          onChange={setMode}
        />
        {mode === 'bots' ? <ChoicePicker selection={filter} options={rosterFilters} onChange={setFilter} /> : null}
      </HStack>
      {mode === 'actions' ? (
        <SearchActions actions={[{ id: 'history', title: 'Search history', icon: 'magnifyingglass', run: () => setMode('history') }, ...actions]} />
      ) : mode === 'history' ? (
        <RosterHistory items={items} onPick={(item) => onPick(item.ref)} onClose={onClose} />
      ) : (
        <>
          <div className="palette-field">
            <Icon name="magnifyingglass" size={15} color="var(--secondary)" />
            <input
              autoFocus
              value={query}
              placeholder={mode === 'all' ? 'Search bots, messages, artifacts, files, routines and settings' : 'Search'}
              aria-label="Search"
              spellCheck={false}
              onChange={(e) => {
                setQuery(e.target.value)
                onQuery?.(e.target.value)
              }}
            />
          </div>
          <div className="palette-list" ref={list} role="listbox">
            {mode === 'all'
              ? rows.map((row, i) => (
                  <button
                    key={row.key}
                    role="option"
                    aria-selected={i === active}
                    className={`palette-row ${i === active ? 'active' : ''}`}
                    onMouseMove={() => setActive(i)}
                    onClick={() => run(row)}
                  >
                    <span className="palette-icon"><Icon name={row.icon} size={15} color="var(--secondary)" /></span>
                    <VStack as="span" gap={2} grow>
                      <Text size="body" tone="text" truncate>{row.title}</Text>
                      {row.subtitle ? <Text size="subheadline" tone="secondary" truncate>{row.subtitle}</Text> : null}
                    </VStack>
                    {i < 9 ? <span className="key-cap palette-key">{`${modifier}${i + 1}`}</span> : null}
                  </button>
                ))
              : bots.map((item, i) => (
                  <button
                    key={refKey(item.ref)}
                    role="option"
                    aria-selected={i === active}
                    className={`palette-row ${i === active ? 'active' : ''}`}
                    onMouseMove={() => setActive(i)}
                    onClick={() => pick(item)}
                  >
                    <AvatarWithStatus bot={item.bot} members={isGroup(item.bot) ? item.store.members(item.bot) : []} size={32} />
                    <VStack as="span" gap={2} grow>
                      <Text size="body" tone="text" truncate>{item.bot.name}</Text>
                      {subtitle(item) ? <Text size="subheadline" tone="secondary" truncate>{subtitle(item)}</Text> : null}
                    </VStack>
                    {i < 9 ? <span className="key-cap palette-key">{`${modifier}${i + 1}`}</span> : null}
                  </button>
                ))}
            {(mode === 'all' ? rows.length === 0 : bots.length === 0) ? (
              <div className="palette-empty">{query.trim() ? 'No matches' : mode === 'all' ? 'Type to search everything' : 'No matching bots'}</div>
            ) : null}
          </div>
        </>
      )}
    </div>
  )
}

/** What the bot is for; a group lists its members. */
function subtitle({ bot, store }: { bot: Bot; store: RosterItem['store'] }) {
  if (!isGroup(bot) || bot.description) return bot.description
  const names = store.members(bot).map((m) => m.name).join(', ')
  return names === bot.name ? '' : names
}
