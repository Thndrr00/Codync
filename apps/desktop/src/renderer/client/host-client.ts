import type { CallError } from '@shared/ipc'
import {
  normalizeBot,
  normalizeScreen,
  type AccessRequest,
  type N8nState,
  type Bot,
  type CloudStatus,
  type ComfyState,
  type Entry,
  type Hello,
  type PairingRequest,
  type ScreenState,
  type Usage,
} from '@shared/models'
import type { Artifact, ArtifactApproval, ArtifactChunk, ArtifactCollection, ArtifactComment, ArtifactFetchResult, ArtifactLinkCheck, ArtifactOutline, ArtifactPublicLink, ArtifactPublicLinkCreated, ArtifactReviewItem, ArtifactReviewRoom, ArtifactSearchItem, ArtifactVersion, LibraryItem } from '@shared/artifacts'
import type { ArtifactAudit, ArtifactAuditReport, ArtifactMetrics, ArtifactMetricsReport, ArtifactVisualBatch } from '@shared/artifact-audit'
import type { OpenDesignState, OpenDesignUpdateState } from '@shared/design'
import { parseCallCue, type CallCue } from '@shared/calls'
import type { NetworkView } from '@shared/network'
import type { SyncedChat } from '@shared/sync'

/** How a client reaches a host API. Only loopback today: the computer's own host or an SSH tunnel. */
export type HostRoute = 'loopback' | 'direct' | 'relay'

export class HostError extends Error {
  constructor(
    readonly status: number,
    message: string,
  ) {
    super(message)
  }

  static unreachable() {
    return new HostError(0, "Can't reach your computer. Is it on and connected to the internet?")
  }

  /** The link failed, not the request: the same call can work once the computer is reachable again. */
  get isTransient() {
    return this.status === 0
  }
}

export interface HostTransport {
  call(method: string, body: unknown, timeoutMs: number): Promise<unknown>
  /** Each element is one event's JSON (what SSE puts after `data:`). */
  stream(path: string, onData: (line: string) => void, onEnd: (error: HostError | null) => void): () => void
}

export class LoopbackTransport implements HostTransport {
  constructor(
    readonly baseURL: string,
    private token: string,
  ) {}

  async call(method: string, body: unknown, timeoutMs: number) {
    try {
      return await window.codync.host.call(this.baseURL, this.token, method, body, timeoutMs)
    } catch (e) {
      const error = e as CallError
      throw new HostError(error.status ?? 0, error.status === 401 ? "This device isn't allowed on that computer anymore." : error.message)
    }
  }

  stream(path: string, onData: (line: string) => void, onEnd: (error: HostError | null) => void) {
    return window.codync.host.stream(`${this.baseURL}${path}`, this.token, onData, (error) =>
      onEnd(error ? new HostError(error.status, error.message) : null),
    )
  }
}

export type HostEvent =
  | { type: 'icons'; iconsRevision: number; icons: import('@shared/custom-icons').CustomIcons }
  /** `network` is null from hosts before the network view. */
  | { type: 'hello'; hostId: string; rev: number; usage: Usage; screen: ScreenState | null; network: NetworkView | null; n8n?: N8nState; opendesign?: OpenDesignState; comfyui?: ComfyState; icons?: import('@shared/custom-icons').CustomIcons }
  | { type: 'bot'; bot: Bot }
  | { type: 'botDeleted'; id: string; rev: number }
  | { type: 'entry'; entry: Entry }
  | { type: 'entryDeleted'; id: string; rev: number }
  /** A thread's root line says how many of its replies are unread. */
  | { type: 'thread'; threadId: string; botId: string; unread: number }
  | { type: 'usage'; usage: Usage }
  /** An artifact was published, updated or renamed (the catch-up replays it too). */
  | { type: 'artifact'; artifact: Artifact }
  | { type: 'screen'; screen: ScreenState }
  | { type: 'n8n'; n8n: N8nState }
  | { type: 'opendesign'; opendesign: OpenDesignState; update?: OpenDesignUpdateState }
  | { type: 'comfyui'; comfyui: ComfyState }
  | { type: 'accessRequests'; requests: AccessRequest[] }
  | { type: 'pairingRequests'; requests: PairingRequest[] }
  | { type: 'cloud'; cloud: CloudStatus }
  /** This computer's network changed (members, roles, presence, offered bots) or cloud assistants were switched. */
  | { type: 'network'; network: NetworkView }
  /** For the voice of a call in this app (only the computer's own apps receive this computer's calls' cues). */
  | { type: 'call'; cue: CallCue }
  /** These bots' routine-flow canvases changed: load them again. */
  | { type: 'routineFlow'; rev: number; botIds: string[] }
  | { type: 'whatsapp'; whatsapp: import('@shared/models').WhatsAppState }
  /** A draft or reading position another device saved. */
  | { type: 'syncState'; chat: SyncedChat; latestSeq: number }
  /** The daily summary or the alerts quiet hours held, sent once by the host. */
  | { type: 'notificationDigest'; title: string; body: string; botId: string; count: number }
  | { type: 'resync' }
  /** An event this app version couldn't read (host newer/older than the app). */
  | { type: 'undecodable'; kind: string }

