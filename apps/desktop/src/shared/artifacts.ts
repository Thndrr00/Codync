// Artifacts and the Library on the wire (`host/src/chat/artifacts.rs`, `host/src/chat/library.rs`).
import type { Attachment, ReplyQuote, SharedFile } from './models'
import { isBelow } from './compat.ts'
import { decodeFileChunk, sha256Hex } from './files.ts'

/** An HTML artifact a bot published; `readArtifact` returns its HTML. */
export interface Artifact {
  id: string
  botId: string
  title: string
  size: number
  sha256: string
  createdAt: number
  updatedAt: number
  /** Its newest card in the bot's chat: what a message about the artifact replies to. */
  entryId?: string
  /** The bot turn that published the version shown; an older host leaves it out. */
  turn?: number
  /** The user pinned it to the top of the Library; an older host leaves it out. */
  pinned?: boolean
  /** A page the viewer scrolls, or a deck it pages through; an older host leaves it out. */
  kind?: ArtifactKind
  /** A deck's slides in order; empty for a page. */
  slides?: ArtifactSlide[]
  /**
   * A deck's review, slide by slide (`setSlideApproval`): each approved slide by its position in `slides`
   * (0-based). The artifact is approved only when every slide is; an older host leaves it out.
   */
  slideApproval?: ArtifactSlideApproval[]
  /** Where the computer keeps its HTML; an older host leaves it out. A bot reads it to implement the design. */
  path?: string
  /** Where it is in the user's review; an older host leaves it out (approved). */
  approval?: ArtifactApproval
  /** What it follows (its bot's design system, OpenDesign project or template); an older host leaves it out. */
  provenance?: ArtifactProvenance
  /** This computer's signature over the version shown (`signArtifact`); an older host leaves it out. */
  signature?: ArtifactSignature
  /** A corner label the viewer and PDF or PNG exports carry (`watermarkArtifact`); an older host leaves it out. */
  watermark?: string
}

/** A signature made with this computer's identity (`signArtifact`) over one artifact version. */
export interface ArtifactSignature {
  /** `ed25519`, or `sha256` where this computer had no signing key. */
  algorithm: string
  /** The public key that verifies it, or the computer id for the fallback. */
  keyId: string
  sha256: string
  signature: string
  signedAt: number
}

/** What an artifact follows (`host/src/chat/artifacts.rs`), recorded when that version was published. */
export interface ArtifactProvenance {
  /** The design system's name, as the user picked it ("Terminal"). */
  designSystem?: string
  /** The OpenDesign project id ("acme"). */
  designProject?: string
  /** The render template's name ("Landing page"). */
  template?: string
  /** When that version was published (epoch ms). */
  at: number
}

/** The line under an artifact's title: "Follows Terminal · OpenDesign acme"; null when it follows none. */
export function artifactProvenanceLine(provenance: ArtifactProvenance | undefined): string | null {
  if (!provenance) return null
  const parts = [
    provenance.designSystem,
    provenance.designProject ? `OpenDesign ${provenance.designProject}` : null,
    provenance.template,
  ].filter((part): part is string => !!part)
  if (!parts.length) return null
  const line = parts.join(' · ')
  return provenance.designSystem ? `Follows ${line}` : line
}

/** The user's review of an artifact (`setArtifactApproval`); `in_review` asks for a look before approval. */
export type ArtifactApproval = 'draft' | 'in_review' | 'changes_requested' | 'approved'

/** What each approval is called in the apps. */
export const ARTIFACT_APPROVAL_LABELS: Record<ArtifactApproval, string> = {
  draft: 'Draft',
  in_review: 'In review',
  changes_requested: 'Changes requested',
  approved: 'Approved',
}

/** The approval shown for an artifact, approved for one from an older host. */
export function artifactApproval(artifact: { approval?: ArtifactApproval } | undefined): ArtifactApproval {
  return artifact?.approval ?? 'approved'
}

/** Whether it is waiting for the user's look: a draft or in review. */
export function artifactNeedsReview(artifact: { approval?: ArtifactApproval } | undefined): boolean {
  return artifactApproval(artifact) !== 'approved'
}

