import { useEffect, useState } from 'react'
import { ARTIFACT_DEVICES, artifactProvenanceLine, artifactSlideApproved, artifactSlides, type Artifact } from '@shared/artifacts'
import { DropdownMenu, Spinner } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { Dialog } from '../../components/Overlay'
import { HStack, Spacer, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useScreenViewed } from '../../store/analytics'
import { useStore } from '../../store/context'
import { Composer } from '../thread/Composer'
import { MacChatButton } from '../thread/MacChatButton'
import { ArtifactDeckApproval, ArtifactDeckNotes, ArtifactDeckRail } from './ArtifactDeck'
import { ArtifactCommentsSheet } from './ArtifactCommentsSheet'
import { ArtifactFrame, artifactManageItems, artifactShareItems, deleteArtifact, implementArtifact, renameArtifact, TitleField } from './ArtifactParts'
import { ArtifactTweaksPanel, useArtifactTweaks } from './ArtifactTweaks'
import { ArtifactVersionsSheet } from './ArtifactVersionsSheet'
import { useArtifactDevice } from './artifact-device'

/**
 * An artifact full size over its chat (Grok Bot's artifact view): close, its title (click to rename) and share on top, and a
 * message box for its bot at the bottom. It shows the newest version, so an artifact the bot changes reloads here. A deck
 * adds its slides across the top, with speaker notes and ←/→ to move between them.
 */
