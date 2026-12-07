import { useState } from 'react'
import { Button, ChoicePicker, Switch } from '../../components/Controls'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import type { BotStore } from '../../store/bot-store'
import { HANDOFF_LABELS, closeHandoff, nameOf, sendHandoff, type RunAction, type TeamHandoff, type TeamOverview } from './team'

/** Handing work to another bot or computer with a context package. */
export function TeamHandoffs({ data, store, busy, run }: { data: TeamOverview; store: BotStore; busy: string | null; run: RunAction }) {
  const tr = useTr()
  const [adding, setAdding] = useState(false)
  const [title, setTitle] = useState('')
  const [context, setContext] = useState('')
  const [target, setTarget] = useState('')
  const [remote, setRemote] = useState('')
  const [taskId, setTaskId] = useState('')
  const [across, setAcross] = useState(false)
  const targetOptions = [{ id: '', label: tr('Choose by health and load') }, ...data.nodes.map((node) => ({ id: node.botId, label: node.name }))]
  const taskOptions = [{ id: '', label: tr('New card') }, ...data.tasks.filter((task) => task.state !== 'done').map((task) => ({ id: task.id, label: task.title }))]
  const send = () => run('handoff', async () => {
    await sendHandoff(store, {
      title,
      context,
      toBotId: (target || remote.trim()) || undefined,
      taskId: taskId || undefined,
      across: target || remote.trim() ? undefined : across,
    })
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
            <ChoicePicker selection={target} label={tr('Receiving bot')} options={targetOptions} onChange={setTarget} />
            <input className="field-box" value={remote} aria-label={tr('Bot on another computer')} placeholder={tr('name@computer')} onChange={(e) => setRemote(e.target.value)} />
            <ChoicePicker selection={taskId} label={tr('Task')} options={taskOptions} onChange={setTaskId} />
            <Spacer />
            <Button disabled={!title.trim() || !context.trim() || busy !== null} hint="Sends the context package to the receiving bot." onClick={() => void send()}>
              {tr('Hand off')}
            </Button>
          </HStack>
          {!target && !remote.trim() ? (
            <Switch on={across} onChange={setAcross}>
              {tr('Across computers')}
            </Switch>
          ) : null}
        </div>
      ) : null}
      {data.handoffs.length === 0 ? (
        <Text as="div" size="callout" tone="tertiary">{tr('No handoffs yet.')}</Text>
      ) : (
        <VStack gap={8}>
          {data.handoffs.map((handoff) => <HandoffRow key={handoff.id} handoff={handoff} data={data} store={store} busy={busy} run={run} />)}
        </VStack>
      )}
    </VStack>
  )
}

function HandoffRow({ handoff, data, store, busy, run }: { handoff: TeamHandoff; data: TeamOverview; store: BotStore; busy: string | null; run: RunAction }) {
  const tr = useTr()
  const open = handoff.status === 'queued' || handoff.status === 'running'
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
      {open ? (
        <Button kind="secondary" disabled={busy !== null} onClick={() => void run(`close-${handoff.id}`, () => closeHandoff(store, handoff.id))}>
          {tr('Close handoff')}
        </Button>
      ) : null}
    </article>
  )
}