/** One artifact in the review inbox (`reviewItems`). */
export interface ArtifactReviewItem {
  botId: string
  artifactId: string
  title: string
  approval: ArtifactApproval
  /** The design project its version belongs to, when it names one. */
  projectId?: string
  /** The bot that made it, as the user sees it. */
  author: string
  /** When it was last published (epoch ms). */
  at: number
  /** How long ago that was, in ms (`at` against the host's clock). */
  age: number
}

/** What an artifact is: one page, or a deck its viewer pages through slide by slide (`host/src/chat/artifacts.rs`). */
export type ArtifactKind = 'page' | 'deck'

/** One slide of a deck: the title its viewers list, and the speaker notes shown under it. */
export interface ArtifactSlide {
  title: string
  notes?: string
}

/** A deck's slides; a page (or an artifact from an older host) has none. */
export function artifactSlides(artifact: Artifact | undefined): ArtifactSlide[] {
  return artifact?.kind === 'deck' ? (artifact.slides ?? []) : []
}

/** One slide's place in its deck's review, by position in `slides` (0-based). */
export interface ArtifactSlideApproval {
  index: number
  status: ArtifactApproval
}

/** What the slide at `index` (0-based) was given (`setSlideApproval`), if it was looked at yet. */
export function artifactSlideApproval(artifact: Artifact | undefined, index: number): ArtifactApproval | undefined {
  return artifact?.slideApproval?.find((slide) => slide.index === index)?.status
}

/** Whether the slide at `index` (0-based) is approved. */
export function artifactSlideApproved(artifact: Artifact | undefined, index: number): boolean {
  return artifactSlideApproval(artifact, index) === 'approved'
}

/** How the viewer shows an artifact: as it is, or inside a phone or desktop frame. */
export type ArtifactDevice = 'none' | 'iphone' | 'pixel' | 'desktop'

/** The frames the viewer offers, in menu order. */
export const ARTIFACT_DEVICES: ReadonlyArray<{ id: ArtifactDevice; label: string }> = [
  { id: 'none', label: 'Full size' },
  { id: 'iphone', label: 'iPhone 15 Pro' },
  { id: 'pixel', label: 'Pixel' },
  { id: 'desktop', label: 'Desktop' },
]

/** The name of a frame, as its menu row and the card's label show it. */
export function artifactDeviceLabel(device: ArtifactDevice): string {
  return ARTIFACT_DEVICES.find((choice) => choice.id === device)?.label ?? 'Full size'
}

/**
 * A live control an artifact offers (`window.codyncTweaks`): the viewer draws it, and each change goes back into the
 * frame as `{type: 'codync:tweak', id, value}` without a reload.
 */
export interface ArtifactTweak {
  id: string
  label: string
  type: 'range' | 'select' | 'toggle'
  value: number | string | boolean
  min?: number
  max?: number
  step?: number
  options?: string[]
}

/** What one tweak holds. */
export type ArtifactTweakValue = ArtifactTweak['value']

/** An anchored comment on an artifact (`artifactComments`): what to change at one node (a CSS selector). */
export interface ArtifactComment {
  id: string
  selector: string
  text: string
  /** A cropped PNG of the node is stored beside the artifact's HTML (`readArtifactCommentShot`). */
  shot?: boolean
  /** When it was written (epoch ms). */
  at: number
}

/** What the current revision changed against a saved version's readable text (`artifactReviewRoom.compare`). */
export interface ArtifactReviewCompare {
  /** The saved version compared with (`artifactVersions[].at`). */
  at: number
  addedCount: number
  removedCount: number
  /** The first lines on each side; the counts cover every line. */
  added: string[]
  removed: string[]
  identical: boolean
}

/** The design review room for one artifact (`artifactReviewRoom`). */
export interface ArtifactReviewRoom {
  artifact: Artifact
  versions: { at: number; size: number; title: string }[]
  /** `null` when no earlier version is saved. */
  compare: ArtifactReviewCompare | null
  /** Each comment says whether the current revision answered it (written before it was published). */
  comments: (ArtifactComment & { addressed: boolean })[]
  openComments: number
}

/** The comparison's one-line summary, as every app shows it. */
export function reviewCompareSummary(compare: ArtifactReviewCompare | null): string {
  if (!compare) return 'No earlier version to compare with.'
  if (compare.identical) return "The text didn't change since that version."
  return `+${compare.addedCount} −${compare.removedCount} lines`
}

