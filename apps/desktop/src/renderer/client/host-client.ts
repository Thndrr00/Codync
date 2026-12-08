import type { CallError } from '@shared/ipc'
import {
  normalizeBot,
  normalizeScreen,
  type AccessRequest,
  type N8nState,
  type Bot,
  type CloudStatus,
  type Entry,
  type Hello,
  type PairingRequest,
  type ScreenState,
  type ThreadInfo,
  type Usage,
} from '@shared/models'
import type { Artifact, ArtifactChunk, LibraryItem, ServerLibraryFilter, ServerLibraryItem } from '@shared/artifacts'
import { parseCallCue, type CallCue } from '@shared/calls'
import type { NetworkView } from '@shared/network'
import { trNow } from '../lib/l10n.ts'

/** How a client reaches a host API: loopback (the computer's own host or an SSH tunnel) or the relay (a cloud computer). */
export type HostRoute = 'loopback' | 'direct' | 'relay'

export class HostError extends Error {
  constructor(
    readonly status: number,
    message: string,
    /** The computer isn't connected to the relay: a cloud computer asleep (the connection wakes it), or one that's off. */
    readonly offline = false,
  ) {
    super(message)
  }

  static unreachable() {
    return new HostError(0, trNow("Can't reach your computer. Is it on and connected to the internet?"))
  }

  /** The link failed, not the request: the same call can work once the computer is reachable again. */
  get isTransient() {
    return this.status === 0
  }
}

/** Writes a person starts once from the UI: `call` gives each a key, so a repeat under the same key
 * replays the first answer instead of running twice (docs/reference/api-http.md). A chat message
 * passes its own nonce instead, which survives the retry of that message. */
const IDEMPOTENT_WRITES = new Set([
  'send',
  'createBot',
  'installConnector',
  'installMarketApp',
  'installAgent',
  'installSkill',
  'installTeam',
  'respondPermission',
  'answerScreenRequest',
  'decideAccessRequest',
  'decidePairing',
  'runRoutine',
  'saveRoutine',
  'saveRoutineWithOutputs',
])

export interface HostTransport {
  /** How it reaches the host, shown in the thread header. */
  readonly route?: HostRoute
  call(method: string, body: unknown, timeoutMs: number, idempotencyKey?: string): Promise<unknown>
  /** Each element is one event's JSON (what SSE puts after `data:`). */
  stream(path: string, onData: (line: string) => void, onEnd: (error: HostError | null) => void): () => void
}

export class LoopbackTransport implements HostTransport {
  readonly route = 'loopback'

  constructor(
    readonly baseURL: string,
    private token: string,
  ) {}

  async call(method: string, body: unknown, timeoutMs: number, idempotencyKey?: string) {
    try {
      return await window.codync.host.call(this.baseURL, this.token, method, body, timeoutMs, idempotencyKey)
    } catch (e) {
      const error = e as CallError
      throw new HostError(error.status ?? 0, error.status === 401 ? trNow("This device isn't allowed on that computer anymore.") : error.message)
    }
  }

  stream(path: string, onData: (line: string) => void, onEnd: (error: HostError | null) => void) {
    return window.codync.host.stream(`${this.baseURL}${path}`, this.token, onData, (error) =>
      onEnd(error ? new HostError(error.status, error.message) : null),
    )
  }
}

/** An account computer through the relay's encrypted channel, which the main process keeps (`main/channel`). */
export class ChannelTransport implements HostTransport {
  readonly route = 'relay'

  constructor(
    readonly computerId: string,
    private signKey: string,
  ) {}

  async call(method: string, body: unknown, timeoutMs: number, idempotencyKey?: string) {
    try {
      return await window.codync.channel.call(this.computerId, this.signKey, method, body, timeoutMs, idempotencyKey)
    } catch (e) {
      throw channelError(e as CallError)
    }
  }

  stream(path: string, onData: (line: string) => void, onEnd: (error: HostError | null) => void) {
    return window.codync.channel.stream(this.computerId, this.signKey, path, onData, (error) => onEnd(error ? channelError(error) : null))
  }
}

const channelError = (e: CallError) => new HostError(e.status ?? 0, e.message, e.offline === true)