export function parseEvent(line: string): HostEvent | null {
  let raw: Record<string, unknown>
  try {
    raw = JSON.parse(line) as Record<string, unknown>
  } catch {
    return null
  }
  const type = raw.type
  switch (type) {
    case 'icons':
      return { type, iconsRevision: Number(raw.iconsRevision ?? 0), icons: (raw.icons ?? {}) as import('@shared/custom-icons').CustomIcons }
    case 'hello':
      return {
        type,
        hostId: (raw.hostId as string) ?? '',
        rev: (raw.rev as number) ?? 0,
        usage: (raw.usage as Usage) ?? { providers: [] },
        screen: normalizeScreen(raw.screen as ScreenState | undefined),
        network: (raw.network as NetworkView | undefined) ?? null,
        n8n: normalizeN8n(raw.n8n as N8nState | undefined) ?? undefined,
        opendesign: normalizeOpenDesign(raw.opendesign as OpenDesignState | undefined) ?? undefined,
        comfyui: normalizeComfy(raw.comfyui as ComfyState | undefined) ?? undefined,
        icons: raw.icons as import('@shared/custom-icons').CustomIcons | undefined,
      }
    case 'bot': {
      const bot = raw.bot as (Bot & { deleted?: boolean }) | undefined
      if (!bot || typeof bot.id !== 'string') return { type: 'undecodable', kind: 'bot' }
      if (bot.deleted) return { type: 'botDeleted', id: bot.id, rev: bot.rev ?? 0 }
      return { type, bot: normalizeBot(bot) }
    }
    case 'whatsapp':
      return { type, whatsapp: raw.whatsapp as import('@shared/models').WhatsAppState }
    case 'syncState': {
      const chat = raw.chat as SyncedChat | undefined
      if (!chat || typeof chat.botId !== 'string') return { type: 'undecodable', kind: 'syncState' }
      return { type, chat, latestSeq: Number(raw.latestSeq ?? 0) }
    }
    case 'notificationDigest':
      return { type, title: String(raw.title ?? 'Codync'), body: String(raw.body ?? ''), botId: String(raw.botId ?? ''), count: Number(raw.count ?? 0) }
    case 'n8n': {
      const n8n = normalizeN8n(raw.n8n as N8nState | undefined)
      return n8n ? { type, n8n } : null
    }
    case 'opendesign': {
      const opendesign = normalizeOpenDesign(raw.opendesign as OpenDesignState | undefined)
      if (!opendesign) return null
      // The host repeats the updater at the top level of the event, so a client that only reads
      // events sees it; the payload carries the same object for a status call.
      const update = normalizeOpenDesignUpdate(raw.update as OpenDesignUpdateState | undefined) ?? opendesign.update ?? null
      return { type, opendesign: { ...opendesign, update } }
    }
    case 'comfyui': {
      const comfyui = normalizeComfy(raw.comfyui as ComfyState | undefined)
      return comfyui ? { type, comfyui } : null
    }
    case 'entryDeleted':
      return typeof raw.id === 'string' && typeof raw.rev === 'number' ? { type, id: raw.id, rev: raw.rev } : { type: 'undecodable', kind: 'entryDeleted' }
    case 'entry': {
      const entry = raw.entry as Entry | undefined
      if (!entry || typeof entry.id !== 'string' || typeof entry.botId !== 'string') return { type: 'undecodable', kind: 'entry' }
      return { type, entry: { ...entry, data: entry.data ?? {} } }
    }
    case 'usage':
      return raw.usage ? { type, usage: raw.usage as Usage } : null
    case 'artifact': {
      const artifact = raw.artifact as Artifact | undefined
      return artifact && typeof artifact.id === 'string' && typeof artifact.botId === 'string' ? { type, artifact } : null
    }
    case 'screen': {
      const screen = normalizeScreen(raw.screen as ScreenState | undefined)
      return screen ? { type, screen } : null
    }
    case 'accessRequests':
      return { type, requests: (raw.requests as AccessRequest[]) ?? [] }
    case 'pairingRequests':
      return { type, requests: (raw.requests as PairingRequest[]) ?? [] }
    case 'cloud':
      return raw.cloud ? { type, cloud: raw.cloud as CloudStatus } : null
    case 'network':
      return raw.network ? { type, network: raw.network as NetworkView } : null
    case 'call': {
      const cue = parseCallCue(raw)
      return cue ? { type, cue } : null
    }
    case 'routineFlow': {
      const botIds = Array.isArray(raw.botIds) ? raw.botIds.filter((id): id is string => typeof id === 'string') : null
      return botIds && typeof raw.rev === 'number' ? { type, rev: raw.rev, botIds } : { type: 'undecodable', kind: 'routineFlow' }
    }
    case 'thread':
      return typeof raw.threadId === 'string' && typeof raw.botId === 'string' && typeof raw.unread === 'number'
        ? { type, threadId: raw.threadId, botId: raw.botId, unread: raw.unread }
        : { type: 'undecodable', kind: 'thread' }
    case 'resync':
      return { type }
    default:
      return null
  }
}