/** What an artifact's `window.codyncFetch` gets back from the host (`artifactFetch`). */
export interface ArtifactFetchResult {
  status: number
  contentType: string
  bytes: number
  /** The parsed answer when it was JSON. */
  json?: unknown
  /** The answer as text otherwise. */
  text?: string
}

/** One heading in an artifact's outline (`pageOutline`): its depth, what a screen reader reads, and its id. */
export interface ArtifactHeading {
  level: number
  text: string
  id?: string
}

/** One landmark in an artifact's outline: the role a screen reader lists it under and its accessible label. */
export interface ArtifactLandmark {
  role: string
  label: string
}

/** An artifact as a screen reader moves through it (`pageOutline`), read by the host from the HTML. */
export interface ArtifactOutline {
  headings: ArtifactHeading[]
  landmarks: ArtifactLandmark[]
  /** `missingAlt` counts images with no `alt` attribute; `alt=""` is a deliberate decorative image. */
  images: { total: number; missingAlt: number }
}

/** One link of an artifact that didn't answer (`checkLinks`); a status of 0 means it never answered. */
export interface BrokenArtifactLink {
  url: string
  status: number
}

/** How an artifact's links answer (`checkLinks`): the ones that failed, and whether the list was cut. */
export interface ArtifactLinkCheck {
  ok: boolean
  broken: BrokenArtifactLink[]
  checked: number
  truncated: boolean
}

/** Where a public link is in its life (`artifactLinks`): live, past its expiry, or revoked. */
export type ArtifactPublicLinkState = 'active' | 'expired' | 'revoked'

/** One "Anyone with the link" link (`artifactLinks`); the token is inside `url`, and only while active. */
export interface ArtifactPublicLink {
  id: string
  createdAt: number
  expiresAt: number
  state: ArtifactPublicLinkState
  /** The HTTPS capability URL; a host leaves it out once the link expired or was revoked. */
  url?: string
}

/** A new public link (`publishArtifactLink`): its URL is the capability, so copy it and keep it safe. */
export interface ArtifactPublicLinkCreated {
  id: string
  url: string
  expiresAt: number
}

/**
 * The tweaks an artifact announced, kept to the shape the viewer draws: one entry per id, a known type and a value of
 * that type. Anything else in the manifest is left out.
 */
export function artifactTweaks(value: unknown): ArtifactTweak[] {
  if (!Array.isArray(value)) return []
  const seen = new Set<string>()
  const tweaks: ArtifactTweak[] = []
  for (const raw of value) {
    if (!raw || typeof raw !== 'object') continue
    const item = raw as Record<string, unknown>
    const { id, label, type, value: initial } = item
    if (typeof id !== 'string' || !id || seen.has(id) || typeof label !== 'string') continue
    if (type === 'range' && typeof initial === 'number' && Number.isFinite(initial)) {
      const min = typeof item.min === 'number' && Number.isFinite(item.min) ? item.min : 0
      const max = typeof item.max === 'number' && Number.isFinite(item.max) ? item.max : 100
      const step = typeof item.step === 'number' && item.step > 0 ? item.step : undefined
      seen.add(id)
      tweaks.push({ id, label, type, value: Math.min(Math.max(initial, Math.min(min, max)), Math.max(min, max)), min, max, step })
    } else if (type === 'select' && Array.isArray(item.options)) {
      const options = item.options.filter((option): option is string => typeof option === 'string')
      if (!options.length) continue
      const chosen = typeof initial === 'string' && options.includes(initial) ? initial : options[0]
      seen.add(id)
      tweaks.push({ id, label, type, value: chosen, options })
    } else if (type === 'toggle' && typeof initial === 'boolean') {
      seen.add(id)
      tweaks.push({ id, label, type, value: initial })
    }
  }
  return tweaks
}

/** One saved version of an artifact's HTML (`artifactVersions`), as it was when it was replaced. */
export interface ArtifactVersion {
  /** When it was published, also its name (`<id>.<at>.html`). */
  at: number
  size: number
  sha256: string
  title: string
  /** The bot turn that published it; an older host leaves it out. */
  turn?: number
}

/** One artifact a Library search found (`searchArtifacts`): where the words are, and a line around them. */
export interface ArtifactSearchItem {
  artifactId: string
  botId: string
  title: string
  /** Words around the match in the artifact's own text; empty when only its title matched. */
  snippet: string
  at: number
}

