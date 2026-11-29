import { useState } from 'react'
import { showsAsImage, showsAsVideo, type Entry, type SharedFile } from '@shared/models'
import { useStore } from '../../store/context'
import type { DownloadState } from '../../store/file-downloads'
import { Button } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { IconButtonBase } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { AttachmentImage, AttachmentViewer, attachmentSymbol, byteCount, SharedVideo, type ImageSource } from './Attachments'
import { AudioCard } from './AudioCard'
import { isAudioName } from './audio'
import { trNow } from '../../lib/l10n.ts'
import { sheetTooLarge } from '../../lib/sheet-too-large.ts'
import './attachments.css'

/** What the download button does now (also the Library's file rows). */
export function downloadAction(state: DownloadState | undefined) {
  return state?.kind === 'downloading' ? trNow('Cancel download') : state?.kind === 'failed' ? trNow('Retry download') : state?.kind === 'saved' ? trNow('Save again') : trNow('Download')
}

/** The line under a shared file's name: its size, the download's progress, or what went wrong. */
export function downloadDetail(state: DownloadState | undefined, file: SharedFile) {
  switch (state?.kind) {
    case 'downloading': return `${byteCount(state.received)} of ${byteCount(file.size)}`
    case 'failed': return state.message
    case 'saved': return `${byteCount(file.size)} · Saved`
    default: return byteCount(file.size)
  }
}

export function FileDownloadCard({ entry, file, onOpen }: { entry: Entry; file: SharedFile; onOpen?: () => void }) {
  const store = useStore()
  const state = store.fileDownloads.states.get(file.id)
  const busy = state?.kind === 'downloading'
  const [action, detail] = [downloadAction(state), downloadDetail(state, file)]
  const [viewing, setViewing] = useState(false)
  const oversizedSheet = sheetTooLarge(file.name, file.size)
  const image: ImageSource = { file, entryId: entry.id }
  // A file a media tool made shows itself: the picture at size, the clip playing in place.
  const made = entry.data.media?.kind
  const clip = made === 'video' || showsAsVideo(file)
  return <VStack gap={12} className="file-card">
    {clip ? <>
      <SharedVideo file={file} entryId={entry.id} />
      <Button kind="secondary" onClick={() => setViewing(true)}>View larger</Button>
      <AttachmentViewer source={viewing ? image : null} close={() => setViewing(false)} />
    </> : showsAsImage(file) ? <>
      <button className="file-card-image" aria-label={file.name} onClick={() => setViewing(true)}>
        <AttachmentImage source={image} fit="thumbnail" />
      </button>
      <AttachmentViewer source={viewing ? image : null} close={() => setViewing(false)} />
    </> : isAudioName(file.name) ? <AudioCard source={image} /> : null}
    <HStack gap={12}>
      <Icon name={attachmentSymbol(file.name)} size={24} color="var(--secondary)" />
      <VStack grow>
        <button className="file-card-name" onClick={onOpen} disabled={!onOpen} title={onOpen ? file.name : undefined}>
          <Text as="div" size="subheadline" weight="semibold" truncate title={file.name}>{file.name}</Text>
        </button>
        <Text as="div" size="caption2" tone={state?.kind === 'failed' ? 'danger' : 'secondary'} role={state?.kind === 'failed' ? 'alert' : 'status'} className="file-card-detail">{detail}</Text>
        {oversizedSheet ? <Text as="div" size="caption2" tone="secondary">{trNow('Too large to preview — open it or download it.')}</Text> : null}
      </VStack>
      {oversizedSheet && onOpen ? <Button kind="secondary" onClick={onOpen}>{trNow('Open')}</Button> : null}
      <IconButtonBase title={action} icon={busy ? 'xmark' : 'arrow.down.to.line'} size={36} onClick={() => busy ? store.fileDownloads.cancel(file.id) : void store.fileDownloads.save(store.client, entry.id, file)} />
    </HStack>
  </VStack>
}