/** The host's n8n state; null on a host that predates it. */
export function normalizeN8n(raw: N8nState | undefined): N8nState | null {
  if (!raw || typeof raw.state !== 'string' || !['stopped', 'starting', 'running', 'error'].includes(raw.state)) return null
  return {
    enabled: raw.enabled ?? false,
    state: raw.state,
    error: raw.error ?? null,
    url: raw.url ?? null,
    port: raw.port ?? 5679,
    path: raw.path ?? null,
    mcp: raw.mcp ?? false,
    auth: raw.auth ?? null,
  }
}

/** The host's ComfyUI checkout; null on a host that predates it. */
export function normalizeComfy(raw: ComfyState | undefined): ComfyState | null {
  if (!raw || typeof raw.state !== 'string' || !['stopped', 'starting', 'running', 'missing', 'error'].includes(raw.state)) return null
  return {
    enabled: raw.enabled ?? false,
    state: raw.state,
    error: raw.error ?? null,
    url: raw.url ?? null,
    port: raw.port ?? 8188,
    path: raw.path ?? null,
    version: raw.version ?? null,
    queue: raw.queue ?? undefined,
    backup: raw.backup ?? null,
    bootstrap: raw.bootstrap
      ? {
          phase: raw.bootstrap.phase ?? 'idle',
          error: raw.bootstrap.error ?? null,
          needed: raw.bootstrap.needed ?? raw.path == null,
        }
      : undefined,
  }
}

