import { useCallback, useEffect, useMemo, useState } from 'react'
import { Button, ChoicePicker, IconButton } from '../../components/Controls'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import type { BotStore } from '../../store/bot-store'
import {
  EMPTY_FILTER,
  SORT_LABELS,
  STATE_LABELS,
  STATE_ORDER,
  boardCounts,
  createTask,
  deleteBoardView,
  filterIsActive,
  loadBoardViews,
  loadTeamTasks,
  messageOf,
  nameOf,
  saveBoardView,
  updateTask,
  type RunAction,
  type TaskState,
  type TeamBoardFilter,
  type TeamBoardSort,
  type TeamBoardView,
  type TeamOverview,
  type TeamTask,
} from './team'

/** The task board: filters, ordering, saved views, and cards by state with an owner and evidence. */
export function TeamTasks({ data, store, busy, run }: { data: TeamOverview; store: BotStore; busy: string | null; run: RunAction }) {
  const tr = useTr()
  const [adding, setAdding] = useState(false)
  const [title, setTitle] = useState('')
  const [owner, setOwner] = useState('')
  const [state, setState] = useState<TaskState>('todo')
  const [link, setLink] = useState('')
  const [views, setViews] = useState<TeamBoardView[]>([])
  const [view, setView] = useState('')
  const [filter, setFilter] = useState<TeamBoardFilter>(EMPTY_FILTER)
  const [sort, setSort] = useState<TeamBoardSort>('updated')
  const [tasks, setTasks] = useState<TeamTask[]>(data.tasks)
  const [error, setError] = useState<string | null>(null)
  const [reloadTick, setReloadTick] = useState(0)

  // The board's own order stays when no filter or view asks otherwise.
  const active = filterIsActive(filter) || view !== '' || sort !== 'updated'
  const ownerOptions = [{ id: '', label: tr('Unassigned') }, ...data.nodes.map((node) => ({ id: node.botId, label: node.name }))]

  const reload = useCallback(async () => {
    if (!active) {
      setTasks(data.tasks)
      setError(null)
      return
    }
    try {
      setTasks(await loadTeamTasks(store, {
        view: view || undefined,
        query: filter.query || undefined,
        owner: filter.owner ?? undefined,
        state: filter.state ?? undefined,
        sort: sort !== 'updated' ? sort : undefined,
      }))
      setError(null)
    } catch (e) {
      setError(messageOf(e))
    }
  }, [store, active, data.tasks, view, filter, sort])

  useEffect(() => { void reload() }, [reload, reloadTick])

  useEffect(() => {
    let stopped = false
    void loadBoardViews(store).then((answer) => {
      if (!stopped) setViews(answer.views)
    }).catch((e) => {
      if (!stopped) setError(messageOf(e))
    })
    return () => { stopped = true }
  }, [store])

  const counts = useMemo(() => boardCounts(tasks), [tasks])
  const countsAll = useMemo(() => boardCounts(data.tasks), [data.tasks])

  const add = () => run('create-task', async () => {
    await createTask(store, { title, botId: owner || undefined, state, conversation: link ? { botId: link } : undefined })
    setTitle('')
    setAdding(false)
  })

  const chooseView = (id: string) => {
    setView(id)
    const chosen = views.find((item) => item.id === id)
    setFilter(chosen ? chosen.filter : EMPTY_FILTER)
    setSort(chosen ? chosen.sort : 'updated')
  }

  return (
    <VStack gap={12} className="team-tasks">
      <HStack align="center" wrap gap={8}>
        <ChoicePicker
          selection={view}
          options={[{ id: '', label: tr('All cards') }, ...views.map((item) => ({ id: item.id, label: item.name }))]}
          onChange={chooseView}
        />
        <input
          className="field-box"
          value={filter.query}
          aria-label={tr('Search cards')}
          placeholder={tr('Search cards')}
          onChange={(e) => setFilter({ ...filter, query: e.target.value })}
        />
        <ChoicePicker
          selection={filter.owner ?? ''}
          options={[{ id: '', label: tr('Any owner') }, ...ownerOptions.slice(1), { id: 'unassigned', label: tr('Unassigned') }]}
          onChange={(id) => setFilter({ ...filter, owner: id || null })}
        />
        <ChoicePicker<TaskState | ''>
          selection={filter.state ?? ''}
          options={[{ id: '', label: tr('Any state') }, ...STATE_ORDER.map((id) => ({ id, label: tr(STATE_LABELS[id]) }))]}
          onChange={(id) => setFilter({ ...filter, state: id || null })}
        />
        <ChoicePicker<TeamBoardSort>
          selection={sort}
          options={(Object.keys(SORT_LABELS) as TeamBoardSort[]).map((id) => ({ id, label: tr(SORT_LABELS[id]) }))}
          onChange={setSort}
        />
        <Spacer />
        <Button kind="secondary" onClick={() => setAdding((on) => !on)}>{tr(adding ? 'Cancel' : 'New task')}</Button>
      </HStack>
      <HStack gap={8} align="center" wrap>
        <Text size="caption" tone="tertiary">
          {tr('Saved views')} · {views.length ? '' : tr('none yet')}
        </Text>
        <SaveViewButton filter={filter} sort={sort} store={store} view={view} views={views} busy={busy} onSaved={setViews} />
        {view ? (
          <Button kind="secondary" disabled={busy !== null} onClick={() => void run('delete-view', async () => {
            await deleteBoardView(store, view)
            setViews(await loadBoardViews(store).then((answer) => answer.views))
            setView('')
            setReloadTick((n) => n + 1)
          })}>{tr('Delete view')}</Button>
        ) : null}
        {active ? (
          <Button kind="secondary" onClick={() => { setView(''); setFilter(EMPTY_FILTER); setSort('updated') }}>{tr('Reset')}</Button>
        ) : null}
      </HStack>
      {error ? <Text as="div" size="callout" tone="danger">{error}</Text> : null}
      {adding ? (
        <div className="team-form">
          <input className="field-box" value={title} aria-label={tr('Task title')} placeholder={tr('What needs doing?')} onChange={(e) => setTitle(e.target.value)} autoFocus />
          <HStack gap={8}>
              <ChoicePicker selection={owner} label={tr('Owner')} options={ownerOptions} onChange={setOwner} />
            <ChoicePicker<TaskState> selection={state} label={tr('State')} options={STATE_ORDER.map((id) => ({ id, label: tr(STATE_LABELS[id]) }))} onChange={setState} />
            <ChoicePicker selection={link} label={tr('Chat')} options={[{ id: '', label: tr('No chat') }, ...data.nodes.map((node) => ({ id: node.botId, label: node.name }))]} onChange={setLink} />
            <Spacer />
            <Button disabled={!title.trim() || busy !== null} hint="Adds the card to the board." onClick={() => void add()}>
              {tr('Add task')}
            </Button>
          </HStack>
        </div>
      ) : null}
      <div className="team-board">
        {STATE_ORDER.map((column) => (
          <section key={column} className={`team-column ${column}`}>
            <HStack gap={6} align="center" className="team-column-head">
              <Text size="callout" weight="semibold">{tr(STATE_LABELS[column])}</Text>
              <Text size="caption" tone="tertiary">
                {counts[column]}{active && counts[column] !== countsAll[column] ? ` / ${countsAll[column]}` : ''}
              </Text>
            </HStack>
            <VStack gap={8}>
              {tasks.filter((task) => task.state === column).map((task) => (
                <TaskCard key={task.id} task={task} data={data} store={store} busy={busy} run={run} />
              ))}
            </VStack>
          </section>
        ))}
      </div>
    </VStack>
  )
}