/** A named group of a bot's artifacts (`collections`), newest change first in the list. */
export interface ArtifactCollection {
  rules?: string
  name: string
  artifactIds: string[]
  at: number
}

/** The artifact a `codync://artifact/<id>` link inside an artifact names, when it is one. */
export function artifactLinkId(url: string): string | null {
  const match = /^codync:\/\/artifact\/([0-9a-f-]{36})\/?$/i.exec(url.trim())
  return match ? match[1].toLowerCase() : null
}

/**
 * An artifact saved as a PDF or a PNG (`main/artifacts.ts`): desktop only, while phones and Android have no renderer
 * to print one from.
 */
export interface ArtifactExport {
  id: string
  title: string
  format: 'pdf' | 'png'
}

/** The desktop app loads each artifact from `codync-artifact://<id>/` (`main/artifacts.ts`), an origin of its own. */
export const ARTIFACT_SCHEME = 'codync-artifact'

/** The query marker a frame carries while the user stills an artifact's motion (`viewerPreferences`). */
export const ARTIFACT_QUIET_PARAM = 'quiet'

/** An artifact frame's address; a card's preview is marked, so it opens nothing. `watermark` only forces a reload. */
export const artifactFrameURL = (id: string, version: number, preview: boolean, reducedMotion = false, watermark?: string) =>
  `${ARTIFACT_SCHEME}://${id}/?v=${version}${preview ? '&preview' : ''}${reducedMotion ? `&${ARTIFACT_QUIET_PARAM}` : ''}${watermark ? `&w=${encodeURIComponent(watermark)}` : ''}`

/**
 * What the viewers inject when the user stills an artifact's motion: its own animation and transitions stop, wherever
 * they were declared. It goes inside the artifact's document (`main/artifacts.ts`), so no script in the page has to
 * cooperate.
 */
export const REDUCED_MOTION_STYLE = '<style id="codync-reduce-motion">*{animation:none!important;transition:none!important}</style>'

/**
 * A document with `extras` (the fetch bridge, the reduced-motion style) placed just inside its `<head>`, or right after
 * the doctype when it has none. Anything else in the file stays as it is; an empty `extras` returns it unchanged.
 */
export function artifactDocument(html: string, extras: string): string {
  if (!extras) return html
  const head = /<head[^>]*>/i.exec(html)
  const doctype = /<!doctype[^>]*>/i.exec(html)
  const at = head ? (head.index ?? 0) + head[0].length : doctype ? (doctype.index ?? 0) + doctype[0].length : 0
  return html.slice(0, at) + extras + html.slice(at)
}

/** The class the watermark label carries, so a page's own CSS can address it like any other element. */
export const WATERMARK_CLASS = 'codync-watermark'

/**
 * The fixed corner label an artifact with a watermark carries (`watermarkArtifact`): the viewer's frame and every
 * PDF or PNG export get it, whatever the artifact's own styles do, and it takes no pointer events.
 */
export function artifactWatermark(text: string): string {
  const escaped = text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')
  const style = `.${WATERMARK_CLASS}{position:fixed;right:12px;bottom:12px;z-index:2147483647;pointer-events:none;font:500 11px/1.4 ui-sans-serif,-apple-system,"Segoe UI",Roboto,Helvetica,Arial,sans-serif;letter-spacing:.04em;text-transform:uppercase;color:rgba(0,0,0,.55);background:rgba(255,255,255,.82);border-radius:999px;padding:3px 8px;box-shadow:0 1px 4px rgba(0,0,0,.12)}`
  return `<style id="codync-watermark-style">${style}</style><div class="${WATERMARK_CLASS}" role="note">${escaped}</div>`
}

/** `markup` placed just before the document's `</body>`, or at its end when it has none. */
export function artifactWatermarkDocument(html: string, markup: string): string {
  const body = /<\/body\s*>/i.exec(html)
  return body ? html.slice(0, body.index) + markup + html.slice(body.index) : html + markup
}

/** An artifact frame's address at one slide: its `#slide-<n>` anchor, a same-document jump once loaded. */
export const artifactSlideURL = (url: string, slide: number) => (slide > 0 ? `${url}#slide-${slide}` : url)

