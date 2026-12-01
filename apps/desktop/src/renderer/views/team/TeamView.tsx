import { useCallback, useEffect, useMemo, useState } from 'react'
import { Button, ChoicePicker, IconButton, ProgressBar } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { SlidingTabs } from '../../components/SlidingTabs'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import type { BotStore } from '../../store/bot-store'
import {
  HANDOFF_LABELS,
  ROLE_DETAILS,
  ROLE_LABELS,
  STATE_LABELS,
  STATE_ORDER,
  createTask,
  loadTeam,
  messageOf,
  nameOf,
  sendHandoff,
  setRole,
  teamAction,
  updateTask,
  type TeamHandoff,
  type TeamNode,
  type TeamOverview,
  type TeamRole,
  type TeamTask,
  type TeamTab,
  type TaskState,
} from './team'
import './team.css'

const STATUS_LABELS: Record<string, string> = {
  idle: 'Idle',
  working: 'Working',
  needsInput: 'Needs you',
  error: 'Error',
}

/** The team screen: control room, task board, handoffs and the role matrix. */
export function TeamView({ store }: { store: BotStore | null }) {
  const tr = useTr()
  const [tab, setTab] = useState<TeamTab>('room')
  const [data, setData] = useState<TeamOverview | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState<string | null>(null)

  const reload = useCallback(async () => {
    if (!store) return
    try {
      setData(await loadTeam(store))
      setError(null)
    } catch (e) {
      if (!store.isOffline) setError(messageOf(e))
    }
  }, [store])

  useEffect(() => {
    if (!store) return
    let stopped = false
    let timer: ReturnType<typeof setTimeout> | undefined
    const tick = async () => {
      if (stopped) return
      await reload()
      if (!stopped) timer = setTimeout(tick, 8000)
    }
    void tick()
    return () => {
      stopped = true
      clearTimeout(timer)
    }
  }, [store, reload])

  const run = useCallback(async (label: string, work: () => Promise<unknown>) => {
    setBusy(label)
    setError(null)
    try {
      await work()
      await reload()
    } catch (e) {
      setError(messageOf(e))
    } finally {
      setBusy(null)
    }
  }, [reload])

  if (!store) {
    return <Text as="div" tone="secondary" className="team-empty">{tr('This computer is not connected.')}</Text>
  }

  return (
    <VStack gap={14} className="team-view">
      <SlidingTabs<TeamTab>
        value={tab}
        onChange={setTab}
        ariaLabel={tr('Team')}
        items={[
          { id: 'room', label: tr('Control room'), badge: data?.summary.blocked || undefined },
          { id: 'tasks', label: tr('Tasks'), badge: data?.summary.tasksOpen || undefined },
          { id: 'handoffs', label: tr('Handoffs'), badge: data?.summary.handoffsActive || undefined },
          { id: 'roles', label: tr('Roles') },
        ]}
      />
      {error ? <Text as="div" size="callout" tone="danger">{error}</Text> : null}
      {!data ? <Text as="div" size="callout" tone="secondary">{tr('Loading the team…')}</Text> : null}
      {data && tab === 'room' ? (
        <Room data={data} store={store} busy={busy} run={run} />
      ) : null}
      {data && tab === 'tasks' ? (
        <Tasks data={data} store={store} busy={busy} run={run} />
      ) : null}
      {data && tab === 'handoffs' ? (
        <Handoffs data={data} store={store} busy={busy} run={run} />
      ) : null}
      {data && tab === 'roles' ? (
        <Roles data={data} store={store} busy={busy} run={run} />
      ) : null}
    </VStack>
  )
}

