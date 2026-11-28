import { useEffect, useRef, useState, type RefObject } from 'react'
import { artifactFrameURL, artifactImplementationPrompt, artifactSlideURL, type Artifact, type ArtifactDevice } from '@shared/artifacts'
import { Dialog, type MenuItem } from '../../components/Overlay'
import type { BotStore } from '../../store/bot-store'
import type { ArtifactHTML } from '../../store/artifacts'
import { useTr } from '../../lib/use-language'
import { ArtifactDeviceFrame } from './ArtifactDeviceFrame'
import './library.css'

/**
 * An artifact in a frame of its own origin (`main/artifacts.ts`): the whole artifact, or for a card its top, scaled down and
 * out of reach of the pointer. A deck's `slide` scrolls the frame to that slide's anchor.
 */
export function ArtifactFrame({ id, html, title, slide = 0, device = 'none', preview = false, reducedMotion = false, watermark, frameRef, onLoad }: { id: string; html: ArtifactHTML; title: string; slide?: number; device?: ArtifactDevice; preview?: boolean; reducedMotion?: boolean; watermark?: string; frameRef?: RefObject<HTMLIFrameElement | null>; onLoad?: () => void }) {
  const [shown, setShown] = useState<number | null>(null)
  useEffect(() => {
    let live = true
    void window.codync.artifacts.show(id, html.bytes, preview ? undefined : watermark ?? null).then(() => live && setShown(html.updatedAt), console.error)
    return () => {
      live = false
    }
  }, [id, html, watermark])
  if (shown === null) return null
  return (
    <ArtifactDeviceFrame device={device}>
      <iframe
        ref={frameRef}
        className={preview ? 'artifact-frame preview' : 'artifact-frame'}
        src={artifactSlideURL(artifactFrameURL(id, shown, preview, reducedMotion, watermark), slide)}
        title={title}
        // Its own origin already keeps it from the app; same-origin lets the artifact keep its own storage. A card opens nothing.
        sandbox={preview ? 'allow-scripts allow-same-origin' : 'allow-scripts allow-same-origin allow-forms allow-popups allow-popups-to-escape-sandbox allow-downloads'}
        tabIndex={preview ? -1 : undefined}
        aria-hidden={preview || undefined}
        loading="lazy"
        onLoad={onLoad}
      />
    </ArtifactDeviceFrame>
  )
}

/** A title being edited in place: Return keeps it, Escape leaves it as it was. */
export function TitleField({ initial, className, done }: { initial: string; className: string; done: (title: string | null) => void }) {
  const tr = useTr()
  const [draft, setDraft] = useState(initial)
  const finished = useRef(false)
  const finish = (title: string | null) => {
    if (finished.current) return
    finished.current = true
    done(title && title !== initial ? title : null)
  }
  return (
    <input
      className={className}
      autoFocus
      value={draft}
      maxLength={200}
      aria-label={tr('Artifact title')}
      placeholder={tr('Artifact title')}
      onFocus={(e) => e.currentTarget.select()}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={() => finish(draft.trim())}
      onKeyDown={(e) => {
        if (e.key === 'Enter') finish(draft.trim())
        if (e.key === 'Escape') finish(null)
      }}
    />
  )
}

const errorText = (error: unknown) => (error instanceof Error ? error.message : String(error))

/** Renames an artifact; what went wrong goes to `onError`. */
export function renameArtifact(store: BotStore, artifact: Artifact, title: string | null, onError: (message: string | null) => void) {
  if (title) store.artifacts.rename(store.client, artifact.botId, artifact.id, title).then(() => onError(null), (e: unknown) => onError(errorText(e)))
}

/**
 * The artifact's share menu: Save as HTML and Open in browser, plus Save as PDF and Save as PNG once the viewer has
 * loaded (`exportable`); the desktop app renders those two itself.
 */
