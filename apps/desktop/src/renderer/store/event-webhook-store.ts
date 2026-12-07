import { Observable } from '../lib/observable.ts'
import type { HostClient } from '../client/host-client'

export type EventKind = 'bot' | 'entry' | 'artifact' | 'routine' | 'approval' | 'report'
export const EVENT_KINDS: readonly EventKind[] = ['bot', 'entry', 'artifact', 'routine', 'approval', 'report']

export interface EventDelivery {
  id: string
  at: number
  event: EventKind
  rev: number
  attempts: number
  state: 'delivered' | 'failed'
  httpStatus: number | null
}

export interface EventWebhook {
  id: string
  url: string
  events: EventKind[]
  secret: boolean
  lastDelivery: EventDelivery | null
}

export interface EventWebhookList {
  subscriptions: EventWebhook[]
  kinds: EventKind[]
  /** The first subscription, flat: what an app that knew only one webhook reads. */
  url: string | null
  events: EventKind[]
  secret: boolean
  lastDelivery: EventDelivery | null
}

/**
 * The computer's event webhooks: one address and set of kinds per subscription, and each one's last
 * delivery. The host keeps every signing secret in its vault and never returns it.
 */
export class EventWebhookStore extends Observable {
  subscriptions: EventWebhook[] = []
  /** Every kind the host offers; falls back to the built-in list on an older host. */
  kinds: EventKind[] = [...EVENT_KINDS]
  url = ''
  events = new Set<EventKind>(['entry'])
  secret = ''
  /** The subscription being edited; null while adding a new one. */
  editing: string | null = null
  /** True while the form is for a subscription not saved yet, so a reload keeps what was typed. */
  creating = false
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

  /** Starts a new subscription with the fields cleared. */
  add() {
    this.editing = null
    this.creating = true
    this.url = ''
    this.secret = ''
    this.events = new Set(['entry'])
    this.error = null
    this.changed()
  }

  /** Loads one saved subscription into the form. */
  edit(subscription: EventWebhook) {
    this.editing = subscription.id
    this.creating = false
    this.url = subscription.url
    this.secret = ''
    this.events = new Set(subscription.events)
    this.error = null
    this.changed()
  }

  /** Cancels the edit: the form shows the first subscription, or nothing to save. */
  cancel() {
    this.editing = null
    this.creating = false
    this.fill(this.subscriptions[0])
    this.error = null
    this.changed()
  }

  /** A secret is needed for a new one; an existing one is kept when the field is left empty. */
  get canSave(): boolean {
    const saved = this.editing ? this.subscriptions.some((s) => s.id === this.editing) : false
    return !this.busy && this.url.trim() !== '' && this.events.size > 0
      && (this.secret !== '' || saved)
  }

  async load() {
    this.loading = true; this.error = null; this.changed()
    try {
      const answer = await (await this.client()).call<EventWebhookList>('eventWebhooks', {})
      this.apply(answer)
      if (this.editing && !this.subscriptions.some((s) => s.id === this.editing)) this.cancel()
    } catch (error) { this.error = message(error) }
    finally { this.loading = false; this.changed() }
  }

  async save() {
    if (!this.canSave) return
    const body: { id?: string; create?: boolean; url: string; events: EventKind[]; secret?: string } = {
      url: this.url.trim(), events: this.kinds.filter((kind) => this.events.has(kind)),
    }
    if (this.editing) body.id = this.editing
    else body.create = true    if (this.secret) body.secret = this.secret
    await this.run(() => (this.client().then((c) => c.call<EventWebhookList>('setEventWebhook', body))))
  }

  /** Removes one subscription and its secret; nothing more is sent to it. */
  async remove(id: string) { await this.run(() => this.client().then((c) => c.call<EventWebhookList>('deleteEventWebhook', { id }))) }

  private async run(request: () => Promise<EventWebhookList>) {
    if (this.busy) return
    const edited = this.editing
    this.busy = true; this.error = null; this.changed()
    try {
      this.apply(await request())
      this.secret = ''
      this.creating = false
      // An edited webhook stays on screen; a new one falls back to the first saved.
      this.editing = edited && this.subscriptions.some((s) => s.id === edited) ? edited : null
      if (edited && this.editing) this.fill(this.subscriptions.find((s) => s.id === edited))
      else this.fill(this.subscriptions[0])
    } catch (error) { this.error = message(error) }
    finally { this.busy = false; this.changed() }
  }

  private apply(answer: EventWebhookList) {
    this.subscriptions = answer.subscriptions ?? []
    if (answer.kinds?.length) this.kinds = answer.kinds
    // Keep a new form's typed address while the list reloads.
    if (this.editing === null && !this.creating) this.fill(this.subscriptions[0])
  }

  /** Shows one subscription in the form; an absent one clears the address and kinds. */
  private fill(subscription: EventWebhook | undefined) {
    this.url = subscription?.url ?? ''
    this.events = new Set(subscription?.events.length ? subscription.events : ['entry'])
  }
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}