function Room({ data, store, busy, run }: { data: TeamOverview; store: BotStore; busy: string | null; run: (label: string, work: () => Promise<unknown>) => Promise<void> }) {
  const tr = useTr()
  const positions = useMemo(() => graphPositions(data), [data])
  const lead = data.nodes.find((node) => node.lead)
  return (
    <VStack gap={14} className="team-room">
      <HStack gap={10} className="team-summary">
        <Summary label={tr('Bots')} value={data.summary.bots} icon="person.2" />
        <Summary label={tr('Working')} value={data.summary.working} icon="bolt" tone={data.summary.working ? 'accent' : 'secondary'} />
        <Summary label={tr('Blocked')} value={data.summary.blocked} icon="exclamationmark.triangle" tone={data.summary.blocked ? 'danger' : 'secondary'} />
        <Summary label={tr('Tasks open')} value={data.summary.tasksOpen} icon="checklist" tone="secondary" />
        <Summary label={tr('Handoffs')} value={data.summary.handoffsActive} icon="arrow.triangle.swap" tone="secondary" />
      </HStack>

      <section className="team-panel">
        <HStack align="center">
          <Text as="h3" size="body" weight="semibold">{tr(lead ? `${lead.name}'s control room` : 'Live team')}</Text>
          <Spacer />
          <Text size="caption" tone="tertiary">{tr('Updates every 8 seconds')}</Text>
        </HStack>
        <div className="team-graph-wrap">
          <svg className="team-graph" viewBox="0 0 760 260" role="img" aria-label={tr('Live team graph')}>
            {data.links.map((link, i) => {
              const from = positions.get(link.from)
              const to = positions.get(link.to)
              if (!from || !to) return null
              return (
                <line
                  key={i}
                  x1={from.x}
                  y1={from.y}
                  x2={to.x}
                  y2={to.y}
                  className={`team-link ${link.kind} ${link.status ?? ''}`}
                />
              )
            })}
            {positions.size === 0 ? <text x="380" y="130" className="team-graph-empty">{tr('No bots yet.')}</text> : null}
            {data.nodes.map((node) => {
              const at = positions.get(node.botId)
              if (!at) return null
              return (
                <g key={node.botId} className={`team-node ${node.status}${node.lead ? ' lead' : ''}`}>
                  <circle cx={at.x} cy={at.y} r={node.lead ? 26 : 19} />
                  {node.lead ? <path d={`M${at.x} ${at.y - 36} l5 9 10 1 -7 7 2 10 -10 -5 -10 5 2 -10 -7 -7 10 -1z`} className="team-star" /> : null}
                  <text x={at.x} y={at.y + (node.lead ? 44 : 34)} textAnchor="middle" className="team-node-name">
                    {shortName(node.name)}
                  </text>
                  <text x={at.x} y={at.y + 4} textAnchor="middle" className="team-node-initial">{initial(node.name)}</text>
                </g>
              )
            })}
            {data.groups.map((group) => {
              const at = positions.get(group.botId)
              if (!at) return null
              return (
                <g key={group.botId} className="team-node group">
                  <rect x={at.x - 15} y={at.y - 13} width={30} height={26} rx={8} />
                  <text x={at.x} y={at.y + 34} textAnchor="middle" className="team-node-name">{shortName(group.name)}</text>
                  <text x={at.x} y={at.y + 4} textAnchor="middle" className="team-node-initial">{group.members.length}</text>
                </g>
              )
            })}
          </svg>
        </div>
        <HStack gap={14} className="team-legend">
          <Legend tone="working" label={tr('Working')} />
          <Legend tone="needsInput" label={tr('Needs you')} />
          <Legend tone="idle" label={tr('Idle')} />
          <Legend tone="error" label={tr('Error')} />
          <span className="team-legend-line group" />{tr('Group')}
          <span className="team-legend-line handoff" />{tr('Handoff')}
        </HStack>
      </section>

      <div className="team-columns">
        <section className="team-panel">
          <Text as="h3" size="body" weight="semibold">{tr('Current work')}</Text>
          <VStack gap={4} className="team-rows">
            {data.nodes.map((node) => (
              <WorkRow key={node.botId} node={node} store={store} busy={busy} run={run} />
            ))}
          </VStack>
        </section>
        <section className="team-panel">
          <Text as="h3" size="body" weight="semibold">{tr('Blockers')}</Text>
          {data.blockers.length === 0 ? (
            <Text as="div" size="callout" tone="tertiary">{tr('Nothing is blocked.')}</Text>
          ) : (
            <VStack gap={6} className="team-rows">
              {data.blockers.map((blocker, i) => (
                <HStack key={i} gap={8} align="start" className="team-blocker">
                  <Icon name={blocker.kind === 'approval' ? 'hand.raised' : blocker.kind === 'routine' ? 'clock.badge.exclamationmark' : 'exclamationmark.triangle'} size={14} />
                  <VStack gap={2} grow>
                    <Text size="callout" weight="medium">{blocker.title}</Text>
                    <Text size="caption" tone="secondary" lines={2}>{blocker.detail || nameOf(data, blocker.botId)}</Text>
                    <Text size="caption" tone="tertiary">{nameOf(data, blocker.botId)}</Text>
                  </VStack>
                  {blocker.kind === 'task' && blocker.taskId ? (
                    <Button kind="secondary" disabled={busy !== null} onClick={() => void run(`clear-${blocker.taskId}`, () => teamAction(store, 'clearBlocker', { taskId: blocker.taskId! }))}>
                      {tr('Clear')}
                    </Button>
                  ) : null}
                </HStack>
              ))}
            </VStack>
          )}
        </section>
      </div>

      <section className="team-panel">
        <Text as="h3" size="body" weight="semibold">{tr('Budgets today')}</Text>
        <VStack gap={6} className="team-rows">
          {data.nodes.map((node) => {
            const limit = node.budget.limit
            const share = limit ? Math.min(1, node.budget.used / limit) : 0
            return (
              <HStack key={node.botId} gap={10} align="center" className="team-budget">
                <Text size="callout" className="team-budget-name" truncate>{node.name}</Text>
                <div className="team-budget-bar">
                  <ProgressBar value={share} label={tr('Budget used by {name}').replace('{name}', node.name)} fill={share > 0.9 ? 'var(--danger)' : undefined} />
                </div>
                <Text size="caption" tone={share > 0.9 ? 'danger' : 'secondary'} tabular>
                  {limit ? `${node.budget.used.toLocaleString()} / ${limit.toLocaleString()}` : `${node.budget.used.toLocaleString()} ${tr('tokens')}`}
                </Text>
              </HStack>
            )
          })}
          {data.usage.length ? (
            <HStack gap={10} className="team-usage">
              {data.usage.map((provider) => (
                <Text key={provider.id} size="caption" tone={provider.percent > 85 ? 'danger' : 'secondary'}>
                  {provider.name} · {Math.round(provider.percent)}%
                </Text>
              ))}
            </HStack>
          ) : null}
        </VStack>
      </section>
    </VStack>
  )
}

