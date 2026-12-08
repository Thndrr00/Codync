import { useEffect, useState } from 'react'
import { showsAsImage, showsAsVideo, type Entry, type SharedFile } from '@shared/models'
import { Button, IconButton } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { AttachmentImage, attachmentSymbol, byteCount } from './Attachments'
import { downloadAction, downloadDetail } from './FileDownloadCard'

/** What a clip's bytes are, by its extension, so the browser can play them. */
const videoMime = (name: string) => {
  const types: Record<string, string> = { mov: 'video/quicktime', mp4: 'video/mp4', m4v: 'video/x-m4v', webm: 'video/webm' }
  return types[name.split('.').pop()?.toLowerCase() ?? ''] ?? 'video/mp4'
}

/**
 * A shared clip full size: its bytes are read once (cached by file id, so opening the view after
 * the card played it costs nothing) and played from a local URL. A clip the browser cannot play
 * says so and offers another try instead of staying on a blank frame.
 * // openbot 085-C01, triage-17511
 */
function FileVideo({ file, entryId }: { file: SharedFile; entryId: string }) {
  const tr = useTr()
  const store = useStore()
  const [url, setUrl] = useState<string | null>(null)
  const [failed, setFailed] = useState(false)
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    let live = true
    let made: string | null = null
    setFailed(false)
    setUrl(null)
    void store.sharedFileData(file, entryId).then((data) => {
      if (!live) return
      if (!data) return setFailed(true)
      made = URL.createObjectURL(new Blob([data as BlobPart], { type: videoMime(file.name) }))
      setUrl(made)
    }).catch(() => { if (live) setFailed(true) })
    // The effect owns the URL it makes, so closing the view and trying again each free exactly one.
    return () => {
      live = false
      if (made) URL.revokeObjectURL(made)
    }
    // A file's id names its bytes for good; `file` is a new object once the entry is read again,
    // and `attempt` is the retry's own tick.
  }, [store, file.id, entryId, attempt])

  if (failed) {
    return (
      <VStack gap={10} align="center" className="file-view-note" role="alert">
        <Icon name="exclamationmark.circle" size={22} />
        <Text weight="semibold">{tr('This video did not load.')}</Text>
        <Button kind="secondary" onClick={() => setAttempt((value) => value + 1)}>{tr('Try again')}</Button>
      </VStack>
    )
  }
  if (!url) {
    return (
      <div className="file-view-note" aria-busy="true">
        <Icon name="film" size={22} />
        <Text size="caption" tone="secondary">{tr('Loading video')}</Text>
      </div>
    )
  }
  return (
    <div className="file-view-video">
      <video src={url} className="attachment-video" controls autoPlay playsInline onError={() => { setUrl(null); setFailed(true) }} />
    </div>
  )
}

/** A shared file full size over the chat: its picture or clip, or its name and size, and the download action. */
export function FileView({ entryId, file, close }: { entryId: string; file: SharedFile; close: () => void }) {
  const tr = useTr()
  const store = useStore()
  const state = store.fileDownloads.states.get(file.id)
  const busy = state?.kind === 'downloading'
  // A clip is played at the size the chat plays it: the bytes are read whole, so a larger one keeps
  // the file row and the download action instead of filling memory.
  const video = showsAsVideo(file)
  return (
    <div className="artifact-layer fade-in">
      <div className="top-chrome">
        <div className="top-chrome-row">
          <IconButton title={tr('Close file')} icon="xmark" onClick={close} />
        </div>
      </div>
      <VStack gap={12} className="file-view">
        {video ? (
          <FileVideo file={file} entryId={entryId} />
        ) : showsAsImage(file) ? (
          <div className="file-view-image"><AttachmentImage source={{ file, entryId }} fit="full" /></div>
        ) : (
          <HStack gap={12}>
            <IconButton title={tr(downloadAction(state))} icon={busy ? 'xmark' : 'arrow.down.to.line'} onClick={() => busy ? store.fileDownloads.cancel(file.id) : void store.fileDownloads.save(store.client, entryId, file)} />
            <Text weight="semibold" truncate>{file.name}</Text>
          </HStack>
        )}
        <HStack gap={8} align="center">
          <Text size="caption" tone={state?.kind === 'failed' ? 'danger' : 'secondary'}>{tr(downloadDetail(state, file))}</Text>
          <Button kind="secondary" onClick={() => busy ? store.fileDownloads.cancel(file.id) : void store.fileDownloads.save(store.client, entryId, file)}>
            {tr(downloadAction(state))}
          </Button>
          <IconButton title={file.name} icon={attachmentSymbol(file.name)} onClick={() => void 0} />
          <Text size="caption" tone="tertiary">{byteCount(file.size)}</Text>
        </HStack>
      </VStack>
    </div>
  )
}

export type OpenFile = { entryId: string; file: SharedFile; entry: Entry }
