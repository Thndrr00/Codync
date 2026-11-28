import { useEffect, useState } from 'react'
import { ARTIFACT_DEVICES, ARTIFACT_SCHEME, artifactProvenanceLine, artifactQuote, artifactSlideApproved, artifactSlides, type Artifact } from '@shared/artifacts'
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
import { ArtifactAuditSheet } from './ArtifactAuditSheet'
import { ArtifactCommentsSheet } from './ArtifactCommentsSheet'
import { ArtifactLinksSheet } from './ArtifactLinksSheet'
import { ArtifactOutlineSheet } from './ArtifactOutlineSheet'
import { ArtifactPublicLinkSheet } from './ArtifactPublicLinkSheet'
import { ArtifactFrame, artifactManageItems, artifactShareItems, deleteArtifact, implementArtifact, renameArtifact, TitleField, WatermarkDialog } from './ArtifactParts'
import { ArtifactTweaksPanel, useArtifactTweaks } from './ArtifactTweaks'
import { ArtifactVersionsSheet } from './ArtifactVersionsSheet'
import { useArtifactDevice } from './artifact-device'

/**
 * An artifact full size over its chat (Grok Bot's artifact view): close, its title (click to rename) and share on top, and a
 * message box for its bot at the bottom. It shows the newest version, so an artifact the bot changes reloads here. A deck
 * adds its slides across the top, with speaker notes and ←/→ to move between them.
 */
