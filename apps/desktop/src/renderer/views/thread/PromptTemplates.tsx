import { useEffect, useMemo, useState } from 'react'
import type { PromptTemplate } from '@shared/slash'
import { Button, IconButton } from '../../components/Controls'
import { ModalHeader } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useStore } from '../../store/context'
import { useTr } from '../../lib/use-language'
import './prompt-templates.css'

/** What a template's text names that the person fills before it is sent. */
const VARIABLE = /\{\{\s*([\w-]+)\s*\}\}/g
const BUILT_IN = new Set(['bot', 'computer', 'date', 'time', 'datetime'])

/** The variables in `text` the host doesn't fill on its own, once each, in order. */
function namedVariables(text: string): string[] {
  const names: string[] = []
  for (const match of text.matchAll(VARIABLE)) {
    const name = match[1]!
    if (!BUILT_IN.has(name) && !names.includes(name)) names.push(name)
  }
  return names
}

/**
 * The prompt templates of this bot's project: a saved prompt with `{{variables}}` the host fills
 * (`{{bot}}`, `{{date}}`) and the ones the person types. Pick one to fill it, or save a new one.
 * Filling validates the required variables before anything reaches the composer (`previewPromptTemplate`).
 */
export function PromptTemplates({ botId, insert, close }: { botId: string; insert: (text: string) => void; close: () => void }) {
  const store = useStore()
  const tr = useTr()
  const [templates, setTemplates] = useState<PromptTemplate[] | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [picking, setPicking] = useState<PromptTemplate | null>(null)
  const [values, setValues] = useState<Record<string, string>>({})
  const [preview, setPreview] = useState<{ text: string; missing: string[]; valid: boolean } | null>(null)
  const [name, setName] = useState('')
  const [text, setText] = useState('')
  const [editing, setEditing] = useState<PromptTemplate | null>(null)
  const [busy, setBusy] = useState(false)

  const load = async () => {
    try {
      const answer = await store.promptTemplates(botId)
      setTemplates(answer.templates)
      setError(null)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }
  useEffect(() => { void load() }, [store, botId])

  const savedNames = useMemo(() => new Set((templates ?? []).map((t) => t.name.toLowerCase())), [templates])

  const run = async (template: PromptTemplate, fill: Record<string, string>) => {
    try {
      const answer = await store.previewPromptTemplate(botId, template.id, fill)
      setPreview(answer)
      setError(null)
      return answer
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
      return null
    }
  }

  const pick = async (template: PromptTemplate) => {
    setPicking(template)
    setValues({})
    setPreview(null)
    // The host fills what it knows (`{{bot}}`, `{{date}}`) and names the required variables still empty.
    await run(template, {})
  }

  const save = async () => {
    if (busy || !name.trim() || !text.trim()) return
    setBusy(true); setError(null)
    try {
      await store.savePromptTemplate(botId, { id: editing?.id, name, text })
      setEditing(null); setName(''); setText('')
      await load()
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  const remove = async (template: PromptTemplate) => {
    try {
      await store.deletePromptTemplate(botId, template.id)
      if (picking?.id === template.id) setPicking(null)
      await load()
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }

  return <VStack className="prompt-templates">
    <ModalHeader title={tr('Project prompts')} subtitle={tr('Saved prompts for this bot’s workspace, with variables')} onClose={close} />
    {error ? <HStack gap={8}><Text tone="danger" grow>{error}</Text><Button kind="secondary" onClick={() => void load()}>{tr('Retry')}</Button></HStack> : null}
    {templates === null && !error ? <Text tone="secondary" role="status">{tr('Loading templates…')}</Text> : null}
    {templates !== null && !templates.length ? <Text tone="secondary">{tr('No prompt templates yet. Save one below.')}</Text> : null}
    <VStack gap={6}>
      {(templates ?? []).map((template) => (
        <HStack key={template.id} gap={8} className="prompt-template-row">
          <Button kind="secondary" disabled={busy} onClick={() => void pick(template)}>
            {template.name}{template.variables.length ? ` · ${template.variables.length}` : ''}
          </Button>
          <Text grow tone="tertiary" truncate>{template.description || template.text.replace(/\s+/g, ' ')}</Text>
          <IconButton title={tr('Edit')} icon="pencil" onClick={() => { setEditing(template); setName(template.name); setText(template.text) }} />
          <IconButton title={tr('Delete')} icon="trash" onClick={() => void remove(template)} />
        </HStack>
      ))}
    </VStack>
    {picking ? <VStack gap={6} className="prompt-template-fill">
      <Text weight="semibold">{picking.name}</Text>
      {picking.variables.map((variable) => (
        <label key={variable.name} className="prompt-template-field">
          <Text as="span" size="caption2" tone="secondary">{variable.name}{variable.required ? '' : ` (${tr('optional')})`}{variable.description ? ` — ${variable.description}` : ''}</Text>
          <input aria-label={variable.name} value={values[variable.name] ?? ''}
            onChange={(e) => { const next = { ...values, [variable.name]: e.target.value }; setValues(next); void run(picking, next) }} />
        </label>
      ))}
      {preview ? <VStack gap={4} className="prompt-template-preview">
        <Text size="caption2" tone="tertiary">{preview.missing.length ? `${tr('Still needed')}: ${preview.missing.join(', ')}` : tr('Preview')}</Text>
        <Text as="div" className="prompt-template-preview-text">{preview.text}</Text>
      </VStack> : null}
      <HStack gap={8}>
        <Button disabled={busy || !preview?.valid || (preview.missing.length > 0)} onClick={() => {
          if (!preview?.valid) return
          insert(preview.text)
          close()
        }}>{tr('Use prompt')}</Button>
        <Button kind="secondary" onClick={() => { setPicking(null); setPreview(null) }}>{tr('Cancel')}</Button>
      </HStack>
    </VStack> : null}
    <VStack gap={6} className="prompt-template-save">
      <Text weight="semibold">{editing ? tr('Edit template') : tr('New template')}</Text>
      <input className="prompt-template-field" aria-label={tr('Template name')} placeholder={tr('Template name')} maxLength={60}
        value={name} onChange={(e) => setName(e.target.value)} />
      <textarea className="prompt-template-field" aria-label={tr('Prompt text')} rows={5} placeholder={tr('For example: Review {{file}} for {{goal}}')}
        value={text} onChange={(e) => setText(e.target.value)} />
      <Text size="caption2" tone="tertiary">{tr('Variables')}: {namedVariables(text).join(', ') || tr('none')}</Text>
      <HStack gap={8}>
        <Button disabled={busy || !name.trim() || !text.trim() || (!editing && savedNames.has(name.trim().toLowerCase()))} onClick={() => void save()}>
          {editing ? tr('Update template') : tr('Save template')}
        </Button>
        {editing ? <Button kind="secondary" onClick={() => { setEditing(null); setName(''); setText('') }}>{tr('Cancel edit')}</Button> : null}
      </HStack>
    </VStack>
  </VStack>
}