function Summary({ label, value, icon, tone = 'text' }: { label: string; value: number; icon: string; tone?: 'text' | 'secondary' | 'accent' | 'danger' }) {
  return (
    <VStack gap={2} className="team-summary-card">
      <HStack gap={6} align="center">
        <Icon name={icon} size={14} />
        <Text size="title2" weight="semibold" tone={tone} tabular>{value}</Text>
      </HStack>
      <Text size="caption" tone="secondary">{label}</Text>
    </VStack>
  )
}

function Legend({ tone, label }: { tone: string; label: string }) {
  return <span className={`team-legend-item ${tone}`}><span className="team-legend-dot" />{label}</span>
}

function WorkRow({ node, store, busy, run }: { node: TeamNode; store: BotStore; busy: string | null; run: (label: string, work: () => Promise<unknown>) => Promise<void> }) {
  const tr = useTr()
  return (
    <HStack gap={10} align="center" className="team-work-row">
      <span className={`team-status ${node.status}`} title={tr(STATUS_LABELS[node.status])} />
      <VStack gap={1} grow>
        <HStack gap={6}>
          <Text size="callout" weight="medium">{node.name}</Text>
          {node.lead ? <Text size="caption" tone="accent">{tr('Lead')}</Text> : null}
        </HStack>
        <Text size="caption" tone="secondary" lines={1}>{node.activity || tr(STATUS_LABELS[node.status])}</Text>
      </VStack>
      {node.tasks ? <Text size="caption" tone="tertiary">{node.tasks} {tr('open')}</Text> : null}
      <Button kind="secondary" disabled={!node.canAskSummary || busy !== null} onClick={() => void run(`summary-${node.botId}`, () => teamAction(store, 'askSummary', { botId: node.botId }))}>
        {tr('Summary')}
      </Button>
      <IconButton title={tr('Pause')} icon="pause.fill" disabled={!node.canPause || busy !== null} onClick={() => void run(`pause-${node.botId}`, () => teamAction(store, 'pause', { botId: node.botId }))} />
    </HStack>
  )
}

