import { useCallback, useState } from 'react'
import { Button, ChoicePicker, IconButton } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text, type Tone } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { actionValues, useRoutineTools, type ToolAction, type ToolCard } from '../../store/routine-tools'
import './routine-tools.css'

/** What a card asks the app to do outside the page (opening Extensions). */
export type ToolIntent = 'marketplace'

/** The host's routine tools: load planner, pipelines, webhook inspector, templates and run comparison. */
export function RoutineToolsView({ botId, onIntent }: { botId: string; onIntent?: (intent: ToolIntent) => void }) {
  const tr = useTr()
  const tools = useRoutineTools(botId)
  const disabled = tools.busy || tools.offline
  // The action just sent, so a slow one says what it's doing (a restore asks first).
  const [saving, setSaving] = useState<string | null>(null)
  const perform = useCallback(async (name: string, values: Record<string, unknown>) => {
    if (name === 'openMarketplace') {
      onIntent?.('marketplace')
      return
    }
    await tools.perform(name, values)
  }, [tools, onIntent])
  return <VStack gap={16}>
    <HStack gap={8}>
      <IconButton title="Refresh routine tools" icon="arrow.clockwise" disabled={disabled} onClick={() => void tools.refresh()} />
      {tools.busy ? <Text tone="secondary" role="status">{tr('Loading routine tools…')}</Text> : null}
      {/* A file the page made (a run export) is saved where the person picks. */}
      {tools.exportFile ? <Button kind="secondary" disabled={tools.busy} onClick={() => void tools.saveExport()}>{tr('Save {name}').replace('{name}', tools.exportFile.name)}</Button> : null}
      {saving ? <Text tone="secondary" role="status">{saving}</Text> : null}
      {tools.notice ? <Text tone="secondary" role="status">{tools.notice}</Text> : null}
    </HStack>
    {tools.offline ? <Text tone="secondary">{tr('Offline. Reconnect to use routine tools.')}</Text> : null}
    {tools.error ? <Text tone="danger">{tools.error} — {tr('Refresh to retry. An older host may need an update.')}</Text> : null}
    {tools.data?.cards.map((card, i) => <ToolCardView key={`${tools.data?.section}-${i}-${card.title}`} card={card} disabled={disabled} perform={perform} save={setSaving} />)}
  </VStack>
}

function ToolCardView({ card, disabled, perform, save }: { card: ToolCard; disabled: boolean; perform: (name: string, values: Record<string, unknown>) => Promise<void>; save: (text: string | null) => void }) {
  return <VStack gap={8} className={`routine-tools-section${card.warn ? ' routine-tools-warn' : ''}`}>
    <Text weight="semibold">{card.title}</Text>
    {card.detail ? <Detail text={card.detail} diff={card.diff} pre={card.pre} filename={card.filename} /> : null}
    {card.columns ? <div className="routine-tools-columns">{card.columns.map((column) => <VStack key={column.title} gap={6}>
      <Text weight="semibold">{column.title}</Text>
      <Detail text={column.detail} />
    </VStack>)}</div> : null}
    {card.actions.map((action, index) => <ToolForm key={`${action.name}-${index}`} action={action} disabled={disabled} perform={perform} save={save} />)}
  </VStack>
}

function lineTone(line: string): Tone | undefined {
  if (line.startsWith('+ ')) return 'added'
  if (line.startsWith('− ')) return 'removed'
  return undefined
}

/** A host-written detail; a diff tints its added and removed lines, a file keeps its lines whole. */
function Detail({ text, diff = false, pre = false, filename }: { text: string; diff?: boolean; pre?: boolean; filename?: string }) {
  if (pre) return <pre className="routine-tools-file" aria-label={filename}>{text}</pre>
  if (!diff) return <Text className="routine-tools-detail">{text}</Text>
  return <VStack gap={0} className="routine-tools-detail">
    {text.split('\n').map((line, i) => <Text key={i} mono tone={lineTone(line) ?? 'text'}>{line || ' '}</Text>)}
  </VStack>
}

function ToolForm({ action, disabled, perform, save }: { action: ToolAction; disabled: boolean; perform: (name: string, values: Record<string, unknown>) => Promise<void>; save: (text: string | null) => void }) {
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
    {action.submitOnChange ? null : <HStack><Button kind={action.fields.length ? 'primary' : 'secondary'} disabled={disabled} onClick={() => { save(action.label); void perform(action.name, values).finally(() => save(null)) }}>{action.label}</Button></HStack>}
  </VStack>
}
