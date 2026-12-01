import { useState } from 'react'
import { Button, ChoicePicker, IconButton } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text, type Tone } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { actionValues, useRoutineTools, type ToolAction, type ToolCard } from '../../store/routine-tools'
import './routine-tools.css'

/** The host's routine tools: load planner, pipelines, webhook inspector, templates and run comparison. */
export function RoutineToolsView({ botId }: { botId: string }) {
  const tr = useTr()
  const tools = useRoutineTools(botId)
  const disabled = tools.busy || tools.offline
  return <VStack gap={16}>
    <HStack gap={8}>
      <IconButton title="Refresh routine tools" icon="arrow.clockwise" disabled={disabled} onClick={() => void tools.refresh()} />
      {tools.busy ? <Text tone="secondary" role="status">{tr('Loading routine tools…')}</Text> : null}
    </HStack>
    {tools.offline ? <Text tone="secondary">{tr('Offline. Reconnect to use routine tools.')}</Text> : null}
    {tools.error ? <Text tone="danger">{tools.error} — {tr('Refresh to retry. An older host may need an update.')}</Text> : null}
    {tools.data?.cards.map((card, i) => <ToolCardView key={`${tools.data?.section}-${i}-${card.title}`} card={card} disabled={disabled} perform={tools.perform} />)}
  </VStack>
}

function ToolCardView({ card, disabled, perform }: { card: ToolCard; disabled: boolean; perform: (name: string, values: Record<string, unknown>) => Promise<void> }) {
  return <VStack gap={8} className="routine-tools-section">
    <Text weight="semibold">{card.title}</Text>
    {card.detail ? <Detail text={card.detail} diff={card.diff} /> : null}
    {card.columns ? <div className="routine-tools-columns">{card.columns.map((column) => <VStack key={column.title} gap={6}>
      <Text weight="semibold">{column.title}</Text>
      <Detail text={column.detail} />
    </VStack>)}</div> : null}
    {card.actions.map((action, index) => <ToolForm key={`${action.name}-${index}`} action={action} disabled={disabled} perform={perform} />)}
  </VStack>
}

function lineTone(line: string): Tone | undefined {
  if (line.startsWith('+ ')) return 'added'
  if (line.startsWith('− ')) return 'removed'
  return undefined
}

/** A host-written detail; a diff tints its added and removed lines. */
function Detail({ text, diff = false }: { text: string; diff?: boolean }) {
  if (!diff) return <Text className="routine-tools-detail">{text}</Text>
  return <VStack gap={0} className="routine-tools-detail">
    {text.split('\n').map((line, i) => <Text key={i} mono tone={lineTone(line) ?? 'text'}>{line || ' '}</Text>)}
  </VStack>
}

function ToolForm({ action, disabled, perform }: { action: ToolAction; disabled: boolean; perform: (name: string, values: Record<string, unknown>) => Promise<void> }) {
  const [draft, setDraft] = useState<Record<string, string>>({})
  const values = actionValues(action, draft)
  const choose = (key: string, value: string) => {
    const next = { ...draft, [key]: value }
    setDraft(next)
    if (action.submitOnChange && !disabled) void perform(action.name, actionValues(action, next))
  }
  return <VStack gap={10} className="routine-tools-form">
    {action.fields.map((field) => <VStack key={field.key} gap={6}>
      <Text tone="secondary">{field.label}</Text>
      {field.options.length
        ? <ChoicePicker selection={String(values[field.key] ?? '')} options={field.options.map((o) => ({ id: o.value, label: o.label }))} onChange={(id) => choose(field.key, id)} />
        : <input className="routine-input" aria-label={field.label} value={String(values[field.key] ?? '')} disabled={disabled} onChange={(e) => setDraft((d) => ({ ...d, [field.key]: e.target.value }))} />}
    </VStack>)}
    {action.submitOnChange ? null : <HStack><Button kind={action.fields.length ? 'primary' : 'secondary'} disabled={disabled} onClick={() => void perform(action.name, values)}>{action.label}</Button></HStack>}
  </VStack>
}
