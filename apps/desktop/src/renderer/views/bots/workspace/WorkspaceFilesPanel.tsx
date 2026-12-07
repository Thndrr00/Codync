import { useEffect, useMemo, useState } from 'react'
import { Button, IconButton } from '../../../components/Controls'
import { Dialog } from '../../../components/Overlay'
import { HStack, VStack } from '../../../components/Stack'
import { Text } from '../../../components/Text'
import { Icon } from '../../../components/Icon'
import { Field, ErrorText } from '../../marketplace/pieces'
import { useModel } from '../../../lib/observable'
import { useTr } from '../../../lib/use-language'
import type { BotStore } from '../../../store/bot-store'
import { WorkspaceFilesStore } from '../../../store/workspace-files-store'
import { byteCount, workspacePath } from '../../../store/workspace-tools'
import { ApprovalDialog } from './ApprovalDialog'
import './workspace-tools.css'

const when = (at: number | null | undefined) => at ? new Date(at).toLocaleString() : ''

/** The workspace file manager: folders, text/image preview, upload, download, rename/delete, history. */
export function WorkspaceFilesPanel({ botId, store }: { botId: string; store: BotStore }) {
  const tr = useTr()
  const model = useModel(useMemo(() => new WorkspaceFilesStore(botId, () => store.ready()), [botId, store]))
  const [renaming, setRenaming] = useState<{ path: string; name: string } | null>(null)
  const [name, setName] = useState('')
  useEffect(() => {
    void model.load('')
  }, [model])
  const segments = model.path.split('/').filter(Boolean)
  const upload = model.upload
  return <VStack gap={10} className="workspace-panel">
    <HStack gap={6} wrap>
      <Button kind="secondary" disabled={!segments.length || model.loading} onClick={() => model.up()}>{tr('Up')}</Button>
      <Button kind="secondary" disabled={model.loading || model.busy} onClick={() => void model.load(model.path)}>{tr('Refresh')}</Button>
      <Button disabled={model.busy} onClick={() => void model.pickAndUpload()}>{tr('Upload')}</Button>
      <Text size="caption" tone="secondary">{segments.length ? `/${segments.join('/')}` : '/'}</Text>
    </HStack>
    {upload ? <VStack gap={3} className="workspace-upload">
      <Text size="caption" weight="semibold">{upload.name}</Text>
      <div className="workspace-progress"><div style={{ width: `${upload.total ? Math.round((upload.received / upload.total) * 100) : 100}%` }} /></div>
      <HStack gap={6}>
        <Text size="caption" tone={upload.state === 'failed' ? 'danger' : 'secondary'} grow>
          {upload.state === 'failed' ? upload.message : `${byteCount(upload.received)} of ${byteCount(upload.total)}`}
        </Text>
        {upload.state === 'failed' ? <>
          <Button kind="secondary" disabled={model.busy} onClick={() => void model.retryUpload()}>{tr('Retry')}</Button>
          <Button kind="secondary" onClick={() => model.cancelUpload()}>{tr('Dismiss')}</Button>
        </> : null}
      </HStack>
    </VStack> : null}
    <div className="workspace-files-list" role="list">
      {model.rows?.map((entry) => {
        const path = workspacePath(model.path, entry.name)
        return <HStack key={path} gap={8} className="workspace-file-row">
          <Icon name={entry.directory ? 'folder' : entry.link ? 'link' : 'doc'} size={18} color="var(--secondary)" />
          <button className="workspace-file-name" onClick={() => void model.open(entry)} disabled={model.loading || entry.link}>
            <Text as="span" size="callout" tone={entry.link ? 'tertiary' : 'text'} truncate>{entry.name}</Text>
          </button>
          {entry.link ? <Text size="caption2" tone="tertiary">{tr('Link')}</Text> : null}
          <Text size="caption2" tone="tertiary" className="workspace-file-size">{entry.directory ? '' : byteCount(entry.size)}</Text>
          {!entry.directory ? <>
            <IconButton title={tr('Download')} icon="arrow.down.to.line" size={15} disabled={model.busy} onClick={() => void model.download(path)} />
            <IconButton title={tr('Rename')} icon="pencil" size={15} disabled={model.busy} onClick={() => { setRenaming({ path, name: entry.name }); setName(entry.name) }} />
            <IconButton title={tr('Delete')} icon="trash" size={15} disabled={model.busy} onClick={() => void model.remove(path)} />
          </> : null}
        </HStack>
      })}
    </div>
    {model.rows === null && !model.error ? <Text tone="secondary">{tr('Loading…')}</Text> : null}
    {model.rows?.length === 0 ? <Text size="caption" tone="tertiary">{tr('This folder is empty.')}</Text> : null}
    {model.truncated ? <Text size="caption" tone="tertiary">{tr('Showing the first 500 entries; open a more specific folder.')}</Text> : null}
    {model.info ? <VStack gap={8} className="workspace-preview">
      <HStack gap={8}>
        <Text weight="semibold" grow truncate>{model.info!.name}</Text>
        <Text size="caption" tone="secondary">{byteCount(model.info!.size)}</Text>
        <Button kind="secondary" disabled={model.busy} onClick={() => { const path = workspacePath(model.path, model.info!.name); void model.download(path) }}>{tr('Download')}</Button>
        <Button kind="secondary" onClick={() => void model.loadHistory(model.historyPath ?? workspacePath(model.path, model.info!.name))}>{tr('History')}</Button>
        <IconButton title={tr('Close preview')} icon="xmark" size={16} onClick={() => model.closePreview()} />
      </HStack>
      {model.info!.image && model.image ? <img className="workspace-image" src={model.image} alt={model.info!.name} /> : null}
      {model.info!.image && !model.image ? <Text size="caption" tone="secondary">{tr('Loading preview…')}</Text> : null}
      {model.preview && model.preview.text !== null ? <pre className="workspace-text">{model.preview.text}</pre> : null}
      {model.preview?.binary && !model.info!.image ? <Text size="caption" tone="secondary">{tr('This file is binary; download it to open it.')}</Text> : null}
      {model.preview?.truncated ? <Text size="caption" tone="tertiary">{tr('Preview cut at 128 KiB.')}</Text> : null}
      {model.history !== null ? <VStack gap={5} className="workspace-history">
        <HStack gap={8}>
          <Text weight="semibold" grow>{tr('Change history')}</Text>
          <Text size="caption2" tone="tertiary">{model.history.length} {tr('of')} {model.historyTotal}</Text>
          {model.historyNext !== null ? <Button kind="secondary" onClick={() => void model.loadOlderHistory()}>{tr('Older changes')}</Button> : null}
        </HStack>
        {!model.history!.length ? <Text size="caption" tone="tertiary">{tr('No changes recorded for this file yet.')}</Text> : null}
        {model.history!.map((event, index) => <HStack key={`${event.at}:${index}`} gap={6}>
          <Text size="caption" weight="semibold">{event.action}</Text>
          <Text size="caption" tone="secondary" grow truncate>{event.from ? `${event.from} → ${event.path}` : event.path}</Text>
          <Text size="caption2" tone="tertiary">{byteCount(event.size)} · {when(event.at)} · {event.actor}</Text>
        </HStack>)}
      </VStack> : null}
    </VStack> : null}
    {model.error ? <ErrorText text={model.error} /> : null}
    {model.notice ? <Text role="status" size="caption" tone="secondary">{model.notice}</Text> : null}
    <Dialog
      open={renaming !== null}
      title={tr('Rename file')}
      message={renaming?.path}
      actions={renaming ? [{ title: tr('Rename'), action: () => { const target = renaming; setRenaming(null); if (target) void model.rename(target.path, name) } }] : []}
      onClose={() => setRenaming(null)}
    >
      <Field label={tr('New name')} value={name} onChange={setName} placeholder={renaming?.name} />
    </Dialog>
    <ApprovalDialog pending={model.pending} busy={model.busy} onApprove={() => void model.resolve(true)} onCancel={() => model.cancelApproval()} />
  </VStack>
}