export function ArtifactView({ botId, artifactId, close, openArtifact }: { botId: string; artifactId: string; close: () => void; openArtifact?: (artifactId: string) => void }) {
  const tr = useTr()
  const store = useStore()
  const [error, setError] = useState<string | null>(null)
  // The artifact version its frame finished loading: PDF and PNG exports wait for it.
  const [loaded, setLoaded] = useState<string | null>(null)
  const [versions, setVersions] = useState(false)
  const [comments, setComments] = useState(false)
  const [outline, setOutline] = useState(false)
  const [audit, setAudit] = useState(false)
  const [links, setLinks] = useState(false)
  const [publicLinks, setPublicLinks] = useState(false)
  const [commentSelector, setCommentSelector] = useState('')
  const [picking, setPicking] = useState(false)
  const [presenting, setPresenting] = useState(false)
  const [deleting, setDeleting] = useState(false)
  const [watermarking, setWatermarking] = useState(false)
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
  // The viewers' motion choice lives on this computer (`viewerPreferences`), read once however many artifacts open.
  useEffect(() => store.artifacts.loadViewerPreferences(store.client), [store, store.client])
  useEffect(() => setSlide(1), [artifactId, newest])
  // "Comment on an element": the frame answers the click with a stable selector, which fills the comment box. A form
  // the artifact collects is sent as the user's message, and `codyncFetch` goes through the host (N19).
  useEffect(() => {
    const origin = `${ARTIFACT_SCHEME}://${artifactId}`
    const onMessage = (event: MessageEvent) => {
      // A custom scheme's page reports its own origin; a renderer that treats it as opaque reports `null`.
      if (event.origin !== origin && event.origin !== 'null') return
      const data = event.data as {
        type?: string; selector?: unknown; requestId?: unknown; url?: unknown; method?: unknown; body?: unknown; values?: unknown
      } | null
      if (!data) return
      if (data.type === 'codync:fetch') {
        void fetchForArtifact(event.source, String(data.url ?? ''), data.requestId, data.method, data.body)
        return
      }
      if (data.type === 'codync:form') {
        const owner = artifact?.botId ?? botId
        const quote = artifact ? artifactQuote(artifact) : null
        if (!quote) {
          setError('This artifact has no card to answer')
          return
        }
        if (!data.values || typeof data.values !== 'object' || Array.isArray(data.values)) {
          setError('The form sent no values')
          return
        }
        setError(null)
        store.send('', owner, { replyTo: quote, form: data.values as Record<string, unknown> })
        return
      }
      if (data.type !== 'codync:pick') return
      setPicking(false)
      if (typeof data.selector === 'string' && data.selector) {
        setCommentSelector(data.selector)
        setComments(true)
      }
    }
    // The URL the artifact asked for, fetched by the host under its egress policy, then posted back into the frame.
    const fetchForArtifact = async (source: MessageEventSource | null, url: string, requestId: unknown, method: unknown, body: unknown) => {
      const reply = { type: 'codync:fetchResult', requestId }
      const target = source as Window | null
      try {
        if (!store.client) throw new Error('Connect to this computer to load this page')
        const answer = await store.client.artifactFetch(
          artifact?.botId ?? botId,
          url,
          { ...(typeof method === 'string' && method ? { method } : {}), ...(body !== undefined ? { body } : {}) },
        )
        target?.postMessage({ ...reply, ...answer }, '*')
      } catch (error) {
        target?.postMessage({ ...reply, error: error instanceof Error ? error.message : String(error) }, '*')
      }
    }
    window.addEventListener('message', onMessage)
    return () => window.removeEventListener('message', onMessage)
  }, [artifactId, artifact, botId, store])
  // A `codync://artifact/<id>` link inside an artifact opens that artifact, whatever chat it belongs to.
  useEffect(() => window.codync.artifacts.onOpenLink((id) => {
    if (id === artifactId) return
    store.artifacts.resolve(store.client, id).then(
      (artifact) => openArtifact?.(artifact.id),
      (e: unknown) => setError(e instanceof Error ? e.message : String(e)),
    )
  }), [store, store.client, artifactId, openArtifact])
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
  useEffect(() => {
    if (!presenting) return
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') setPresenting(false)
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [presenting])
  useScreenViewed('artifact', artifactId)
  const stage = html ? (
    <ArtifactFrame id={artifactId} html={html} title={artifact?.title ?? ''} slide={deck.length ? index : 0} device={presenting ? 'none' : device} reducedMotion={store.artifacts.reducedMotion} watermark={artifact?.watermark} frameRef={tweaks.frame} onLoad={() => setLoaded(html.sha256)} />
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
    <div className={`artifact-layer${presenting ? ' presenting' : ''} fade-in`}>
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
              <DropdownMenu className="mac-chat-button ringed artifact-share" title={tr('Share artifact')} items={() => artifactShareItems(store, artifact, setError, { exportable: !!html && loaded === html.sha256, publicLinks: () => setPublicLinks(true) })}>
                <Icon name="square.and.arrow.up" size={16} weight="medium" />
              </DropdownMenu>
              <DropdownMenu
                className="mac-chat-button ringed artifact-share"
                title={tr('More actions')}
                items={() => [
                  { title: 'Implement this design', icon: 'wrench.and.screwdriver', action: () => implementArtifact(store, artifact, close) },
                  {
                    title: 'Comment on an element',
                    icon: 'cursorarrow.rays',
                    action: () => void window.codync.artifacts.pick(artifactId).then(() => setPicking(true), (e: unknown) => setError(e instanceof Error ? e.message : String(e))),
                  },
                  { title: 'Comments', icon: 'text.bubble', action: () => setComments(true) },
                  { title: artifact.watermark ? 'Change watermark' : 'Watermark', icon: 'textformat.abc', action: () => setWatermarking(true) },
                  { title: 'Accessibility outline', icon: 'list.bullet.rectangle', action: () => setOutline(true) },
                  { title: 'Audit', icon: 'gauge.with.dots.needle.33percent', action: () => setAudit(true) },
                  { title: 'Check links', icon: 'link', action: () => setLinks(true) },
                  { title: 'Present', icon: 'play.rectangle', action: () => setPresenting(true) },
                  {
                    title: 'Reduce motion',
                    icon: 'cursorarrow.motionlines',
                    selected: store.artifacts.reducedMotion,
                    action: () => {
                      setError(null)
                      void store.artifacts
                        .setReducedMotion(store.client, !store.artifacts.reducedMotion)
                        .catch((e: unknown) => setError(e instanceof Error ? e.message : String(e)))
                    },
                  },
                  { title: 'Sign artifact', icon: 'checkmark.seal', action: () => { setError(null); void store.artifacts.sign(store.client, artifact.botId, artifact.id).catch((e: unknown) => setError(e instanceof Error ? e.message : String(e))) } },
                  ...(artifact.signature ? [{ title: 'Check signature', icon: 'checkmark.shield', action: () => { setError(null); void store.artifacts.verify(store.client, artifact.botId, artifact.id).then((answer) => { if (!answer.valid) setError(answer.reason) }, (e: unknown) => setError(e instanceof Error ? e.message : String(e))) } }] : []),
                  ...artifactManageItems(store, artifact, setError, { versions: () => setVersions(true), remove: () => setDeleting(true) }),
                ]}
              >
                <Icon name="ellipsis" size={16} weight="medium" />
              </DropdownMenu>
            </>
          ) : null}
        </div>
        {artifact ? <ArtifactTitle artifact={artifact} onError={setError} /> : null}
        {artifact?.signature ? (
          <Text as="div" size="caption2" tone="tertiary">
            {`Signed by this computer · ${artifact.signature.algorithm}`}
          </Text>
        ) : null}
      </div>
      {picking ? (
        <div className="artifact-pick-bar" role="status">
          <Icon name="cursorarrow.rays" size={14} />
          <Text size="caption" grow>{tr('Click the element to comment on')}</Text>
          <button className="link-button" onClick={() => { setPicking(false); void window.codync.artifacts.cancelPick(artifactId) }}>{tr('Cancel')}</button>
        </div>
      ) : null}
      {presenting ? (
        <div className="artifact-present-controls">
          <MacChatButton className="ringed" title={tr('Exit presentation')} icon="xmark" onClick={() => setPresenting(false)} />
          {deck.length ? (
            <>
              <MacChatButton className="ringed" title={tr('Previous slide')} icon="chevron.left" onClick={() => setSlide((current) => Math.max(1, current - 1))} />
              <Text size="caption" tone="secondary">{`${index} / ${deck.length}`}</Text>
              <MacChatButton className="ringed" title={tr('Next slide')} icon="chevron.right" onClick={() => setSlide((current) => Math.min(deck.length, current + 1))} />
            </>
          ) : null}
        </div>
      ) : null}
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
      {artifact && comments ? <ArtifactCommentsSheet artifact={artifact} initialSelector={commentSelector} onClose={() => { setComments(false); setCommentSelector('') }} /> : null}
      {artifact && outline ? <ArtifactOutlineSheet artifact={artifact} onClose={() => setOutline(false)} /> : null}
      {artifact && audit ? <ArtifactAuditSheet artifact={artifact} onClose={() => setAudit(false)} /> : null}
      {artifact && links ? <ArtifactLinksSheet artifact={artifact} onClose={() => setLinks(false)} /> : null}
      {artifact && publicLinks ? <ArtifactPublicLinkSheet artifact={artifact} onClose={() => setPublicLinks(false)} /> : null}
      {artifact ? <WatermarkDialog store={store} artifact={artifact} open={watermarking} onClose={() => setWatermarking(false)} onError={setError} /> : null}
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
