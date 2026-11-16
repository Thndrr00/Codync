import { useEffect, useState } from 'react'
import { isImageName, type Attachment, type SharedFile } from '@shared/models'
import { Icon } from '../../components/Icon'
import { ModalHeader, Sheet, SheetPage, AnchoredMenu, useContextMenu } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useStoreRef } from '../../store/context'
import './attachments.css'

/** The symbol for a file by its extension. */
export function attachmentSymbol(name: string) {
  const ext = name.split('.').pop()?.toLowerCase() ?? ''
  if (['png', 'jpg', 'jpeg', 'heic', 'gif', 'webp', 'tiff', 'bmp', 'svg'].includes(ext)) return 'photo'
  if (ext === 'pdf') return 'doc.richtext'
  if (['zip', 'gz', 'tar', '7z'].includes(ext)) return 'doc.zipper'
  if (['mov', 'mp4', 'm4v'].includes(ext)) return 'film'
  if (['mp3', 'm4a', 'wav', 'aac'].includes(ext)) return 'waveform'
  return 'doc'
}

export function byteCount(bytes: number) {
  if (bytes < 1000) return `${bytes} bytes`
  const units = ['KB', 'MB', 'GB']
  let value = bytes / 1000
  let unit = 0
  while (value >= 1000 && unit < units.length - 1) {
    value /= 1000
    unit++
  }
  return `${value < 10 ? value.toFixed(1) : Math.round(value)} ${units[unit]}`
}

/** Files sent with a message: images as pictures (click for full size), other files as cards. A file's
 * menu marks it as the bot's design reference, the look its visual work follows. */
export function AttachmentList({ attachments, botId }: { attachments: Attachment[]; botId: string }) {
  const store = useStoreRef()
  const [viewing, setViewing] = useState<Attachment | null>(null)
  const [references, setReferences] = useState<string[]>([])
  useEffect(() => {
    let active = true
    void store.designReferences(botId).then((refs) => {
      if (active) setReferences(refs.map((ref) => ref.id))
    })
    return () => {
      active = false
    }
  }, [store, botId])
  const toggle = (file: Attachment) => {
    const on = !references.includes(file.id)
    setReferences((current) => (on ? [...current, file.id] : current.filter((id) => id !== file.id)))
    void store
      .markDesignReference(botId, file.id, on)
      .then((refs) => setReferences(refs.map((ref) => ref.id)))
      .catch(() => setReferences((current) => (on ? current.filter((id) => id !== file.id) : [...current, file.id])))
  }
  return (
    <VStack align="flex-end" gap={4}>
      {attachments.map((file) => (
        <AttachmentItem
          key={file.id}
          file={file}
          botId={botId}
          reference={references.includes(file.id)}
          toggle={() => toggle(file)}
          view={() => setViewing(file)}
        />
      ))}
      <AttachmentViewer source={viewing && { file: viewing, botId }} close={() => setViewing(null)} />
    </VStack>
  )
}

/** One sent file with its menu: an image opens on click, any file can be marked as a reference. */
function AttachmentItem({ file, botId, reference, toggle, view }: {
  file: Attachment
  botId: string
  reference: boolean
  toggle: () => void
  view: () => void
}) {
  const menu = useContextMenu()
  return (
    <div className="attachment-row" onContextMenu={menu.onContextMenu}>
      {isImageName(file.name) ? (
        <button className="attachment-image-button" aria-label={file.name} onClick={view}>
          <AttachmentImage source={{ file, botId }} fit="thumbnail" />
        </button>
      ) : (
        <HStack gap={8} className="attachment-file">
          <Icon name={attachmentSymbol(file.name)} size={16} color="var(--secondary)" />
          <VStack gap={1} shrink>
            <Text size="subheadline" tone="text" truncate className="attachment-file-name">{file.name}</Text>
            <Text size="caption2" tone="tertiary">{byteCount(file.size)}</Text>
          </VStack>
        </HStack>
      )}
      <AnchoredMenu
        open={menu.open}
        onClose={menu.close}
        point={menu.point}
        items={() => [
          {
            title: reference ? 'Remove design reference' : 'Use as design reference',
            detail: reference ? 'Its look no longer guides this bot' : 'Its look guides what this bot makes',
            icon: 'paintpalette',
            selected: reference,
            action: toggle,
          },
        ]}
      />
    </div>
  )
}

/** Where a picture's bytes are on the computer: a file sent with a message, or one a bot shared. */
export type ImageSource = { file: Attachment; botId: string } | { file: SharedFile; entryId: string }

/** A picture full size, in a sheet. */
export function AttachmentViewer({ source, close }: { source: ImageSource | null; close: () => void }) {
  return (
    <Sheet open={source !== null} onClose={close} width={1040} height={800}>
      {source ? (
        <SheetPage>
          <ModalHeader title={source.file.name} />
          <div className="attachment-viewer">
            <AttachmentImage source={source} fit="full" />
          </div>
        </SheetPage>
      ) : null}
    </Sheet>
  )
}

/** A picture from the computer, fetched once and then read from the cache. */
export function AttachmentImage({ source, fit }: { source: ImageSource; fit: 'icon' | 'thumbnail' | 'full' }) {
  const store = useStoreRef()
  const [url, setUrl] = useState<string | null>(null)
  useEffect(() => {
    let revoked = false
    let made: string | null = null
    const read = () => {
      const data = 'entryId' in source ? store.sharedFileData(source.file, source.entryId) : store.attachmentData(source.file.id, source.botId)
      void data.then((data) => {
        if (!data || revoked || made) return
        made = URL.createObjectURL(new Blob([data as BlobPart], { type: source.file.name.toLowerCase().endsWith('.svg') ? 'image/svg+xml' : '' }))
        setUrl(made)
      })
    }
    // A chat shown before the computer connects reads its pictures again once it comes online.
    let online = store.connection.kind === 'online'
    const stop = store.subscribe(() => {
      const now = store.connection.kind === 'online'
      if (now && !online && !made) read()
      online = now
    })
    read()
    return () => {
      revoked = true
      stop()
      if (made) URL.revokeObjectURL(made)
    }
    // A file's id names its bytes for good; `source` is a new object every render.
  }, [store, source.file.id])
  if (!url) {
    return (
      <div className={`attachment-placeholder ${fit}`}>
        <Icon name="photo" size={13} color="var(--tertiary)" />
      </div>
    )
  }
  return <img src={url} alt="" className={`attachment-image ${fit}`} />
}