function Tasks({ data, store, busy, run }: { data: TeamOverview; store: BotStore; busy: string | null; run: (label: string, work: () => Promise<unknown>) => Promise<void> }) {
  const tr = useTr()
  const [adding, setAdding] = useState(false)
  const [title, setTitle] = useState('')
  const [owner, setOwner] = useState('')
  const [state, setState] = useState<TaskState>('todo')
  const [link, setLink] = useState('')
  const ownerOptions = [{ id: '', label: tr('Unassigned') }, ...data.nodes.map((node) => ({ id: node.botId, label: node.name }))]
  const add = () => run('create-task', async () => {
    await createTask(store, { title, botId: owner || undefined, state, conversation: link ? { botId: link } : undefined })
    setTitle('')
    setAdding(false)
  })
  return (
    <VStack gap={12} className="team-tasks">
      <HStack align="center">
        <Text size="callout" tone="secondary">{tr('Every card keeps its conversation, routine and evidence.')}</Text>
        <Spacer />
        <Button onClick={() => setAdding((on) => !on)}>{tr(adding ? 'Cancel' : 'New task')}</Button>
      </HStack>
      {adding ? (
        <div className="team-form">
          <input className="field-box" value={title} aria-label={tr('Task title')} placeholder={tr('What needs doing?')} onChange={(e) => setTitle(e.target.value)} autoFocus />
          <HStack gap={8}>
            <ChoicePicker selection={owner} options={ownerOptions} onChange={setOwner} />
            <ChoicePicker<TaskState> selection={state} options={STATE_ORDER.map((id) => ({ id, label: tr(STATE_LABELS[id]) }))} onChange={setState} />
            <ChoicePicker selection={link} options={[{ id: '', label: tr('No chat') }, ...data.nodes.map((node) => ({ id: node.botId, label: node.name }))]} onChange={setLink} />
            <Spacer />
            <Button disabled={!title.trim() || busy !== null} onClick={() => void add()}>{tr('Add task')}</Button>
          </HStack>
        </div>
      ) : null}
      <div className="team-board">
        {STATE_ORDER.map((column) => (
          <section key={column} className={`team-column ${column}`}>
            <HStack gap={6} align="center" className="team-column-head">
              <Text size="callout" weight="semibold">{tr(STATE_LABELS[column])}</Text>
              <Text size="caption" tone="tertiary">{data.tasks.filter((task) => task.state === column).length}</Text>
            </HStack>
            <VStack gap={8}>
              {data.tasks.filter((task) => task.state === column).map((task) => (
                <TaskCard key={task.id} task={task} data={data} store={store} busy={busy} run={run} />
              ))}
            </VStack>
          </section>
        ))}
      </div>
    </VStack>
  )
}