function SaveViewButton({ filter, sort, store, view, views, busy, onSaved }: {
  filter: TeamBoardFilter
  sort: TeamBoardSort
  store: BotStore
  view: string
  views: TeamBoardView[]
  busy: string | null
  onSaved: (views: TeamBoardView[]) => void
}) {
  const tr = useTr()
  const current = views.find((item) => item.id === view)
  const [naming, setNaming] = useState(false)
  const [name, setName] = useState('')
  const save = async () => {
    await saveBoardView(store, { id: current?.id, name: name.trim() || current?.name || tr('My view'), filter, sort })
    onSaved(await loadBoardViews(store).then((answer) => answer.views))
    setName('')
    setNaming(false)
  }
  if (!naming) {
    return <Button kind="secondary" disabled={busy !== null || (!filterIsActive(filter) && sort === 'updated')} onClick={() => { setName(current?.name ?? ''); setNaming(true) }}>
      {tr(current ? 'Save view' : 'Save as view')}
    </Button>
  }
  return (
    <HStack gap={6}>
      <input className="field-box" value={name} aria-label={tr('View name')} placeholder={tr('View name')} onChange={(e) => setName(e.target.value)} autoFocus />
      <Button disabled={busy !== null} onClick={() => void save()}>{tr('Save')}</Button>
      <IconButton title={tr('Cancel')} icon="xmark" onClick={() => setNaming(false)} />
    </HStack>
  )
}

