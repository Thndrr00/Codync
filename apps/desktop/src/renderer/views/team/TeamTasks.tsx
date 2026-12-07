import { useState } from 'react'
import { Button, ChoicePicker, IconButton } from '../../components/Controls'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import type { BotStore } from '../../store/bot-store'
import {
  STATE_LABELS,
  STATE_ORDER,
  createTask,
  nameOf,
  updateTask,
  type RunAction,
  type TaskState,
  type TeamOverview,
  type TeamTask,
} from './team'

/** The task board: cards by state, with an owner, blocker and evidence. */
export function TeamTasks({ data, store, busy, run }: { data: TeamOverview; store: BotStore; busy: string | null; run: RunAction }) {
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