export type HostEvent =
  | { type: 'icons'; iconsRevision: number; icons: import('@shared/custom-icons').CustomIcons }
  /** `network` is null from hosts before the network view. */
  | { type: 'hello'; hostId: string; rev: number; usage: Usage; screen: ScreenState | null; network: NetworkView | null; n8n?: N8nState; icons?: import('@shared/custom-icons').CustomIcons }
  | { type: 'bot'; bot: Bot }
  | { type: 'botDeleted'; id: string; rev: number }
  | { type: 'entry'; entry: Entry }
  | { type: 'entryDeleted'; id: string; rev: number }
  /** A chat's or group's messages and turns went; its side threads and setup stay. */
  | { type: 'historyCleared'; botId: string; deleted: number; rev: number }
  /** This computer's server settings changed: response style, Claude Code setup, remote control policy. */
  | { type: 'serverSettings'; settings: import('../store/bot-mirror').ServerSettings }
  /** A thread's root line says how many of its replies are unread, and carries its summary for the chip under it
   * (`thread` is null once the thread has nothing left, as after deleting it). */
  | { type: 'thread'; threadId: string; botId: string; unread: number; thread: import('@shared/models').ThreadSummary | null }
  | { type: 'usage'; usage: Usage }
  /** An artifact was published, updated or renamed (the catch-up replays it too). */
  | { type: 'artifact'; artifact: Artifact }
  | { type: 'screen'; screen: ScreenState }
  | { type: 'n8n'; n8n: N8nState }
  | { type: 'accessRequests'; requests: AccessRequest[] }
  | { type: 'pairingRequests'; requests: PairingRequest[] }
  | { type: 'cloud'; cloud: CloudStatus }
  /** The computer took a new name (a cloud computer renamed from any device): its `hello` says it from now on. */
  | { type: 'name'; name: string }
  /** This computer's network changed (members, roles, presence, offered bots) or cloud assistants were switched. */
  | { type: 'network'; network: NetworkView }
  /** For the voice of a call in this app (only the computer's own apps receive this computer's calls' cues). */
  | { type: 'call'; cue: CallCue }
  /** These bots' routine-flow canvases changed: load them again. */
  | { type: 'routineFlow'; rev: number; botIds: string[] }
  /** What a view shows changed (`chat:<botId>`, `routine:<botId>`); card K4. */
  | { type: 'viewState'; view: string; rev: number; state: Record<string, unknown>; by: string }
  /** The agent invoked one of a view's named actions: the screen showing it follows. */
  | { type: 'viewAction'; view: string; action: string; arguments: Record<string, unknown>; rev: number }
  /** A host-served mini-app page asked for one of its granted Codync actions (card K15). */
  | { type: 'webMcpAction'; action: string; arguments: Record<string, unknown>; botId: string; slug: string }
  | { type: 'whatsapp'; whatsapp: import('@shared/models').WhatsAppState }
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
    case 'n8n': {
      const n8n = normalizeN8n(raw.n8n as N8nState | undefined)
      return n8n ? { type, n8n } : null
    }
    case 'entryDeleted':
      return typeof raw.id === 'string' && typeof raw.rev === 'number' ? { type, id: raw.id, rev: raw.rev } : { type: 'undecodable', kind: 'entryDeleted' }
    case 'historyCleared':
      return typeof raw.botId === 'string' && typeof raw.rev === 'number'
        ? { type, botId: raw.botId, deleted: Number(raw.deleted ?? 0), rev: raw.rev }
        : { type: 'undecodable', kind: 'historyCleared' }
    case 'serverSettings':
      return raw.settings ? { type, settings: raw.settings as import('../store/bot-mirror').ServerSettings } : null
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
    case 'name':
      return typeof raw.name === 'string' ? { type, name: raw.name } : null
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
    case 'viewState': {
      const state = raw.state && typeof raw.state === 'object' && !Array.isArray(raw.state) ? (raw.state as Record<string, unknown>) : null
      return typeof raw.view === 'string' && typeof raw.rev === 'number' && state
        ? { type, view: raw.view, rev: raw.rev, state, by: typeof raw.by === 'string' ? raw.by : 'client' }
        : { type: 'undecodable', kind: 'viewState' }
    }
    case 'viewAction': {
      const args = raw.arguments && typeof raw.arguments === 'object' ? (raw.arguments as Record<string, unknown>) : {}
      return typeof raw.view === 'string' && typeof raw.action === 'string'
        ? { type, view: raw.view, action: raw.action, arguments: args, rev: typeof raw.rev === 'number' ? raw.rev : 0 }
        : { type: 'undecodable', kind: 'viewAction' }
    }
    case 'webMcpAction': {
      const args = raw.arguments && typeof raw.arguments === 'object' ? (raw.arguments as Record<string, unknown>) : {}
      return typeof raw.action === 'string' && typeof raw.botId === 'string' && typeof raw.slug === 'string'
        ? { type, action: raw.action, arguments: args, botId: raw.botId, slug: raw.slug }
        : { type: 'undecodable', kind: 'webMcpAction' }
    }
    case 'thread': {
      const thread = raw.thread as import('@shared/models').ThreadSummary | null | undefined
      return typeof raw.threadId === 'string' && typeof raw.botId === 'string' && typeof raw.unread === 'number'
        ? { type, threadId: raw.threadId, botId: raw.botId, unread: raw.unread, thread: thread && typeof thread.count === 'number' ? thread : null }
        : { type: 'undecodable', kind: 'thread' }
    }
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

