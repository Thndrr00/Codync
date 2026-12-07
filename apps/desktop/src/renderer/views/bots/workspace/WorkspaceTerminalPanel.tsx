import { useEffect, useMemo, useRef, useState } from 'react'
import { Button, IconButton } from '../../../components/Controls'
import { HStack, VStack } from '../../../components/Stack'
import { Text } from '../../../components/Text'
import { Field, ErrorText } from '../../marketplace/pieces'
import { useModel } from '../../../lib/observable'
import { useTr } from '../../../lib/use-language'
import type { BotStore } from '../../../store/bot-store'
import { WorkspaceTerminalStore } from '../../../store/workspace-terminal-store'
import { ApprovalDialog } from './ApprovalDialog'
import './workspace-tools.css'

/** Several terminals per bot: tabs, live output, search, copy, reconnect and an approved close. */
export function WorkspaceTerminalPanel({ botId, store }: { botId: string; store: BotStore }) {
  const tr = useTr()
  const model = useModel(useMemo(() => new WorkspaceTerminalStore(botId, () => store.ready()), [botId, store]))
  const [search, setSearch] = useState('')
  const [input, setInput] = useState('')
  const [snapshotFirst, setSnapshotFirst] = useState(false)
  const output = useRef<HTMLPreElement>(null)
  useEffect(() => {
    void model.load()
  }, [model])
  useEffect(() => {
    if (!model.selected) return
    const timer = setInterval(() => void model.poll(), 1200)
    return () => clearInterval(timer)
  }, [model, model.selected])
  useEffect(() => {
    const node = output.current
    if (node) node.scrollTop = node.scrollHeight
  }, [model.output])
  const send = (data: string) => {
    setInput('')
    void model.write(data)
  }
  return <VStack gap={10} className="workspace-panel">
    <HStack gap={8} wrap>
      <Button kind="secondary" disabled={model.loading || model.busy} onClick={() => void model.load()}>{tr('Refresh')}</Button>
      <Button disabled={model.busy} onClick={() => void model.open(snapshotFirst)}>{tr('New terminal')}</Button>
      <label className="workspace-check"><input type="checkbox" checked={snapshotFirst} onChange={() => setSnapshotFirst(!snapshotFirst)} /> {tr('Snapshot first')}</label>
      <Text size="caption" tone="secondary">{model.alive ? tr('Running in the bot workspace') : model.exit !== null ? tr('Exited ({code})').replace('{code}', String(model.exit)) : tr('No terminal selected')}</Text>
    </HStack>
    <HStack gap={10} align="start" className="workspace-terminal-layout">
      <VStack gap={4} className="workspace-terminal-tabs">
        {model.tabs?.map((tab) => <HStack key={tab.id} gap={4} className={`workspace-terminal-tab${model.selected === tab.id ? ' selected' : ''}`}>
          <button className="workspace-file-name" onClick={() => void model.attach(tab.id)}>
            <Text as="span" size="caption" weight={model.selected === tab.id ? 'semibold' : undefined} truncate>{tab.title}</Text>
            <Text as="span" size="caption2" tone={tab.alive ? 'secondary' : 'tertiary'}>{tab.alive ? tr('running') : tr('ended')}</Text>
          </button>
          <IconButton title={tr('Close terminal')} icon="xmark" size={13} disabled={model.busy} onClick={() => void model.close(tab.id)} />
        </HStack>)}
        {!model.tabs?.length ? <Text size="caption" tone="tertiary">{tr('No terminals yet.')}</Text> : null}
      </VStack>
      <VStack gap={6} grow>
        <pre ref={output} className="workspace-terminal-output" aria-label={tr('Terminal output')}>{model.output || tr('The terminal is empty.')}</pre>
        <HStack gap={6}>
          <IconButton title={tr('Copy output')} icon="doc.on.doc" size={15} onClick={() => { window.codync.app.copy(model.output); model.notice = tr('Copied the terminal output') }} />
          <Button kind="secondary" disabled={!model.selected} onClick={() => void model.reconnect()}>{tr('Reconnect')}</Button>
          <div className="workspace-grow"><Field label={tr('Search this terminal')} value={search} onChange={setSearch} placeholder={tr('Find in output')} /></div>
          <Button kind="secondary" disabled={!search.trim()} onClick={() => void model.search(search)}>{tr('Find')}</Button>
        </HStack>
        {model.matches.length ? <VStack gap={2} className="workspace-terminal-matches">
          {model.matches.map((match) => <Text key={`${match.line}:${match.text}`} size="caption" tone="secondary">L{match.line}: {match.text}</Text>)}
        </VStack> : null}
        <HStack gap={6} align="end">
          <div className="workspace-grow"><Field label={tr('Type into the terminal')} value={input} onChange={setInput} placeholder={tr('You can also paste a command')} /></div>
          <Button disabled={!model.alive || !input} onClick={() => send(`${input}\r`)}>{tr('Send')}</Button>
          <Button kind="secondary" disabled={!model.alive} onClick={() => send('\u0003')}>{tr('Ctrl+C')}</Button>
        </HStack>
        <Text size="caption2" tone="tertiary">{tr('Each terminal runs a real shell in the bot workspace on this computer. Closing it stops the shell, never the bot.')}</Text>
      </VStack>
    </HStack>
    {model.error ? <ErrorText text={model.error} /> : null}
    {model.notice ? <Text role="status" size="caption" tone="secondary">{model.notice}</Text> : null}
    <ApprovalDialog pending={model.pending} busy={model.busy} onApprove={() => void model.resolve(true)} onCancel={() => model.cancelApproval()} />
  </VStack>
}
