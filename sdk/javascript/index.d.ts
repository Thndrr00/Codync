export type Json = null | boolean | number | string | Json[] | { [key: string]: Json }
export type EventKind = 'bot' | 'entry' | 'artifact'
export interface WebhookEvent { version: 1; id: string; event: EventKind; at: number; rev: number; entityId: string; botId: string | null }
export interface Delivery { id: string; event: EventKind; at: number; rev: number; attempts: number; state: 'delivered' | 'failed'; httpStatus: number | null }
export interface WebhookStatus { url: string | null; events: EventKind[]; secret: boolean; lastDelivery: Delivery | null }
export interface SearchHit { id: string; botId: string; threadId: string | null; seq: number; text: string; createdAt: number }
export interface Methods {
  eventWebhooks: { request: Record<string, never>; response: WebhookStatus }
  setEventWebhook: { request: { url: string; events?: EventKind[]; secret?: string }; response: WebhookStatus }
  searchMessages: { request: { query: string; botIds: string[]; scope?: 'all' | 'main' | 'threads'; beforeSeq?: number; limit?: number }; response: { results: SearchHit[]; next: number | null } }
}
export interface HostEvent { type: string; rev?: number; [key: string]: unknown }
export class HostError extends Error { status: number; constructor(status: number, message: string) }
export class HostClient {
  constructor(options: { token: string; baseUrl?: string; fetch?: typeof fetch })
  call<M extends keyof Methods>(method: M, body: Methods[M]['request'], options?: { signal?: AbortSignal }): Promise<Methods[M]['response']>
  call(method: string, body?: Json, options?: { signal?: AbortSignal }): Promise<unknown>
  openapi(options?: { signal?: AbortSignal }): Promise<Record<string, unknown>>
  subscribe(onEvent: (event: HostEvent) => void, options?: { since?: number; onError?: (error: Error) => void; signal?: AbortSignal }): { close(): void; readonly revision: number }
}
export function verifyEventWebhook(body: string | Uint8Array, signature: string, secret: string, options?: { now?: number; toleranceMs?: number }): WebhookEvent
