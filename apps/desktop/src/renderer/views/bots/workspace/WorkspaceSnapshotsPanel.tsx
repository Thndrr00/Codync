import { useEffect, useMemo, useState } from 'react'
import { Button, IconButton } from '../../../components/Controls'
import { HStack, VStack } from '../../../components/Stack'
import { Text } from '../../../components/Text'
import { Field, ErrorText } from '../../marketplace/pieces'
import { useModel } from '../../../lib/observable'
import { useTr } from '../../../lib/use-language'
import type { BotStore } from '../../../store/bot-store'
import { WorkspaceSnapshotsStore } from '../../../store/workspace-snapshots-store'
import { byteCount } from '../../../store/workspace-tools'
import { ApprovalDialog } from './ApprovalDialog'
import './workspace-tools.css'

const when = (at: number) => new Date(at).toLocaleString()

/** Workspace snapshots: make one before a risky edit, compare, and restore only the files picked. */
export function WorkspaceSnapshotsPanel({ botId, store }: { botId: string; store: BotStore }) {
  const tr = useTr()
  const model = useModel(useMemo(() => new WorkspaceSnapshotsStore(botId, () => store.ready()), [botId, store]))
  const [label, setLabel] = useState('')
  const [chosen, setChosen] = useState<Set<string>>(new Set())
  const [keep, setKeep] = useState('')
  const [days, setDays] = useState('')
  useEffect(() => {
    void model.load()
  }, [model])
  useEffect(() => {
    setChosen(new Set())
  }, [model.diff?.snapshotId])
  useEffect(() => {
    if (model.retention) {
      setKeep(String(model.retention.keep))
      setDays(model.retention.days === null ? '' : String(model.retention.days))
    }
  }, [model.retention])
  const toggle = (path: string) => {
    const next = new Set(chosen)
    if (next.has(path)) next.delete(path)
    else next.add(path)
    setChosen(next)
  }
  const differences = model.diff ? [...model.diff.added, ...model.diff.modified, ...model.diff.deleted] : []
  const changedPaths = model.diff ? [
    ...model.diff.added.map((row) => ({ ...row, kind: 'added' as const })),
    ...model.diff.modified.map((row) => ({ ...row, kind: 'modified' as const })),
    ...model.diff.deleted.map((row) => ({ ...row, kind: 'deleted' as const })),
  ] : []
  const restorable = changedPaths.filter((row) => row.kind !== 'added')
  return <VStack gap={12} className="workspace-panel">
    <HStack gap={8}>
      <Button kind="secondary" disabled={model.loading} onClick={() => void model.load()}>{tr('Refresh')}</Button>
    </HStack>
    <HStack gap={8}>
      <div className="workspace-grow"><Field label={tr('Snapshot label')} value={label} onChange={setLabel} placeholder={tr('Before the migration')} /></div>
      <Button disabled={model.busy} onClick={() => { const chosenLabel = label.trim() || tr('Manual snapshot'); setLabel(''); void model.create(chosenLabel) }}>{tr('Take snapshot')}</Button>
    </HStack>
    <Text size="caption" tone="secondary">{tr('A snapshot skips .git, dependencies and build output. Taking one before a risky command or restore keeps the change reversible.')}</Text>
    <VStack gap={6} className="workspace-cleanup">
      <HStack gap={8} wrap>
        <Text size="caption" tone="secondary">{tr('Retention')}</Text>
        <div className="workspace-grow"><Field label={tr('Newest snapshots kept')} value={keep} onChange={setKeep} placeholder="60" /></div>
        <div className="workspace-grow"><Field label={tr('Age limit in days (empty for none)')} value={days} onChange={setDays} placeholder="—" /></div>
        <Button
          kind="secondary"
          disabled={model.busy || !Number(keep)}
          onClick={() => void model.saveRetention(Number(keep), days.trim() ? Number(days) : null)}
        >{tr('Save policy')}</Button>
        <Button kind="secondary" disabled={model.busy} onClick={() => void model.cleanUp()}>{tr('Clean up now')}</Button>
      </HStack>
      {model.retention ? <Text size="caption2" tone="tertiary">
        {tr('Keeping the newest')} {model.retention.keep}{model.retention.days ? `${tr(', nothing older than')} ${model.retention.days} ${tr('days')}` : ''} · {byteCount(model.retention.archiveBytes)} {tr('on disk')}
      </Text> : null}
    </VStack>
    <div className="workspace-snapshot-list">
      {model.snapshots?.map((snapshot) => <HStack key={snapshot.id} gap={8} className={`workspace-snapshot-row${model.selected === snapshot.id ? ' selected' : ''}`}>
        <button className="workspace-file-name" onClick={() => void model.compare(snapshot.id)}>
          <VStack gap={1}>
            <Text as="span" size="callout" weight="semibold">{snapshot.label || tr('Untitled snapshot')}</Text>
            <Text as="span" size="caption2" tone="tertiary">{when(snapshot.createdAt)} · {snapshot.files} file(s) · {byteCount(snapshot.bytes)} · {snapshot.reason}</Text>
          </VStack>
        </button>
        <IconButton title={tr('Delete snapshot')} icon="trash" size={15} disabled={model.busy} onClick={() => void model.remove(snapshot.id)} />
      </HStack>)}
    </div>
    {model.snapshots?.length === 0 ? <Text size="caption" tone="tertiary">{tr('No snapshots yet.')}</Text> : null}
    {model.diff ? <VStack gap={8} className="workspace-diff">
      <HStack gap={8}>
        <Text weight="semibold" grow>{tr('Changes since this snapshot')}</Text>
        <Text size="caption" tone="secondary">{differences.length} changed file(s)</Text>
        <Button kind="secondary" disabled={!restorable.length} onClick={() => setChosen(new Set(restorable.map((row) => row.path)))}>{tr('Select restorable')}</Button>
        <Button disabled={model.busy || !chosen.size} onClick={() => void model.restore([...chosen])}>{tr('Restore selected')}</Button>
      </HStack>
      {changedPaths.map((row) => <label key={`${row.kind}:${row.path}`} className={`workspace-diff-row${row.kind === 'added' ? ' disabled' : ''}`}>
        <input type="checkbox" checked={chosen.has(row.path)} disabled={row.kind === 'added'} onChange={() => toggle(row.path)} />
        <Text size="caption" tone={row.kind === 'deleted' ? 'danger' : row.kind === 'added' ? 'text' : 'secondary'} grow truncate>{row.path}</Text>
        <Text size="caption2" tone="tertiary">{row.kind} · {byteCount(row.size)}</Text>
      </label>)}
      {!changedPaths.length ? <Text size="caption" tone="tertiary">{tr('The workspace matches this snapshot.')}</Text> : null}
      <Text size="caption" tone="tertiary">{tr('A restore first takes a “Before restore” snapshot; files not in the snapshot are left alone.')}</Text>
    </VStack> : null}
    {model.error ? <ErrorText text={model.error} /> : null}
    {model.notice ? <Text role="status" size="caption" tone="secondary">{model.notice}</Text> : null}
    <ApprovalDialog pending={model.pending} busy={model.busy} onApprove={() => void model.resolve(true)} onCancel={() => model.cancelApproval()} />
  </VStack>
}
