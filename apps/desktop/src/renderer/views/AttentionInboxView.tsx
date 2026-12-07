import { useState } from 'react'
import type { Entry } from '@shared/models'
import { Button, ChipChoice, ChoicePicker, DropdownMenu, IconButton, Spinner, Switch } from '../components/Controls'
import { Icon } from '../components/Icon'
import { Dialog, ModalHeader, SheetPage } from '../components/Overlay'
import { HStack, VStack } from '../components/Stack'
import { Text } from '../components/Text'
import { attentionActionLabels, attentionAges, attentionKinds, defaultSnoozeInput, sharedActions, snoozeUntil, type AttentionAction, type AttentionKind } from '../lib/attention'
import { useModel } from '../lib/observable'
import { useTr } from '../lib/use-language'
import type { AttentionInbox, AttentionRow } from '../store/attention-inbox'
import { useApp } from '../store/context'
import { relativeTime } from './thread/chat-items'
import './attention-inbox.css'

const rowKey = (row: AttentionRow) => `${row.store.computer.id}:${row.item.key}`

/** The unified attention inbox: what waits on the user across every bot and computer, with batch actions. */
export function AttentionInboxView({ inbox, close }: { inbox: AttentionInbox; close: () => void }) {
  const app = useApp()
  const tr = useTr()
  useModel(inbox)
  const [picked, setPicked] = useState<Set<string>>(new Set())
  const [snoozeAt, setSnoozeAt] = useState('')
  const [pickingSnooze, setPickingSnooze] = useState(false)
  const rows = inbox.rows
  const selected = rows.filter((row) => picked.has(rowKey(row)))
  const actions = sharedActions(selected.map((row) => row.item), inbox.filter.snoozed)
  const bots = [...new Map(rows.map((row) => [row.item.botId, row.item.botName])).entries()]
  const kind: AttentionKind | 'all' = inbox.filter.kinds.length === 1 ? inbox.filter.kinds[0] : 'all'
  const toggle = (row: AttentionRow) => {
    const next = new Set(picked)
    if (!next.delete(rowKey(row))) next.add(rowKey(row))
    setPicked(next)
  }
  const run = async (action: AttentionAction, until?: number) => {
    if (await inbox.act(action, selected, until)) setPicked(new Set())
  }
  const chooseSnooze = () => {
    // `datetime-local` reads local wall time; the host wants epoch milliseconds.
    const at = new Date(snoozeAt).getTime()
    if (!Number.isFinite(at) || at <= Date.now()) return
    setPickingSnooze(false)
    void run('snooze', at)
  }
  const open = async ({ store, item }: AttentionRow) => {
    app.select({ computerId: store.computer.id, botId: item.botId })
    close()
    if (!item.entryId) return
    const { entries } = await (await store.ready()).call<{ entries: Entry[] }>('messageContext', { botId: item.botId, entryId: item.entryId })
    store.openMessageContext(entries, { botId: item.botId, id: item.entryId, threadId: item.threadId ?? null })
  }
  const errors = inbox.sources.filter((source) => source.error)
  return <SheetPage>
    <ModalHeader title="Attention" subtitle={inbox.loading ? 'Loading…' : inbox.total ? `${inbox.total} waiting` : 'Nothing waiting'} onClose={close} />
    <VStack gap={12} className="attention-inbox">
      <ChipChoice label="Type" selection={kind} onChange={(id) => inbox.setFilter({ ...inbox.filter, kinds: id === 'all' ? [] : [id] })}
        options={[{ id: 'all' as const, label: 'All' }, ...attentionKinds.map((k) => ({ id: k.id, label: k.label }))]} />
      <HStack gap={8} wrap>
        <ChoicePicker selection={inbox.filter.botIds[0] ?? ''} onChange={(id) => inbox.setFilter({ ...inbox.filter, botIds: id ? [id] : [] })}
          options={[{ id: '', label: 'Every bot' }, ...bots.map(([id, name]) => ({ id, label: name }))]} />
        <ChoicePicker selection={inbox.filter.minAgeMs} onChange={(minAgeMs) => inbox.setFilter({ ...inbox.filter, minAgeMs })} options={attentionAges} />
        <Switch on={inbox.filter.snoozed} onChange={(snoozed) => { setPicked(new Set()); inbox.setFilter({ ...inbox.filter, snoozed }) }}>
          {`Snoozed (${inbox.snoozed})`}
        </Switch>
      </HStack>
      {errors.map((source) => <HStack key={source.store.computer.id} gap={8}>
        <Text tone="danger" grow>{`${source.store.computer.name ?? source.store.hostName}: ${source.error}`}</Text>
        <Button kind="secondary" onClick={() => void inbox.refresh()}>Retry</Button>
      </HStack>)}
      {inbox.failures.length ? <Text tone="danger">{inbox.failures.map((f) => f.error).join(' · ')}</Text> : null}
      {selected.length ? <HStack gap={8} wrap>
        <Text tone="secondary">{`${selected.length} selected`}</Text>
        {actions.filter((a) => a !== 'snooze').map((action) => <Button key={action} kind={action === 'approve' ? 'primary' : 'secondary'} disabled={inbox.busy} onClick={() => void run(action)}>{attentionActionLabels[action]}</Button>)}
        {actions.includes('snooze') ? <DropdownMenu title="Snooze" items={() => [
          { title: 'For 1 hour', icon: 'clock', action: () => void run('snooze', snoozeUntil('hour', new Date())) },
          { title: 'Until tomorrow', icon: 'sunrise', action: () => void run('snooze', snoozeUntil('tomorrow', new Date())) },
          { title: 'Pick a date…', icon: 'calendar', action: () => { setSnoozeAt(defaultSnoozeInput(new Date())); setPickingSnooze(true) } },
        ]}><Text>Snooze</Text></DropdownMenu> : null}
      </HStack> : null}
      <Dialog open={pickingSnooze} title={tr('Snooze until when?')} cancel="Cancel"
        onClose={() => setPickingSnooze(false)} actions={[{ title: 'Snooze', action: chooseSnooze }]}>
        <input type="datetime-local" className="schedule-input schedule-time" value={snoozeAt} min={defaultSnoozeInput(new Date())}
          aria-label={tr('Snooze until')} data-autofocus onChange={(e) => setSnoozeAt(e.target.value)} />
      </Dialog>
      {inbox.loading && !rows.length ? <Spinner /> : null}
      {!inbox.loading && !rows.length && !errors.length ? <Text tone="secondary">{inbox.filter.snoozed ? 'No snoozed items.' : 'Nothing needs you right now.'}</Text> : null}
      <VStack gap={6}>
        {rows.map((row) => <HStack key={rowKey(row)} gap={10} className="attention-row">
          <IconButton title={picked.has(rowKey(row)) ? 'Deselect' : 'Select'} icon={picked.has(rowKey(row)) ? 'checkmark.circle.fill' : 'circle'} selected={picked.has(rowKey(row))} onClick={() => toggle(row)} />
          <Icon name={attentionKinds.find((k) => k.id === row.item.kind)?.icon ?? 'bell'} />
          <button className="attention-open" onClick={() => void open(row)}>
            <Text as="div" weight="semibold" truncate>{row.item.title}</Text>
            <Text as="div" size="caption" tone="secondary" truncate>
              {[row.item.botName, row.item.detail, row.item.since ? relativeTime.day(row.item.since) : null, app.computers.length > 1 ? row.store.computer.name : null].filter(Boolean).join(' · ')}
            </Text>
          </button>
        </HStack>)}
      </VStack>
    </VStack>
  </SheetPage>
}
