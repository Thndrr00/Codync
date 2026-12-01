import { Observable } from '../lib/observable'
import { filterBody, noAttentionFilter, type AttentionAction, type AttentionFilter, type AttentionItem, type AttentionPage } from '../lib/attention'
import type { BotStore } from './bot-store'

/** One computer's part of the inbox. */
export interface AttentionSource { store: BotStore; page: AttentionPage | null; error: string | null }

/** One row: the item and the computer it came from. */
export interface AttentionRow { store: BotStore; item: AttentionItem }

/**
 * The unified attention inbox across every computer this app shows (`attentionInbox`). The host builds each
 * computer's list; this model only merges them, keeps the filter and runs batch actions.
 */
export class AttentionInbox extends Observable {
  sources: AttentionSource[] = []
  filter: AttentionFilter = noAttentionFilter
  busy = false
  /** What the last batch couldn't do, item by item. */
  failures: { key: string; error: string }[] = []
  #timer: ReturnType<typeof setTimeout> | null = null
  #offs: (() => void)[] = []
  #request = 0

  /** Follows `stores`: any change on a computer refreshes its list, a second later at most. */
  follow(stores: BotStore[]) {
    this.dispose()
    this.sources = stores.map((store) => this.sources.find((s) => s.store === store) ?? { store, page: null, error: null })
    this.#offs = stores.map((store) => store.subscribe(() => this.schedule()))
    void this.refresh()
  }

  dispose() {
    for (const off of this.#offs) off()
    this.#offs = []
    if (this.#timer) clearTimeout(this.#timer)
    this.#timer = null
  }

  setFilter(filter: AttentionFilter) {
    this.filter = filter
    this.changed()
    void this.refresh()
  }

  get rows(): AttentionRow[] {
    return this.sources.flatMap((source) => (source.page?.items ?? []).map((item) => ({ store: source.store, item })))
      .sort((a, b) => b.item.since - a.item.since)
  }

  /** The roster's badge: awake items on every computer, whatever the filter. */
  get total(): number {
    return this.sources.reduce((sum, source) => sum + (source.page?.total ?? 0), 0)
  }

  get snoozed(): number {
    return this.sources.reduce((sum, source) => sum + (source.page?.snoozed ?? 0), 0)
  }

  /** True until every computer answered once, so the inbox never says "nothing" before it asked. */
  get loading(): boolean {
    return this.sources.some((source) => source.page === null && !source.error)
  }

  async refresh() {
    const request = ++this.#request
    await Promise.all(this.sources.map(async (source) => {
      try {
        const page = await (await source.store.ready()).call<AttentionPage>('attentionInbox', filterBody(this.filter))
        if (request !== this.#request) return
        source.page = page
        source.error = null
      } catch (error) {
        if (request !== this.#request) return
        source.error = error instanceof Error ? error.message : String(error)
      }
    }))
    if (request === this.#request) this.changed()
  }

  /** Runs `action` on `rows`, computer by computer; what failed stays listed with its reason. */
  async act(action: AttentionAction, rows: AttentionRow[], until?: number): Promise<boolean> {
    if (this.busy || !rows.length) return false
    this.busy = true
    this.failures = []
    this.changed()
    try {
      for (const store of new Set(rows.map((row) => row.store))) {
        const keys = rows.filter((row) => row.store === store).map((row) => row.item.key)
        try {
          const { results } = await (await store.ready()).call<{ results: { key: string; ok: boolean; error?: string }[] }>(
            'attentionAction', { action, keys, ...(until ? { until } : {}) })
          this.failures.push(...results.filter((r) => !r.ok).map((r) => ({ key: r.key, error: r.error ?? 'Failed' })))
        } catch (error) {
          const message = error instanceof Error ? error.message : String(error)
          this.failures.push(...keys.map((key) => ({ key, error: message })))
        }
      }
      return this.failures.length === 0
    } finally {
      this.busy = false
      this.changed()
      void this.refresh()
    }
  }

  private schedule() {
    if (this.#timer) return
    this.#timer = setTimeout(() => { this.#timer = null; void this.refresh() }, 1000)
  }
}