/** An artifact frame's address, a card's or the viewer's. */
export const isArtifactURL = (url: string | undefined): url is string => !!url?.startsWith(`${ARTIFACT_SCHEME}:`)

/** An artifact's viewer frame: its scheme, without a card's `preview` marker. */
export const isArtifactViewer = (url: string | undefined) => isArtifactURL(url) && !new URL(url).searchParams.has('preview')

/** How long after a click or a key press a link it follows may open; later, it's a script acting alone. */
const FOLLOWED_MS = 1000

/** Whether what an artifact opens follows the user: a click or key in the window, after its viewer loaded, just now. */
export const followsUser = (input: number, loaded: number, now: number) => input > loaded && now - input < FOLLOWED_MS

/** One thing in a chat's Library (`library`): an artifact, a file the bot shared, or one the user attached. */
export type LibraryItem =
  | { kind: 'artifact'; at: number; artifact: Artifact }
  | { kind: 'file'; at: number; entryId: string; file: SharedFile }
  | { kind: 'attachment'; at: number; entryId: string; file: Attachment }

/** An artifact card in the chat (`data.artifact`): the artifact as it was published then. */
export interface ArtifactCard {
  id: string
  title: string
  updatedAt: number
  /** A deck's kind and slides, so its card counts them before the details arrive. */
  kind?: ArtifactKind
  slides?: ArtifactSlide[]
  /** Its approval when the card was posted; an older host leaves it out (approved). */
  approval?: ArtifactApproval
}

/** One `readArtifact` answer. */
export interface ArtifactChunk { data: string; size: number; artifact: Artifact }

/** The first host with artifacts and the Library. */
export const ARTIFACTS_HOST = '2.25.0'

/** Whether the computer's host has the Library; an older one has no `library` method, so the app leaves it out. */
export function hasLibrary(hostVersion: string | undefined): boolean {
  return !!hostVersion && !isBelow(hostVersion, ARTIFACTS_HOST)
}

/** How a message about the artifact quotes its card (`chat::replies`) until the computer's own quote arrives; none
 * without a card (a routine published it). */
export function artifactQuote(artifact: Artifact): ReplyQuote | null {
  return artifact.entryId ? { id: artifact.entryId, author: artifact.botId, text: `Artifact: ${artifact.title}`, artifact: artifact.id } : null
}

/** The draft of the message box under an artifact, apart from its chat's (`ComposerDrafts.removeBot` drops both). */
export function artifactDraftKey(artifact: Artifact): string {
  return `${artifact.botId}/artifact/${artifact.id}`
}

/**
 * The message an artifact's bot gets when the user asks to implement the design: which artifact it is, where its HTML
 * is, and what to do with it. The bot's own tools make the branch and the PR; the app only carries the spec into its
 * chat. Without `path` (an older host), the bot finds the file with `list_artifacts`.
 */
export function artifactImplementationPrompt(artifact: Artifact): string {
  const html = artifact.path ? `Read its HTML at ${artifact.path}` : 'Read its HTML with list_artifacts'
  return `Implement the artifact "${artifact.title}" (id ${artifact.id}) as real code in this workspace. ${html}, create a branch, make the smallest set of changes, run the project's checks, and open a PR if a remote is configured; otherwise summarize the diff.`
}

/**
 * An artifact's whole HTML, read chunk by chunk with `read(offset)`: every chunk of one version (published again
 * meanwhile, the new version is read from its start), checked against its SHA-256.
 */
export async function readArtifactHTML(read: (offset: number) => Promise<ArtifactChunk>): Promise<{ artifact: Artifact; bytes: Uint8Array }> {
  let html = new Uint8Array(0)
  let offset = 0
  let version: string | null = null
  for (;;) {
    const { artifact, ...chunk } = await read(offset)
    if (artifact.sha256 !== version) {
      const restart = offset > 0
      version = artifact.sha256
      html = new Uint8Array(artifact.size)
      offset = 0
      if (restart) continue
    }
    const bytes = decodeFileChunk(chunk, artifact.size, offset)
    html.set(bytes, offset)
    offset += bytes.length
    if (offset < artifact.size) continue
    if ((await sha256Hex(html)) !== version) throw new Error('The artifact failed its integrity check; try again')
    return { artifact, bytes: html }
  }
}