function TaskCard({ task, data, store, busy, run }: { task: TeamTask; data: TeamOverview; store: BotStore; busy: string | null; run: (label: string, work: () => Promise<unknown>) => Promise<void> }) {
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
        <ChoicePicker selection={task.botId ?? ''} options={ownerOptions} onChange={(id) => void run(`owner-${task.id}`, () => updateTask(store, task.id, { botId: id }))} />
        <ChoicePicker<TaskState> selection={task.state} options={STATE_ORDER.map((id) => ({ id, label: tr(STATE_LABELS[id]) }))} onChange={(next) => {
          if (next === 'blocked' && !task.blocker) { setBlocking(true); return }
          void run(`state-${task.id}`, () => updateTask(store, task.id, { state: next }))
        }} />
      </HStack>
      {blocking ? (
        <HStack gap={6}>
          <input className="field-box" value={blocker} aria-label={tr('Blocker')} placeholder={tr('What is it waiting on?')} onChange={(e) => setBlocker(e.target.value)} autoFocus />
          <Button kind="secondary" disabled={!blocker.trim() || busy !== null} onClick={() => void run(`block-${task.id}`, async () => {
            await updateTask(store, task.id, { state: 'blocked', blocker: blocker.trim() })
            setBlocking(false)
          })}>{tr('Block')}</Button>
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
        <IconButton title={tr('Add evidence')} icon="plus" disabled={!evidence.trim() || busy !== null} onClick={() => void run(`evidence-${task.id}`, async () => {
          await updateTask(store, task.id, { evidence: evidence.trim() })
          setEvidence('')
        })} />
      </HStack>
    </article>
  )
}

function Handoffs({ data, store, busy, run }: { data: TeamOverview; store: BotStore; busy: string | null; run: (label: string, work: () => Promise<unknown>) => Promise<void> }) {
  const tr = useTr()
  const [adding, setAdding] = useState(false)
  const [title, setTitle] = useState('')
  const [context, setContext] = useState('')
  const [target, setTarget] = useState('')
  const [remote, setRemote] = useState('')
  const [taskId, setTaskId] = useState('')
  const targetOptions = [{ id: '', label: tr('Choose by health and load') }, ...data.nodes.map((node) => ({ id: node.botId, label: node.name }))]
  const taskOptions = [{ id: '', label: tr('New card') }, ...data.tasks.filter((task) => task.state !== 'done').map((task) => ({ id: task.id, label: task.title }))]
  const send = () => run('handoff', async () => {
    await sendHandoff(store, { title, context, toBotId: (target || remote.trim()) || undefined, taskId: taskId || undefined })
    setTitle('')
    setContext('')
    setAdding(false)
  })
  return (
    <VStack gap={12} className="team-handoffs">
      <HStack align="center">
        <Text size="callout" tone="secondary">{tr('Work leaves with its context and comes back to the origin.')}</Text>
        <Spacer />
        <Button onClick={() => setAdding((on) => !on)}>{tr(adding ? 'Cancel' : 'Hand off work')}</Button>
      </HStack>
      {adding ? (
        <div className="team-form">
          <input className="field-box" value={title} aria-label={tr('Handoff title')} placeholder={tr('What is being handed off?')} onChange={(e) => setTitle(e.target.value)} autoFocus />
          <textarea className="field-box team-context" value={context} aria-label={tr('Context package')} placeholder={tr('Everything the receiving bot needs: goal, files, constraints, what done means.')} onChange={(e) => setContext(e.target.value)} />
          <HStack gap={8} wrap>
            <ChoicePicker selection={target} options={targetOptions} onChange={setTarget} />
            <input className="field-box" value={remote} aria-label={tr('Bot on another computer')} placeholder={tr('name@computer')} onChange={(e) => setRemote(e.target.value)} />
            <ChoicePicker selection={taskId} options={taskOptions} onChange={setTaskId} />
            <Spacer />
            <Button disabled={!title.trim() || !context.trim() || busy !== null} onClick={() => void send()}>{tr('Hand off')}</Button>
          </HStack>
        </div>
      ) : null}
      {data.handoffs.length === 0 ? (
        <Text as="div" size="callout" tone="tertiary">{tr('No handoffs yet.')}</Text>
      ) : (
        <VStack gap={8}>
          {data.handoffs.map((handoff) => <HandoffRow key={handoff.id} handoff={handoff} data={data} />)}
        </VStack>
      )}
    </VStack>
  )
}

function HandoffRow({ handoff, data }: { handoff: TeamHandoff; data: TeamOverview }) {
  const tr = useTr()
  return (
    <article className={`team-card handoff ${handoff.status}`}>
      <HStack gap={8} align="center">
        <Text weight="medium">{handoff.title}</Text>
        <Spacer />
        <span className={`team-badge ${handoff.status}`}>{tr(HANDOFF_LABELS[handoff.status])}</span>
      </HStack>
      <Text size="caption" tone="secondary">
        {nameOf(data, handoff.fromBotId)} → {nameOf(data, handoff.toBotId)}
        {handoff.computer ? ` · ${handoff.computer}` : ''}
      </Text>
      <Text size="caption" tone="tertiary" lines={2}>{handoff.result ?? handoff.error ?? handoff.context}</Text>
      {handoff.taskId ? <Text size="caption" tone="tertiary">{tr('Task')} · {data.tasks.find((task) => task.id === handoff.taskId)?.title ?? handoff.taskId}</Text> : null}
    </article>
  )
}

function Roles({ data, store, busy, run }: { data: TeamOverview; store: BotStore; busy: string | null; run: (label: string, work: () => Promise<unknown>) => Promise<void> }) {
  const tr = useTr()
  return (
    <VStack gap={14} className="team-roles">
      <section className="team-panel">
        <HStack align="center">
          <Text as="h3" size="body" weight="semibold">{tr('Who can do what')}</Text>
          <Spacer />
          <Text size="caption" tone="tertiary">{tr('Also kept in Diagnostics → Audit log.')}</Text>
        </HStack>
        <table className="team-matrix">
          <thead>
            <tr>
              <th>{tr('Role')}</th>
              <th>{tr('Chat')}</th>
              <th>{tr('Approve')}</th>
              <th>{tr('Change rules')}</th>
              <th>{tr('Install extensions')}</th>
              <th>{tr('View artifacts')}</th>
            </tr>
          </thead>
          <tbody>
            {data.roleMatrix.map((row) => (
              <tr key={row.role}>
                <td><Text weight="medium">{tr(ROLE_LABELS[row.role])}</Text><Text as="div" size="caption" tone="tertiary">{tr(ROLE_DETAILS[row.role])}</Text></td>
                <td>{mark(row.chat)}</td>
                <td>{mark(row.approve)}</td>
                <td>{mark(row.changeRules)}</td>
                <td>{mark(row.installExtensions)}</td>
                <td>{mark(row.viewArtifacts)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>
      {data.audit.length ? (
        <section className="team-panel">
          <Text as="h3" size="body" weight="semibold">{tr('Recent changes')}</Text>
          <VStack gap={3} className="team-rows">
            {data.audit.slice(0, 8).map((line, i) => (
              <HStack key={i} gap={8}>
                <Text size="caption" tone="secondary" className="team-audit-time">
                  {new Date(line.at).toLocaleString(undefined, { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' })}
                </Text>
                <Text size="caption" grow>{tr(line.action)}</Text>
                <Text size="caption" tone="tertiary" truncate>{line.detail}</Text>
              </HStack>
            ))}
          </VStack>
        </section>
      ) : null}
      {data.roles.map((bot) => (
        <section key={bot.botId} className="team-panel">
          <HStack align="center">
            <Text as="h3" size="body" weight="semibold">{bot.name}</Text>
            <Text size="caption" tone="tertiary">{tr(bot.kind === 'group' ? 'Group' : 'Bot')}</Text>
          </HStack>
          <VStack gap={4} className="team-rows">
            {bot.roles.map((actor) => (
              <HStack key={actor.actor} gap={10} align="center">
                <VStack gap={1} grow>
                  <HStack gap={6}>
                    <Text size="callout">{actor.name}</Text>
                    {actor.you ? <Text size="caption" tone="accent">{tr('You')}</Text> : null}
                    {!actor.assigned ? <Text size="caption" tone="tertiary">{tr('default')}</Text> : null}
                  </HStack>
                  <Text size="caption" tone="tertiary">{actor.platform}</Text>
                </VStack>
                {actor.actor === 'local' ? (
                  <Text size="callout" tone="secondary">{tr('Owner')}</Text>
                ) : (
                  <ChoicePicker<TeamRole>
                    selection={actor.role}
                    options={(Object.keys(ROLE_LABELS) as TeamRole[]).map((id) => ({ id, label: tr(ROLE_LABELS[id]) }))}
                    onChange={(role) => void run(`role-${bot.botId}-${actor.actor}`, () => setRole(store, bot.botId, actor.actor, role))}
                  />
                )}
              </HStack>
            ))}
            {bot.roles.length === 1 ? <Text size="caption" tone="tertiary">{tr('Pair a phone to give someone else a role.')}</Text> : null}
          </VStack>
        </section>
      ))}
    </VStack>
  )
}

function mark(on: boolean) {
  return on ? <Icon name="checkmark" size={13} /> : <Text tone="tertiary">—</Text>
}

function graphPositions(data: TeamOverview): Map<string, { x: number; y: number }> {
  const positions = new Map<string, { x: number; y: number }>()
  const lead = data.nodes.find((node) => node.lead)
  if (lead) positions.set(lead.botId, { x: 380, y: 54 })
  const rest = data.nodes.filter((node) => node !== lead)
  rest.forEach((node, i) => {
    const x = rest.length === 1 ? 380 : 70 + (i * 620) / Math.max(1, rest.length - 1)
    positions.set(node.botId, { x, y: 206 })
  })
  data.groups.forEach((group, i) => {
    positions.set(group.botId, { x: 100 + i * 130, y: 130 })
  })
  return positions
}

function shortName(name: string) {
  return name.length > 14 ? `${name.slice(0, 13)}…` : name
}

function initial(name: string) {
  return name.trim().slice(0, 1).toUpperCase() || '?'
}