/** The host's OpenDesign studio; null on a host that predates it. */
export function normalizeOpenDesign(raw: OpenDesignState | undefined): OpenDesignState | null {
  if (!raw || typeof raw.state !== 'string' || !['stopped', 'starting', 'running', 'missing', 'error'].includes(raw.state)) return null
  return {
    enabled: raw.enabled ?? false,
    offline: raw.offline ?? false,
    state: raw.state,
    error: raw.error ?? null,
    url: raw.url ?? null,
    port: raw.port ?? 7456,
    path: raw.path ?? null,
    version: raw.version ?? null,
    dataPath: raw.dataPath ?? null,
    logTail: raw.logTail ?? '',
    space: raw.space ?? 0,
    update: normalizeOpenDesignUpdate(raw.update as OpenDesignUpdateState | undefined) ?? null,
  }
}

const UPDATE_PHASES: readonly string[] = [
  'idle',
  'checking',
  'downloading',
  'verifying',
  'unpacking',
  'testing',
  'switching',
  'done',
  'failed',
]

/** The managed engine's updater as the host reports it; null on a host that predates it. */
export function normalizeOpenDesignUpdate(raw: OpenDesignUpdateState | undefined): OpenDesignUpdateState | null {
  if (!raw || typeof raw.channel !== 'string') return null
  const channel = raw.channel === 'prerelease' ? 'prerelease' : 'stable'
  const phase = typeof raw.phase === 'string' && UPDATE_PHASES.includes(raw.phase) ? (raw.phase as OpenDesignUpdateState['phase']) : 'idle'
  const asset = raw.asset && typeof raw.asset.name === 'string' && typeof raw.asset.url === 'string'
    ? {
        name: raw.asset.name,
        url: raw.asset.url,
        size: typeof raw.asset.size === 'number' ? raw.asset.size : 0,
        checksum: raw.asset.checksum === true,
      }
    : null
  return {
    channel,
    minorPin: typeof raw.minorPin === 'string' && raw.minorPin ? raw.minorPin : null,
    auto: raw.auto === true,
    installed: typeof raw.installed === 'string' ? raw.installed : null,
    latest: typeof raw.latest === 'string' ? raw.latest : null,
    available: raw.available === true,
    notes: typeof raw.notes === 'string' ? raw.notes : null,
    asset,
    phase,
    error: typeof raw.error === 'string' ? raw.error : null,
    checkedAt: typeof raw.checkedAt === 'number' ? raw.checkedAt : null,
  }
}

/** Typed host calls (host/src/api/); anything else goes through `call`. */
export class HostClient {
  readFile(entryId: string, fileId: string, offset: number): Promise<{ data: string; size: number }> {
    return this.call('readFile', { entryId, fileId, offset })
  }

  library(botId: string): Promise<{ items: LibraryItem[] }> {
    return this.call('library', { botId })
  }

  readArtifact(botId: string, artifactId: string, offset: number): Promise<ArtifactChunk> {
    return this.call('readArtifact', { botId, artifactId, offset })
  }

  renameArtifact(botId: string, artifactId: string, title: string): Promise<{ artifact: Artifact }> {
    return this.call('renameArtifact', { botId, artifactId, title })
  }

  /** Where the artifact is in the user's review (`setArtifactApproval`); `note` is what the person says with it. */
  setArtifactApproval(botId: string, artifactId: string, approval: ArtifactApproval, note?: string): Promise<{ artifact: Artifact }> {
    return this.call('setArtifactApproval', { botId, artifactId, approval, ...(note?.trim() ? { note } : {}) })
  }

  /** The design review room: comparison with a saved version, comments and verdict (`artifactReviewRoom`). */
  artifactReviewRoom(botId: string, artifactId: string, compareAt?: number): Promise<ArtifactReviewRoom> {
    return this.call('artifactReviewRoom', { botId, artifactId, ...(compareAt === undefined ? {} : { compareAt }) })
  }

  /** Asks the artifact's bot for a new revision with the open comments and `note` (`requestArtifactRevision`). */
  requestArtifactRevision(botId: string, artifactId: string, note: string): Promise<{ artifact: Artifact }> {
    return this.call('requestArtifactRevision', { botId, artifactId, ...(note.trim() ? { note } : {}) })
  }

  /** One slide of a deck, by its position in `slides` (0-based); the deck's own approval follows (`setSlideApproval`). */
  setSlideApproval(botId: string, artifactId: string, index: number, approval: ArtifactApproval): Promise<{ artifact: Artifact }> {
    return this.call('setSlideApproval', { botId, artifactId, index, approval })
  }

