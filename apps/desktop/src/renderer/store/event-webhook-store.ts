import { Observable } from '../lib/observable.ts'
import type { HostClient } from '../client/host-client'

export type EventKind = 'bot' | 'entry' | 'artifact'
export const EVENT_KINDS: readonly EventKind[] = ['bot', 'entry', 'artifact']

export interface EventDelivery {
  id: string
  at: number
  event: EventKind
  rev: number
  attempts: number
  state: 'delivered' | 'failed'
  httpStatus: number | null
}

export interface EventWebhookStatus {
  url: string | null
  events: EventKind[]
  secret: boolean
  lastDelivery: EventDelivery | null
}

/**
 * The computer's one event webhook: where metadata-only events go, which kinds, and the last delivery.
 * The host keeps the signing secret in its vault and never returns it.
 */
export class EventWebhookStore extends Observable {
  status: EventWebhookStatus | null = null
  url = ''
  events = new Set<EventKind>(['entry'])
  secret = ''
  loading = false
  busy = false
  error: string | null = null
  private client: () => Promise<HostClient>
  constructor(client: () => Promise<HostClient>) { super(); this.client = client }

  setUrl(url: string) { this.url = url; this.changed() }
  setSecret(secret: string) { this.secret = secret; this.changed() }
  toggle(kind: EventKind, on: boolean) {
    const next = new Set(this.events)
    if (on) next.add(kind)
    else next.delete(kind)
    this.events = next
    this.changed()
  }

  /** A secret is needed the first time; an existing one is kept when the field is left empty. */
  get canSave(): boolean {
    return !this.busy && this.url.trim() !== '' && this.events.size > 0
      && (this.secret !== '' || this.status?.secret === true)
  }

  async load() {
    this.loading = true; this.error = null; this.changed()
    try { this.apply(await (await this.client()).call<EventWebhookStatus>('eventWebhooks', {})) }
    catch (error) { this.error = message(error) }
    finally { this.loading = false; this.changed() }
  }

  async save() {
    if (!this.canSave) return
    const body: { url: string; events: EventKind[]; secret?: string } = {
      url: this.url.trim(), events: EVENT_KINDS.filter((kind) => this.events.has(kind)),
    }
    if (this.secret) body.secret = this.secret
    await this.run(body)
  }

  /** Removes the address and its secret; nothing more is sent. */
  async remove() { await this.run({ url: '' }) }

  private async run(body: Record<string, unknown>) {
    if (this.busy) return
    this.busy = true; this.error = null; this.changed()
    try {
      this.apply(await (await this.client()).call<EventWebhookStatus>('setEventWebhook', body))
      this.secret = ''
    } catch (error) { this.error = message(error) }
    finally { this.busy = false; this.changed() }
  }

  private apply(status: EventWebhookStatus) {
    this.status = status
    this.url = status.url ?? ''
    if (status.events.length) this.events = new Set(status.events)
  }
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}