function TaskCard({ task, data, store, busy, run }: { task: TeamTask; data: TeamOverview; store: BotStore; busy: string | null; run: RunAction }) {
  const tr = useTr()
  const [evidence, setEvidence] = useState('')
  const [blocking, setBlocking] = useState(false)
  const [blocker, setBlocker] = useState(task.blocker ?? '')
  const ownerOptions = [{ id: '', label: tr('Unassigned') }, ...data.nodes.map((node) => ({ id: node.botId, label: node.name }))]
  return (
    <article className="team-card">
      <Text as="div" size="callout" weight="medium">{task.title}</Text>
      {task.detail ? <Text as="div" size="caption" tone="secondary" lines={3}>{task.detail}</Text> : null}
      {task.blocker ? <Text as="div" size="caption" tone="danger">{task.blocker}</Text> : null}
      <HStack gap={6} align="center" wrap>
        <ChoicePicker selection={task.botId ?? ''} label={`Owner of ${task.title}`} options={ownerOptions} onChange={(id) => void run(`owner-${task.id}`, () => updateTask(store, task.id, { botId: id }))} />
        <ChoicePicker<TaskState> selection={task.state} label={`State of ${task.title}`} options={STATE_ORDER.map((id) => ({ id, label: tr(STATE_LABELS[id]) }))} onChange={(next) => {
          if (next === 'blocked' && !task.blocker) { setBlocking(true); return }
          void run(`state-${task.id}`, () => updateTask(store, task.id, { state: next }))
        }} />
      </HStack>
      {blocking ? (
        <HStack gap={6}>
          <input className="field-box" value={blocker} aria-label={tr('Blocker')} placeholder={tr('What is it waiting on?')} onChange={(e) => setBlocker(e.target.value)} autoFocus />
          <Button
            kind="secondary"
            disabled={!blocker.trim() || busy !== null}
            onClick={() => void run(`block-${task.id}`, async () => {
              await updateTask(store, task.id, { state: 'blocked', blocker: blocker.trim() })
              setBlocking(false)
            })}
          >
            {tr('Block')}
          </Button>
        </HStack>
      ) : null}
      {task.conversation || task.routineId ? (
        <HStack gap={8} className="team-card-links">
          {task.conversation ? <Text size="caption" tone="tertiary">💬 {nameOf(data, task.conversation.botId)}</Text> : null}
          {task.routineId ? <Text size="caption" tone="tertiary">⏱ {task.routineId}</Text> : null}
        </HStack>
      ) : null}
      {task.evidence.length ? (
        <VStack gap={2} className="team-evidence">
          {task.evidence.slice(-3).map((item, i) => (
            <Text key={i} size="caption" tone="tertiary" lines={2}>{item.text}</Text>
          ))}
        </VStack>
      ) : null}
      <HStack gap={6}>
        <input className="field-box" value={evidence} aria-label={tr('Evidence')} placeholder={tr('Leave evidence')} onChange={(e) => setEvidence(e.target.value)} />
        <IconButton
          title={tr('Add evidence to {name}').replace('{name}', task.title)}
          icon="plus"
          disabled={!evidence.trim() || busy !== null}
          onClick={() => void run(`evidence-${task.id}`, async () => {
            await updateTask(store, task.id, { evidence: evidence.trim() })
            setEvidence('')
          })}
        />
      </HStack>
    </article>
  )
}