  /** The artifacts waiting for the user's review (`reviewItems`), newest first; every bot unless `botId` is given. */
  reviewItems(botId?: string, projectId?: string, approval?: ArtifactApproval): Promise<{ items: ArtifactReviewItem[] }> {
    return this.call('reviewItems', {
      ...(botId ? { botId } : {}),
      ...(projectId ? { projectId } : {}),
      ...(approval ? { approval } : {}),
    })
  }

  /** This computer's signature over the artifact's current version (`signArtifact`). */
  signArtifact(botId: string, artifactId: string): Promise<{ artifact: Artifact }> {
    return this.call('signArtifact', { botId, artifactId })
  }

  /** Whether the version shown still matches its signature (`verifyArtifact`). */
  verifyArtifact(botId: string, artifactId: string): Promise<{ valid: boolean; reason: string; artifact: Artifact }> {
    return this.call('verifyArtifact', { botId, artifactId })
  }

  /** A URL an artifact asked for, fetched by the host under its egress policy (`artifactFetch`). */
  artifactFetch(botId: string, url: string, options: { method?: string; body?: unknown } = {}): Promise<ArtifactFetchResult> {
    return this.call('artifactFetch', { botId, url, ...(options.method ? { method: options.method } : {}), ...(options.body !== undefined ? { body: options.body } : {}) })
  }

  /** The artifact's headings, landmarks and images as a screen reader meets them (`pageOutline`). */
  pageOutline(botId: string, artifactId: string): Promise<ArtifactOutline> {
    return this.call('pageOutline', { botId, artifactId })
  }

  /** Probes the artifact's http(s) links under the host's egress policy (`checkLinks`); 20 links may take a while. */
  checkLinks(botId: string, artifactId: string): Promise<ArtifactLinkCheck> {
    return this.call('checkLinks', { botId, artifactId }, 60_000)
  }

  /** Uploads the version shown as a public HTTPS snapshot (`publishArtifactLink`); `days` is 1–365. */
  publishArtifactLink(botId: string, artifactId: string, days = 7): Promise<ArtifactPublicLinkCreated> {
    return this.call('publishArtifactLink', { botId, artifactId, days }, 90_000)
  }

  /** The artifact's public links, newest first (`artifactLinks`); expired and revoked ones carry no URL. */
  artifactLinks(botId: string, artifactId: string): Promise<{ links: ArtifactPublicLink[] }> {
    return this.call('artifactLinks', { botId, artifactId })
  }

  /** Stops a public link at once (`revokeArtifactLink`). */
  revokeArtifactLink(botId: string, artifactId: string, linkId: string): Promise<{ revoked: true; id: string }> {
    return this.call('revokeArtifactLink', { botId, artifactId, linkId })
  }

  /** The artifact's axe-core violations merged with the host's lint (`artifactAudit`). */
  artifactAudit(botId: string, artifactId: string, report: ArtifactAuditReport): Promise<ArtifactAudit> {
    return this.call('artifactAudit', { botId, artifactId, ...report })
  }

  /** The page's measured numbers with the deltas from the run before (`artifactMetrics`). */
  artifactMetrics(botId: string, artifactId: string, metrics?: ArtifactMetrics): Promise<ArtifactMetricsReport> {
    return this.call('artifactMetrics', { botId, artifactId, ...(metrics ? { metrics } : {}) })
  }

  /** Every artifact of the bot compared with its baseline (`visualTestAll`); rendering them takes a while. */
  visualTestAll(botId: string): Promise<ArtifactVisualBatch> {
    return this.call('visualTestAll', { botId }, 600_000)
  }

  /** The artifact viewers' settings kept on this computer (`viewerPreferences`). */
  viewerPreferences(): Promise<{ reducedMotion: boolean }> {
    return this.call('viewerPreferences', {})
  }