export function ArtifactView({ botId, artifactId, close }: { botId: string; artifactId: string; close: () => void }) {
  const tr = useTr()
  const store = useStore()
  const [error, setError] = useState<string | null>(null)
  // The artifact version its frame finished loading: PDF and PNG exports wait for it.
  const [loaded, setLoaded] = useState<string | null>(null)
  const [versions, setVersions] = useState(false)
  const [comments, setComments] = useState(false)
  const [deleting, setDeleting] = useState(false)
  const [slide, setSlide] = useState(1)
  const [approving, setApproving] = useState(false)
  const [device, setDevice] = useArtifactDevice()
  const artifact = store.artifacts.byId.get(artifactId)
  const html = store.artifacts.html.get(artifactId)
  const failed = store.artifacts.failed.get(artifactId)
  const tweaks = useArtifactTweaks(artifactId, html?.sha256 ?? '')
  const liveTweaks = tweaks.tweaks
  const deck = artifactSlides(artifact)
  // A newer version replaces the manifest: the first slide is the one its card showed.
  const index = Math.min(Math.max(slide, 1), deck.length || 1)
  const newest = artifact?.updatedAt
  useEffect(() => store.artifacts.load(store.client, botId, artifactId), [store, store.client, botId, artifactId, newest])
  useEffect(() => setSlide(1), [artifactId, newest])
  useEffect(() => {
    if (!deck.length) return
    const onKey = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null
      if (target?.closest('input, textarea, select, [contenteditable="true"]')) return
      if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return
      event.preventDefault()
      setSlide((current) => (event.key === 'ArrowLeft' ? Math.max(1, current - 1) : Math.min(deck.length, current + 1)))
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [deck.length])
  useScreenViewed('artifact', artifactId)
  const stage = html ? (
    <ArtifactFrame id={artifactId} html={html} title={artifact?.title ?? ''} slide={deck.length ? index : 0} device={device} frameRef={tweaks.frame} onLoad={() => setLoaded(html.sha256)} />
  ) : failed ? (
    <VStack gap={6} className="artifact-state">
      <Text size="body" weight="semibold">{tr("Couldn't open the artifact")}</Text>
      <Text size="caption" tone="secondary">{failed}</Text>
    </VStack>
  ) : (
    <div className="artifact-state">
      <Spinner size={18} />
    </div>
  )
  return (
    <div className="artifact-layer fade-in">
      <div className="top-chrome">
        <div className="top-chrome-row">
          <MacChatButton className="ringed" title={tr('Close artifact')} icon="xmark" direction={[-1, 0]} onClick={close} />
          <Spacer />
          {artifact ? (
            <>
              <DropdownMenu
                className="mac-chat-button ringed artifact-share"
                title={tr('View in')}
                items={() => ARTIFACT_DEVICES.map((choice) => ({ title: choice.label, selected: choice.id === device, action: () => setDevice(choice.id) }))}
              >
                <Icon name="iphone" size={16} weight="medium" />
              </DropdownMenu>
              <DropdownMenu className="mac-chat-button ringed artifact-share" title={tr('Share artifact')} items={() => artifactShareItems(store, artifact, setError, { exportable: !!html && loaded === html.sha256 })}>
                <Icon name="square.and.arrow.up" size={16} weight="medium" />
              </DropdownMenu>
              <DropdownMenu
                className="mac-chat-button ringed artifact-share"
                title={tr('More actions')}
                items={() => [
                  { title: 'Implement this design', icon: 'wrench.and.screwdriver', action: () => implementArtifact(store, artifact, close) },
                  { title: 'Comments', icon: 'text.bubble', action: () => setComments(true) },
                  ...artifactManageItems(store, artifact, setError, { versions: () => setVersions(true), remove: () => setDeleting(true) }),
                ]}
              >
                <Icon name="ellipsis" size={16} weight="medium" />
              </DropdownMenu>
            </>
          ) : null}
        </div>
        {artifact ? <ArtifactTitle artifact={artifact} onError={setError} /> : null}
      </div>
      <div className="artifact-body">
        {deck.length ? (
          <div className="artifact-deck">
            <ArtifactDeckRail slides={deck} index={index - 1} onSelect={(at) => setSlide(at + 1)} approved={(at) => artifactSlideApproved(artifact, at)} />
            <div className="artifact-deck-stage">{stage}</div>
            <ArtifactDeckNotes slide={deck[index - 1]} />
            <ArtifactDeckApproval
              approved={artifactSlideApproved(artifact, index - 1)}
              busy={approving}
              onApprove={() => {
                if (!artifact) return
                setApproving(true)
                setError(null)
                store.artifacts
                  .approveSlide(store.client, artifact.botId, artifact.id, index - 1)
                  .catch((e: unknown) => setError(e instanceof Error ? e.message : String(e)))
                  .finally(() => setApproving(false))
              }}
            />
          </div>
        ) : (
          stage
        )}
        {liveTweaks?.length ? <ArtifactTweaksPanel tweaks={liveTweaks} onChange={tweaks.change} /> : null}
      </div>
      <div className="composer-dock">
        {error ? <Text as="div" size="caption" tone="danger" role="alert" className="artifact-error">{error}</Text> : null}
        {/* A message here replies to the artifact's card, so its bot knows which artifact (`chat::replies`); an artifact
            published without one (a routine's) has nothing to reply to. */}
        {artifact?.entryId ? <Composer botId={botId} about={artifact} /> : null}
      </div>
      {artifact && versions ? <ArtifactVersionsSheet artifact={artifact} onClose={() => setVersions(false)} /> : null}
      {artifact && comments ? <ArtifactCommentsSheet artifact={artifact} onClose={() => setComments(false)} /> : null}
      <Dialog
        open={deleting}
        title={tr('Delete artifact?')}
        message={tr("Its cards stay in the chat. Its versions go too, and this can't be undone.")}
        onClose={() => setDeleting(false)}
        actions={[
          {
            title: 'Delete artifact',
            destructive: true,
            action: () => {
              if (!artifact) return
              deleteArtifact(store, artifact, setError, () => {
                setDeleting(false)
                close()
              })
            },
          },
        ]}
      />
    </div>
  )
}

/** The artifact's name in the top pill; clicking it edits the name in place. */
function ArtifactTitle({ artifact, onError }: { artifact: Artifact; onError: (message: string | null) => void }) {
  const tr = useTr()
  const store = useStore()
  const [editing, setEditing] = useState(false)
  if (editing) {
    return (
      <TitleField
        initial={artifact.title}
        className="title-pill artifact-title-field"
        done={(title) => {
          setEditing(false)
          renameArtifact(store, artifact, title, onError)
        }}
      />
    )
  }
  const provenance = artifactProvenanceLine(artifact.provenance)
  return (
    <button className="title-pill" title={tr('Rename artifact')} onClick={() => setEditing(true)}>
      <HStack as="span" gap={7}>
        <Icon name="chart.bar.doc.horizontal" size={16} color="var(--secondary)" />
        <Text size="body" weight="medium" tone="text" truncate>{artifact.title}</Text>
        {artifact.pinned ? <Icon name="pin.fill" size={12} color="var(--secondary)" title={tr('Pinned')} /> : null}
      </HStack>
      {provenance ? <Text as="span" size="caption2" tone="tertiary" truncate>{provenance}</Text> : null}
    </button>
  )
}
