import { useEffect, useMemo, useState } from 'react'
import { Button, ChoicePicker, Disclosure } from '../../components/Controls'
import { useModel } from '../../lib/observable'
import { useStore } from '../../store/context'
import { useTr } from '../../lib/use-language'
import { MemoryWorkbenchStore } from '../../store/memory-workbench-store'
import { memoryArguments, type MemoryAction } from '../../../shared/memory-workbench'
import './memory-workbench.css'

/** Linked-node browser and host-defined memory actions. Drafts survive errors and refreshes. */
export function MemoryWorkbench({ botId, rev }: { botId: string; rev: number | undefined }) {
  const host = useStore()
  const tr = useTr()
  const model = useModel(useMemo(() => new MemoryWorkbenchStore(botId, () => host.ready()), [botId, host]))
  const [sectionId, setSection] = useState('graph')
  const [selected, select] = useState<string | null>(null)
  const [expanded, expand] = useState(false)
  const [form, setForm] = useState<MemoryAction | null>(null)
  const [args, setArgs] = useState<Record<string, string>>({})
  const [confirming, confirm] = useState(false)
  useEffect(() => { void model.load() }, [model, rev])
  const section = model.view?.sections.find((s) => s.id === sectionId) ?? model.view?.sections[0]
  const node = section?.items.find((n) => n.id === selected) ?? section?.items[0]
  function open(action: MemoryAction) { setForm(action); setArgs(memoryArguments(action)); confirm(false) }
  async function submit() {
    if (!form) return
    if (form.confirmation && !confirming) { confirm(true); return }
    if (await model.act(form, args, confirming)) { setForm(null); confirm(false) }
  }
  return <div className="memory-workbench">
    <div className="memory-workbench-actions">
      {model.view && <ChoicePicker selection={section?.id ?? ''} options={model.view.sections.map((s) => ({ id: s.id, label: s.title }))}
        onChange={(id) => { setSection(id); select(null); expand(id !== 'graph') }} />}
      <Button kind="secondary" disabled={model.busy} onClick={() => void model.load()}>Refresh</Button>
    </div>
    {model.error && <p role="alert" className="memory-error">{model.error}</p>}
    {!model.view && !model.error && <p role="status">{tr('Loading memory tools…')}</p>}
    {section && <>
      <p className="memory-muted">{tr(section.detail)}</p>
      <div className="memory-workbench-actions">{section.actions.map((action) => <Button key={action.id} kind="secondary" disabled={model.busy || form !== null} onClick={() => open(action)}>{action.label}</Button>)}</div>
      {section.items.length === 0 && <p className="memory-muted">{tr('Nothing here yet.')}</p>}
      {section.items.length > 0 && <div className="memory-workbench-columns">
        <nav aria-label={tr(section.title)} className="memory-workbench-nodes">{section.items.map((item) => <Button key={item.id} kind="secondary" aria-pressed={item.id === node?.id}
          onClick={() => { select(item.id); expand(section.id !== 'graph') }}>{item.title}</Button>)}</nav>
        {node && <article className="memory-workbench-node">
          <strong>{node.title}</strong><p className="memory-muted">{node.detail}</p>
          {node.links.length > 0 && <nav aria-label={tr('Linked notes')} className="memory-workbench-actions">{node.links.map((link) => <Button key={link.id} kind="secondary" onClick={() => { select(link.id); expand(false) }}>{link.label}</Button>)}</nav>}
          <Disclosure label={section.id === 'graph' ? 'Contents and history' : 'Details'} expanded={expanded} onToggle={() => expand(!expanded)}><pre className="memory-workbench-text">{node.text}</pre></Disclosure>
          <div className="memory-workbench-actions">{node.actions.map((action, i) => <Button key={`${action.id}:${i}`} kind="secondary" disabled={model.busy || form !== null} onClick={() => open(action)}>{action.label}</Button>)}</div>
        </article>}
      </div>}
    </>}
    {form && <div className="memory-workbench-form">
      <strong>{tr(form.label)}</strong>
      {form.fields.map((field) => <label key={field.key} className="memory-workbench-field"><span>{tr(field.label)}</span>
        {field.options.length ? <ChoicePicker selection={args[field.key] ?? ''} options={field.options} onChange={(value) => { setArgs({ ...args, [field.key]: value }); confirm(false) }} />
          : field.multiline ? <textarea rows={10} value={args[field.key] ?? ''} disabled={model.busy} onChange={(event) => { setArgs({ ...args, [field.key]: event.target.value }); confirm(false) }} />
            : <input value={args[field.key] ?? ''} disabled={model.busy} onChange={(event) => { setArgs({ ...args, [field.key]: event.target.value }); confirm(false) }} />}
      </label>)}
      {confirming && <p role="alert">{tr(form.confirmation)}</p>}
      <div className="memory-workbench-actions"><Button disabled={model.busy} onClick={() => void submit()}>{model.busy ? 'Saving…' : confirming ? 'Confirm change' : 'Apply'}</Button>
        <Button kind="secondary" disabled={model.busy} onClick={() => { setForm(null); confirm(false) }}>Cancel</Button></div>
    </div>}
  </div>
}
