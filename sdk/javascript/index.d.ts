export type Json = null | boolean | number | string | Json[] | { [key: string]: Json }
export type EventKind = 'bot' | 'entry' | 'artifact' | 'routine' | 'approval' | 'report'
export type ProblemKind = 'problem' | 'crash'
export type Platform = 'ios' | 'android' | 'macos' | 'linux' | 'windows' | 'other'

export interface WebhookEvent {
  version: 1
  id: string
  event: EventKind
  at: number
  rev: number
  entityId: string
  botId: string | null
  /** An approval's card state, a routine run's status or a problem report's state. */
  state?: string
  /** A routine event only: the routine whose run ended. */
  routineId?: string
}
export interface Delivery {
  id: string
  event: EventKind
  at: number
  rev: number
  attempts: number
  state: 'delivered' | 'failed'
  httpStatus: number | null
}
/** One saved webhook: its address, its kinds and its last delivery. The secret is never returned. */
export interface Webhook {
  id: string
  url: string
  events: EventKind[]
  secret: boolean
  lastDelivery: Delivery | null
}
export interface WebhookList {
  subscriptions: Webhook[]
  /** Every kind this host offers, in the order it lists them. */
  kinds: EventKind[]
  /** The first subscription, flat: what a client that knew only one webhook reads. */
  url: string | null
  events: EventKind[]
  secret: boolean
  lastDelivery: Delivery | null
}
export interface SearchHit {
  id: string
  botId: string
  threadId: string | null
  seq: number
  text: string
  createdAt: number
}
export interface Entry {
  id: string
  seq: number
  botId: string
  rev: number
  kind: string
  turn: number
  data: Record<string, Json>
  createdAt: number
  updatedAt: number
  threadId?: string | null
}
export interface CallLine {
  from: 'user' | 'voice'
  text: string
  at?: number
  id?: string
}
export interface ProblemReportPreview {
  versions: { host: string; app: string }
  platform: string
  correlation: Record<string, Json>
  diagnostics: Record<string, Json>
  errors: Record<string, Json>[]
}
export interface ProblemReport {
  id: string
  at: number
  /** The host's word: `sending`, `sent` once accepted, or `failed` while it waits for a retry. */
  state: 'sending' | 'sent' | 'failed'
  attempts?: number
  nextAttemptAt?: number | null
  lastError?: string | null
  deliveredAt?: number | null
  kind: ProblemKind
  description: string
  appVersion?: string
  hostVersion?: string
  platform?: string
  correlation?: Record<string, Json>
  screenshot?: { format: string; bytes: number } | null
}
export interface ProblemReportBody {
  kind?: ProblemKind
  description: string
  includeErrors?: boolean
  includeLog?: boolean
  screenshot?: string
  botId?: string
  entryId?: string
  platform?: Platform
  appVersion?: string
}
export interface SubmitProblemReportBody extends ProblemReportBody {
  consent: true
}
export interface SetEventWebhookBody {
  /** The subscription to edit; absent edits the first or adds one with `create`. */
  id?: string
  /** Add a new subscription rather than edit the first. */
  create?: boolean
  /** Empty removes the subscription. */
  url: string
  events?: EventKind[]
  /** Required for a new subscription; kept out of every answer. */
  secret?: string
}

export interface Methods {
  eventWebhooks: { request: Record<string, never>; response: WebhookList }
  setEventWebhook: { request: SetEventWebhookBody; response: WebhookList }
  deleteEventWebhook: { request: { id: string }; response: WebhookList }
  searchMessages: {
    request: { query: string; botIds: string[]; scope?: 'all' | 'main' | 'threads'; beforeSeq?: number; limit?: number }
    response: { results: SearchHit[]; next: number | null }
  }
  callEntries: { request: { botId: string; callId: string }; response: { entries: Entry[] } }
  setCallNotes: { request: { botId: string; entryId: string; notes: string }; response: { entry: Entry } }
  problemReportPreview: { request: ProblemReportBody; response: ProblemReportPreview }
  submitProblemReport: { request: SubmitProblemReportBody; response: { report: ProblemReport } }
  problemReports: { request: Record<string, never>; response: { reports: ProblemReport[] } }
  retryProblemReport: { request: { id: string }; response: { report: ProblemReport } }
}

export interface HostEvent {
  type: string
  rev?: number
  [key: string]: unknown
}
export interface HostClientOptions {
  token: string
  baseUrl?: string
  fetch?: typeof fetch
}
export interface SubscribeOptions {
  since?: number
  /** Only these event names reach the handler; the revision still advances past the others. */
  types?: string[]
  onError?: (error: Error) => void
  signal?: AbortSignal
}
export declare const eventKinds: readonly EventKind[]

export class HostError extends Error {
  status: number
  constructor(status: number, message: string)
}
export class HostClient {
  constructor(options: HostClientOptions)
  call<M extends keyof Methods>(method: M, body: Methods[M]['request'], options?: { signal?: AbortSignal }): Promise<Methods[M]['response']>
  call(method: string, body?: Json, options?: { signal?: AbortSignal }): Promise<unknown>
  openapi(options?: { signal?: AbortSignal }): Promise<Record<string, unknown>>
  search(query: string, options?: {
    botIds: string[]
    scope?: 'all' | 'main' | 'threads'
    beforeSeq?: number
    limit?: number
    signal?: AbortSignal
  }): Promise<Methods['searchMessages']['response']>
  callEntries(botId: string, callId: string, options?: { signal?: AbortSignal }): Promise<Methods['callEntries']['response']>
  setCallNotes(botId: string, entryId: string, notes: string, options?: { signal?: AbortSignal }): Promise<Methods['setCallNotes']['response']>
  problemReports(options?: { signal?: AbortSignal }): Promise<Methods['problemReports']['response']>
  problemReportPreview(body: ProblemReportBody, options?: { signal?: AbortSignal }): Promise<ProblemReportPreview>
  submitProblemReport(body: SubmitProblemReportBody, options?: { signal?: AbortSignal }): Promise<Methods['submitProblemReport']['response']>
  retryProblemReport(id: string, options?: { signal?: AbortSignal }): Promise<Methods['retryProblemReport']['response']>
  eventWebhooks(options?: { signal?: AbortSignal }): Promise<WebhookList>
  setEventWebhook(body: SetEventWebhookBody, options?: { signal?: AbortSignal }): Promise<WebhookList>
  deleteEventWebhook(id: string, options?: { signal?: AbortSignal }): Promise<WebhookList>
  subscribe(onEvent: (event: HostEvent) => void, options?: SubscribeOptions): { close(): void; readonly revision: number }
}
export function verifyEventWebhook(body: string | Uint8Array, signature: string, secret: string, options?: { now?: number; toleranceMs?: number }): WebhookEvent