  /** Stills the artifact viewers' motion, or lets it play again (`setViewerPreferences`). */
  setViewerPreferences(reducedMotion: boolean): Promise<{ reducedMotion: boolean }> {
    return this.call('setViewerPreferences', { reducedMotion })
  }

  /** The artifact's saved versions, newest first (`artifactVersions`). */
  artifactVersions(botId: string, artifactId: string): Promise<{ versions: ArtifactVersion[] }> {
    return this.call('artifactVersions', { botId, artifactId })
  }

  /** One saved version's HTML (`readArtifactVersion`), for a diff. */
  readArtifactVersion(botId: string, artifactId: string, at: number): Promise<{ data: string; size: number; at: number }> {
    return this.call('readArtifactVersion', { botId, artifactId, at })
  }

  /** The artifacts in this chat's Library whose title or text has `query` (`searchArtifacts`). */
  searchArtifacts(botId: string, query: string): Promise<{ items: ArtifactSearchItem[] }> {
    return this.call('searchArtifacts', { botId, query })
  }

  /** The chat's artifact collections (`collections`), newest change first. */
  collections(botId: string): Promise<{ collections: ArtifactCollection[] }> {
    return this.call('collections', { botId })
  }

  /** Saves `name` with `artifactIds` (`setCollection`); an empty list removes it. */
  setCollection(botId: string, name: string, artifactIds: string[]): Promise<{ collections: ArtifactCollection[] }> {
    return this.call('setCollection', { botId, name, artifactIds })
  }

  /** The bot that owns an artifact, whatever chat it is in (`resolveArtifact`), for a link inside one. */
  resolveArtifact(artifactId: string): Promise<{ botId: string; artifact: Artifact }> {
    return this.call('resolveArtifact', { artifactId })
  }

  /** Counts one export this app renders itself (`noteExport`), so it spends the day's allowance. */
  noteExport(): Promise<{ exportsToday: number; exportsPerDay: number }> {
    return this.call('noteExport', {})
  }

  /** Makes the version published at `at` current again (`restoreArtifact`). */
  restoreArtifact(botId: string, artifactId: string, at: number): Promise<{ artifact: Artifact }> {
    return this.call('restoreArtifact', { botId, artifactId, at })
  }

  /** An artifact's whole HTML (`exportArtifact`), counted against the day's export quota. */
  exportArtifact(botId: string, artifactId: string): Promise<{ data: string; size: number; sha256: string; artifact: Artifact }> {
    return this.call('exportArtifact', { botId, artifactId })
  }

  /** A PDF or PNG the host renders from the artifact (`exportArtifactFile`), counted the same way. */
  exportArtifactFile(botId: string, artifactId: string, format: 'pdf' | 'png'): Promise<{ data: string; size: number; sha256: string; format: 'pdf' | 'png'; artifact: Artifact }> {
    return this.call('exportArtifactFile', { botId, artifactId, format }, 120_000)
  }

  pinArtifact(botId: string, artifactId: string, pinned: boolean): Promise<{ artifact: Artifact }> {
    return this.call('pinArtifact', { botId, artifactId, pinned })
  }

  /** A QR for the artifact's `codync://artifact/<id>` link, as SVG (`artifactQr`). */
  artifactQr(botId: string, artifactId: string): Promise<{ svg: string; payload: string; version: number; size: number }> {
    return this.call('artifactQr', { botId, artifactId })
  }

  /** A corner label the viewers and PDF or PNG exports carry; an empty text clears it (`watermarkArtifact`). */
  watermarkArtifact(botId: string, artifactId: string, text: string): Promise<{ artifact: Artifact }> {
    return this.call('watermarkArtifact', { botId, artifactId, text })
  }

  /** An artifact's anchored comments, newest first (`artifactComments`). */
  artifactComments(botId: string, artifactId: string): Promise<{ comments: ArtifactComment[] }> {
    return this.call('artifactComments', { botId, artifactId })
  }

  /** Stores a comment against one node of an artifact (`addArtifactComment`); `shot` is a base64 PNG crop. */
  addArtifactComment(botId: string, artifactId: string, selector: string, text: string, shot?: string): Promise<{ comment: ArtifactComment }> {
    return this.call('addArtifactComment', { botId, artifactId, selector, text, ...(shot ? { shot } : {}) })
  }

