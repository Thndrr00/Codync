import { Observable } from '../lib/observable'
import { mergeRosterViews, type RosterView } from '../lib/roster-query'
import type { BotStore } from './bot-store'

interface Source { store: BotStore; views: RosterView[]; error: string | null; loaded: boolean }

/**
 * Saved roster views (`rosterViews`), one device's list copied to every computer shown. The host counts each
 * view for its own roster; this model merges the rows by id and sums their badges.
 */
export class RosterViewsModel extends Observable {
  sources: Source[] = []
  busy = false
  error: string | null = null
  #timer: ReturnType<typeof setTimeout> | null = null
  #offs: (() => void)[] = []
  #request = 0
  /** The id a failed save keeps, so retrying updates the computers it already reached instead of adding rows. */
  #pendingId = ''

  follow(stores: BotStore[]) {
    this.dispose()
    this.sources = stores.map((store) => this.sources.find((source) => source.store === store)
      ?? { store, views: [], error: null, loaded: false })
    this.#offs = stores.map((store) => store.subscribe(() => this.schedule()))
    void this.refresh()
  }

  dispose() {
    for (const off of this.#offs) off()
    this.#offs = []
    if (this.#timer) clearTimeout(this.#timer)
    this.#timer = null
  }

  /** Whether every computer has answered its first request. */
  get loaded(): boolean {
    return this.sources.every((source) => source.loaded)
  }

  /** Every view, merged by id across the computers shown, with its badge summed. */
  get views(): RosterView[] {
    return mergeRosterViews(...this.sources.map((source) => source.views))
  }

  async refresh() {
    const request = ++this.#request
    await Promise.all(this.sources.map(async (source) => {
      try {
        const answer = await (await source.store.ready()).call<{ views: RosterView[] }>('rosterViews', {})
        if (request !== this.#request) return
        source.views = answer.views
        source.error = null
        source.loaded = true
      } catch (error) {
        if (request !== this.#request) return
        source.error = error instanceof Error ? error.message : String(error)
        source.loaded = true
      }
    }))
    if (request === this.#request) this.changed()
  }

  /** Saves one view on every computer shown, so the device keeps the same list everywhere. */
  async save(view: RosterView): Promise<boolean> {
    const saved = { ...view, id: view.id || this.#pendingId || crypto.randomUUID() }
    const ok = await this.change('saveRosterView', { view: saved })
    this.#pendingId = ok ? '' : saved.id
    return ok
  }

  async remove(id: string): Promise<boolean> {
    return this.change('deleteRosterView', { id })
  }

  private async change(method: 'saveRosterView' | 'deleteRosterView', body: Record<string, unknown>): Promise<boolean> {
    if (this.busy) return false
    this.busy = true
    this.error = null
    this.changed()
    try {
      await Promise.all(this.sources.map(async (source) => {
        const answer = await (await source.store.ready()).call<{ views: RosterView[] }>(method, body)
        source.views = answer.views
        source.error = null
        source.loaded = true
      }))
      return true
    } catch (error) {
      this.error = error instanceof Error ? error.message : String(error)
      return false
    } finally {
      this.busy = false
      this.changed()
    }
  }

  /** A store's event changes its roster often; ask the hosts at most once a second. */
  private schedule() {
    if (this.#timer) return
    this.#timer = setTimeout(() => { this.#timer = null; void this.refresh() }, 1000)
  }
}
