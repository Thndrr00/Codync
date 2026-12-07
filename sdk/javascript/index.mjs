import { EventSource } from 'eventsource'
import { createHmac, timingSafeEqual } from 'node:crypto'

export class HostError extends Error {
  constructor(status, message) { super(message); this.name = 'HostError'; this.status = status }
}

/** The event kinds an event webhook can subscribe to. */
export const eventKinds = Object.freeze(['bot', 'entry', 'artifact', 'routine', 'approval', 'report'])

/** The host token is a local owner credential. Never put it in a remote URL or a browser bundle. */
export class HostClient {
  #base
  #token
  #fetch
  constructor({ token, baseUrl = 'http://127.0.0.1:19222', fetch: fetcher = globalThis.fetch }) {
    const url = new URL(baseUrl)
    if (!['127.0.0.1', '[::1]'].includes(url.hostname) || !['http:', 'https:'].includes(url.protocol)
      || url.username || url.password || url.search || url.hash || url.pathname !== '/') {
      throw new TypeError('Use a loopback host origin without credentials, path or query')
    }
    if (typeof token !== 'string' || !token.trim() || /[\r\n]/.test(token)) throw new TypeError('A host token is required')
    this.#base = url.origin; this.#token = token; this.#fetch = fetcher
  }
  async call(method, body = {}, { signal } = {}) {
    if (!/^[a-zA-Z][a-zA-Z0-9]*$/.test(method)) throw new TypeError('Invalid host method name')
    return this.#json(`/api/${method}`, { method: 'POST', body: JSON.stringify(body), signal })
  }
  async openapi({ signal } = {}) { return this.#json('/api/openapi.json', { signal }) }
  /** Conversation search: user messages, final replies, call transcripts, summaries and notes. */
  async search(query, { botIds, scope = 'all', beforeSeq, limit = 30, signal } = {}) {
    if (!Array.isArray(botIds) || botIds.length === 0) throw new TypeError('botIds must be a non-empty array')
    return this.call('searchMessages', { query, botIds, scope, ...(beforeSeq === undefined ? {} : { beforeSeq }), limit }, { signal })
  }
  async callEntries(botId, callId, { signal } = {}) {
    return this.call('callEntries', { botId, callId }, { signal })
  }
  /** The user's own notes on a call; an empty string removes them. */
  async setCallNotes(botId, entryId, notes, { signal } = {}) {
    return this.call('setCallNotes', { botId, entryId, notes }, { signal })
  }
  async problemReports({ signal } = {}) { return this.call('problemReports', {}, { signal }) }
  async problemReportPreview(body, { signal } = {}) { return this.call('problemReportPreview', body, { signal }) }
  /** Sends only with `consent: true`; the host refuses anything else. */
  async submitProblemReport(body, { signal } = {}) { return this.call('submitProblemReport', body, { signal }) }
  /** Tries a failed report again now, with the content the person previewed. */
  async retryProblemReport(id, { signal } = {}) { return this.call('retryProblemReport', { id }, { signal }) }
  /** Every event webhook this computer has, the kinds it offers, and the first one flat. */
  async eventWebhooks({ signal } = {}) { return this.call('eventWebhooks', {}, { signal }) }
  /** Saves a webhook: edits `id`, adds one with `create`, and removes it when `url` is empty. */
  async setEventWebhook(body, { signal } = {}) { return this.call('setEventWebhook', body, { signal }) }
  async deleteEventWebhook(id, { signal } = {}) { return this.call('deleteEventWebhook', { id }, { signal }) }
  async #json(path, init) {
    const response = await this.#fetch(new URL(path, this.#base), {
      ...init, redirect: 'error', headers: { Authorization: `Bearer ${this.#token}`, 'Content-Type': 'application/json' },
    })
    let value
    try { value = await response.json() } catch { throw new HostError(response.status, 'The host returned invalid JSON') }
    if (!response.ok) throw new HostError(response.status, typeof value?.error === 'string' ? value.error : 'The host refused the request')
    return value
  }
  /** Delivers catch-up followed by live events. Handler must apply events synchronously. */
  subscribe(onEvent, { since = 0, types, onError = () => {}, signal } = {}) {
    if (!Number.isSafeInteger(since) || since < 0) throw new TypeError('since must be a nonnegative safe integer')
    if (types !== undefined && (!Array.isArray(types) || types.some((type) => typeof type !== 'string'))) {
      throw new TypeError('types must be an array of event names')
    }
    const wanted = types === undefined ? null : new Set(types)
    let rev = since, stopped = false, source, timer
    const close = () => { stopped = true; source?.close(); clearTimeout(timer); signal?.removeEventListener('abort', close) }
    const connect = () => {
      if (stopped) return
      source = new EventSource(new URL('/events', this.#base), {
        fetch: (input, init) => {
          const url = new URL(input)
          // The server uses ?since, not Last-Event-ID. Hello.rev is a watermark, not an applied event.
          url.searchParams.set('since', String(rev))
          return this.#fetch(url, { ...init, redirect: 'error', headers: { ...init?.headers, Authorization: `Bearer ${this.#token}` } })
        },
      })
      source.addEventListener('message', (message) => {
        try {
          const event = JSON.parse(message.data)
          if (typeof event?.type !== 'string') throw new Error('The host sent an invalid event')
          if (!wanted || event.type === 'resync' || wanted.has(event.type)) onEvent(event)
          if (event.type === 'resync') {
            source.close(); timer = setTimeout(connect, 1000)
          } else if (event.type !== 'hello' && Number.isSafeInteger(event.rev)) {
            // A filtered-out event was still seen, so a reconnect must not ask for it again.
            rev = Math.max(rev, event.rev)
          }
        } catch (error) { close(); onError(error) }
      })
      source.addEventListener('error', (event) => {
        if ([401, 403, 404].includes(event.code)) close()
        onError(new HostError(event.code ?? 0, 'The event stream disconnected'))
      })
    }
    if (signal?.aborted) close()
    else { signal?.addEventListener('abort', close, { once: true }); connect() }
    return { close, get revision() { return rev } }
  }
}

/** Verify the exact raw bytes before parsing. Store event IDs to reject duplicate deliveries. */
export function verifyEventWebhook(body, signature, secret, { now = Date.now(), toleranceMs = 300_000 } = {}) {
  if (typeof secret !== 'string' || Buffer.byteLength(secret) < 32) throw new TypeError('A signing secret is required')
  if (typeof signature !== 'string' || !/^sha256=[a-f0-9]{64}$/.test(signature)) throw new Error('Invalid webhook signature')
  const bytes = typeof body === 'string' ? Buffer.from(body) : Buffer.from(body)
  if (bytes.length > 8192) throw new Error('Webhook body is too large')
  const expected = createHmac('sha256', secret).update(bytes).digest()
  if (!timingSafeEqual(expected, Buffer.from(signature.slice(7), 'hex'))) throw new Error('Invalid webhook signature')
  const value = JSON.parse(bytes.toString('utf8'))
  if (value.version !== 1 || !eventKinds.includes(value.event)
    || typeof value.id !== 'string' || typeof value.entityId !== 'string'
    || !Number.isSafeInteger(value.rev) || !Number.isSafeInteger(value.at)
    || Math.abs(now - value.at) > toleranceMs) throw new Error('Invalid or expired webhook event')
  return value
}