  /** Removes the artifact and its versions; its cards stay in the chat. */
  deleteArtifact(botId: string, artifactId: string): Promise<{ deleted: true }> {
    return this.call('deleteArtifact', { botId, artifactId })
  }

  constructor(readonly transport: HostTransport) {}

  call<T>(method: string, body: unknown = {}, timeoutMs = 20_000): Promise<T> {
    return this.transport.call(method, body, timeoutMs) as Promise<T>
  }

  /** Catch-up since `since`, then live updates. */
  events(since: number, client: string, onEvent: (e: HostEvent) => void, onEnd: (error: HostError | null) => void) {
    const query = new URLSearchParams({ since: String(since), client })
    return this.transport.stream(`/events?${query}`, (line) => {
      const event = parseEvent(line)
      if (event) onEvent(event)
    }, onEnd)
  }

  hello() {
    return this.call<Hello>('hello').then((h) => ({ ...h, backends: h.backends ?? [], screen: normalizeScreen(h.screen) ?? undefined }))
  }

  async history(botId: string, beforeSeq: number, limit = 100) {
    return (await this.call<{ entries: Entry[] }>('history', { botId, beforeSeq, limit })).entries
  }

  /** A side conversation: a document's (`doc:<id>`). The chat itself has no threads. */
  async thread(botId: string, rootId: string) {
    return (await this.call<{ entries: Entry[] }>('thread', { botId, rootId })).entries
  }

  async botConversation(botId: string, peerId: string) {
    return (await this.call<{ entries: Entry[] }>('botConversation', { botId, peerId })).entries
  }

  /** `pasted`: what the user pasted rather than typed, which memory never takes as their own words. `replyTo`: the
   * chat message this one replies to. `threadId`: a document's side conversation it goes to. `form`: the values an
   * artifact's own form collected. */
  async send(botId: string, text: string, clientNonce: string, attachments: string[] | null, pasted: string[] = [], replyTo: string | null = null, threadId: string | null = null, call: string | null = null, form: Record<string, unknown> | null = null) {
    return (await this.call<{ entry: Entry }>('send', { botId, text, clientNonce, attachments, ...(pasted.length ? { pasted } : {}), ...(replyTo ? { replyTo } : {}), ...(threadId ? { threadId } : {}), ...(call ? { call } : {}), ...(form ? { form } : {}) })).entry
  }

  /** Bytes per `upload` call: base64 of it stays well under the channel's 1 MiB message. */
  static uploadChunk = 384 * 1024

  async upload(botId: string, uploadId: string, name: string, data: Uint8Array, onProgress?: (sent: number) => void) {
    let offset = 0
    do {
      const end = Math.min(offset + HostClient.uploadChunk, data.length)
      await this.call('upload', { botId, uploadId, name, data: toBase64(data.subarray(offset, end)), offset, done: end === data.length }, 60_000)
      offset = end
      onProgress?.(offset)
    } while (offset < data.length)
  }

  async readUpload(botId: string, uploadId: string) {
    const parts: Uint8Array[] = []
    let size = 0
    for (;;) {
      const res = await this.call<{ data: string; size: number }>('readUpload', { botId, uploadId, offset: size }, 60_000)
      const chunk = fromBase64(res.data)
      if (!chunk.length) break
      parts.push(chunk)
      size += chunk.length
      if (size >= res.size) break
    }
    const out = new Uint8Array(size)
    let at = 0
    for (const p of parts) {
      out.set(p, at)
      at += p.length
    }
    return out
  }
}

export function toBase64(bytes: Uint8Array) {
  let binary = ''
  for (let i = 0; i < bytes.length; i += 0x8000) binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000))
  return btoa(binary)
}

export function fromBase64(text: string) {
  const binary = atob(text)
  const out = new Uint8Array(binary.length)
  for (let i = 0; i < binary.length; i++) out[i] = binary.charCodeAt(i)
  return out
}