/** Typed host calls (host/src/api/); anything else goes through `call`. */
export class HostClient {
  readFile(entryId: string, fileId: string, offset: number): Promise<{ data: string; size: number }> {
    return this.call('readFile', { entryId, fileId, offset })
  }

  library(botId: string): Promise<{ items: LibraryItem[] }> {
    return this.call('library', { botId })
  }

  /** Every bot's Library on this computer, newest first; `all` sends no filter. */
  serverLibrary(filter: ServerLibraryFilter = 'all'): Promise<{ items: ServerLibraryItem[] }> {
    return this.call('serverLibrary', filter === 'all' ? {} : { filter })
  }

  readArtifact(botId: string, artifactId: string, offset: number): Promise<ArtifactChunk> {
    return this.call('readArtifact', { botId, artifactId, offset })
  }

  renameArtifact(botId: string, artifactId: string, title: string): Promise<{ artifact: Artifact }> {
    return this.call('renameArtifact', { botId, artifactId, title })
  }

  /** Replaces a diagram's scene; `sha256` is the version the editor started from. */
  saveArtifactScene(botId: string, artifactId: string, scene: unknown, sha256?: string): Promise<{ artifact: Artifact }> {
    return this.call('saveArtifactScene', { botId, artifactId, scene, ...(sha256 ? { sha256 } : {}) })
  }

  constructor(readonly transport: HostTransport) {}

  call<T>(method: string, body: unknown = {}, timeoutMs = 20_000, idempotencyKey?: string): Promise<T> {
    const key = idempotencyKey ?? (IDEMPOTENT_WRITES.has(method) ? crypto.randomUUID() : undefined)
    return this.transport.call(method, body, timeoutMs, key) as Promise<T>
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

  /** One thread with its lines and its row: a chat's own, a document's (`doc:<id>`), a routine's. */
  async thread(botId: string, rootId: string) {
    return this.call<{ entries: Entry[]; thread: ThreadInfo | null }>('thread', { botId, rootId })
  }

  /** A chat's threads, the most recently written first; the archive drawer instead when `archived`. */
  async threads(botId: string, archived = false) {
    return (await this.call<{ threads: ThreadInfo[] }>('threads', { botId, archived })).threads
  }

  /** Opens a thread on a chat, optionally branched from one of its messages, and answers its root. */
  async createThread(botId: string, title = '', fromEntryId: string | null = null) {
    return (await this.call<{ threadId: string }>('createThread', { botId, title, ...(fromEntryId ? { fromEntryId } : {}) })).threadId
  }

  async renameThread(threadId: string, title: string) {
    return this.call('renameThread', { threadId, title })
  }

  /** Keeps a dictation as a thread of its own, linked to the chat it was dictated in. */
  async keepDictation(botId: string, text: string, sourceEntryId: string | null = null) {
    return this.call<{ threadId: string; entry: Entry }>('keepDictation', {
      botId,
      text,
      ...(sourceEntryId ? { sourceEntryId } : {}),
    })
  }

  async archiveThread(threadId: string, archived = true) {
    return this.call('archiveThread', { threadId, archived })
  }

  async deleteThread(threadId: string) {
    return this.call('deleteThread', { threadId })
  }

  async botConversation(botId: string, peerId: string) {
    return (await this.call<{ entries: Entry[] }>('botConversation', { botId, peerId })).entries
  }

  /** `pasted`: what the user pasted rather than typed, which memory never takes as their own words. `replyTo`: the
   * chat message this one replies to. `threadId`: a document's side conversation it goes to. */
  async send(botId: string, text: string, clientNonce: string, attachments: string[] | null, pasted: string[] = [], replyTo: string | null = null, threadId: string | null = null, call: string | null = null) {
    return (await this.call<{ entry: Entry }>('send', { botId, text, clientNonce, attachments, ...(pasted.length ? { pasted } : {}), ...(replyTo ? { replyTo } : {}), ...(threadId ? { threadId } : {}), ...(call ? { call } : {}) }, 20_000, clientNonce || undefined)).entry
  }

  /** Bytes per `upload` call: base64 of it stays well under the channel's 1 MiB message. */
  static uploadChunk = 384 * 1024

  async upload(botId: string, uploadId: string, name: string, data: Uint8Array, onProgress?: (sent: number) => void, shouldStop?: () => boolean) {
    let offset = 0
    do {
      if (shouldStop?.()) throw new Error('Upload cancelled')
      const end = Math.min(offset + HostClient.uploadChunk, data.length)
      await this.call('upload', { botId, uploadId, name, data: toBase64(data.subarray(offset, end)), offset, done: end === data.length }, 60_000)
      offset = end
      onProgress?.(offset)
    } while (offset < data.length)
  }

  /** Drops a file the user stopped uploading: the computer deletes its partial chunks. */
  async cancelUpload(botId: string, uploadId: string) {
    return this.call<{ removed: boolean }>('cancelUpload', { botId, uploadId })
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