export function artifactShareItems(
  store: BotStore,
  artifact: Artifact,
  onError: (message: string | null) => void,
  { exportable = true, publicLinks }: { exportable?: boolean; publicLinks?: () => void } = {},
): MenuItem[] {
  const run = (work: () => Promise<unknown>) => () => void work().then(() => onError(null), (e: unknown) => onError(errorText(e)))
  return [
    { title: 'Save as HTML', icon: 'arrow.down.to.line', action: run(() => store.artifacts.save(store.client, artifact)) },
    ...(exportable
      ? [
          { title: 'Save as PDF', icon: 'doc.richtext', action: run(() => store.artifacts.exportArtifact(store.client, artifact, 'pdf')) },
          { title: 'Save as PNG', icon: 'photo', action: run(() => store.artifacts.exportArtifact(store.client, artifact, 'png')) },
        ]
      : []),
    { title: 'Open in browser', icon: 'safari', action: run(() => store.artifacts.openInBrowser(store.client, artifact)) },
    {
      title: 'Public link…',
      detail: 'Anyone with the link',
      icon: 'link',
      // The sheet creates, copies and revokes links; a caller without one gets the shortest path.
      action: publicLinks ?? run(async () => {
        const link = await store.artifacts.publishLink(store.client, artifact.botId, artifact.id)
        void window.codync.app.copy(link.url)
      }),
    },
    {
      title: 'Send to OpenDesign',
      icon: 'pencil',
      action: run(async () => {
        await window.codync.opendesign.sendToStudio({ botId: artifact.botId, artifactId: artifact.id })
      }),
    },
    {
      title: 'Open in OpenDesign',
      icon: 'arrow.up.right.square',
      action: run(async () => {
        await window.codync.opendesign.openInStudio({ botId: artifact.botId, artifactId: artifact.id })
      }),
    },
  ]
}

/** Pins the artifact to the top of the Library, or unpins it; what went wrong goes to `onError`. */
export function togglePin(store: BotStore, artifact: Artifact, onError: (message: string | null) => void) {
  store.artifacts.pin(store.client, artifact.botId, artifact.id, !artifact.pinned).then(() => onError(null), (e: unknown) => onError(errorText(e)))
}

/** Deletes the artifact and its versions; its cards stay, so `onDeleted` refetches the Library. */
export function deleteArtifact(store: BotStore, artifact: Artifact, onError: (message: string | null) => void, onDeleted?: () => void) {
  store.artifacts.remove(store.client, artifact.botId, artifact.id).then(
    () => {
      onError(null)
      onDeleted?.()
    },
    (e: unknown) => onError(errorText(e)),
  )
}

/**
 * "Implement this design": sends the artifact to its bot as the spec for the code it should become, in the bot's own
 * chat, and leaves the viewer. The bot's own tools make the branch, run the checks and open the PR; nothing here
 * talks to a git host.
 */
export function implementArtifact(store: BotStore, artifact: Artifact, close: () => void) {
  store.send(artifactImplementationPrompt(artifact), artifact.botId)
  close()
}

/** The artifact's menu rows for its versions, pin and delete, after its share rows. */
export function artifactManageItems(store: BotStore, artifact: Artifact, onError: (message: string | null) => void, actions: { versions: () => void; remove: () => void }): MenuItem[] {
  return [
    { title: artifact.pinned ? 'Unpin' : 'Pin', icon: artifact.pinned ? 'pin.slash' : 'pin', divider: true, action: () => togglePin(store, artifact, onError) },
    { title: 'Versions', icon: 'clock.arrow.circlepath', action: actions.versions },
    { title: 'Delete artifact', icon: 'trash', destructive: true, action: actions.remove },
  ]
}

/**
 * The artifact's corner label (`watermarkArtifact`): a short line the viewer and every PDF or PNG export keep on the
 * page. An empty text removes it.
 */
export function WatermarkDialog({ store, artifact, open, onClose, onError }: {
  store: BotStore
  artifact: Artifact
  open: boolean
  onClose: () => void
  onError: (message: string | null) => void
}) {
  const tr = useTr()
  const [text, setText] = useState('')
  const [opened, setOpened] = useState<string | null>(null)
  // Each opening starts from the label the artifact has now; a cancelled edit is forgotten.
  if (!open && opened !== null) {
    setOpened(null)
    setText('')
  } else if (open && opened !== artifact.id) {
    setOpened(artifact.id)
    setText(artifact.watermark ?? '')
  }
  const save = () => {
    store.artifacts.watermark(store.client, artifact.botId, artifact.id, text).then(
      () => onError(null),
      (error: unknown) => onError(errorText(error)),
    )
  }
  return (
    <Dialog
      open={open}
      title={tr('Watermark')}
      message={tr('A short label the viewer and exported PDF or PNG keep in a corner. Leave it empty to remove it.')}
      actions={[{ title: 'Save', action: () => { onClose(); save() } }]}
      onClose={onClose}
    >
      <input
        className="dialog-field"
        data-autofocus
        value={text}
        maxLength={120}
        placeholder={tr('Draft')}
        aria-label={tr('Watermark')}
        spellCheck={false}
        onChange={(event) => setText(event.target.value)}
        onKeyDown={(event) => {
          if (event.key !== 'Enter' || event.nativeEvent.isComposing || event.keyCode === 229) return
          event.preventDefault()
          onClose()
          save()
        }}
      />
    </Dialog>
  )
}
