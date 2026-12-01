import type { OfflineKind, OfflineOperation } from '@shared/sync'

/** The most operations kept on a device; a long offline session still leaves room. */
const LIMIT = 100

/**
 * Operations written while the computer was unreachable, in the order the user made
 * them. Persisted beside the drafts so a relaunch doesn't lose a message. The queue
 * only describes work; the host decides what was already applied.
 */
export class OfflineQueue {
  private items: OfflineOperation[] = []
  private listeners = new Set<() => void>()
  private retired = false

  constructor(
    private readonly storage: Pick<Storage, 'getItem' | 'setItem'>,
    private readonly key: string,
    private readonly onSaveError?: () => void,
  ) {
    try {
      const saved: unknown = JSON.parse(storage.getItem(key) ?? 'null')
      if (Array.isArray(saved)) {
        this.items = saved.filter(
          (item): item is OfflineOperation =>
            !!item && typeof item.id === 'string' && typeof item.kind === 'string' && typeof item.botId === 'string',
        )
      }
    } catch {
      /* A damaged queue must not stop the app. */
    }
  }

  subscribe = (listener: () => void) => {
    this.listeners.add(listener)
    return () => {
      this.listeners.delete(listener)
    }
  }

  get all(): OfflineOperation[] {
    return this.items
  }

  get size() {
    return this.items.length
  }

  find(id: string) {
    return this.items.find((item) => item.id === id) ?? null
  }

  add(item: Omit<OfflineOperation, 'createdAt' | 'status'> & { createdAt?: number }) {
    if (this.retired) return null
    const existing = this.items.find((saved) => saved.id === item.id)
    if (existing) return existing
    const operation: OfflineOperation = { ...item, createdAt: item.createdAt ?? Date.now(), status: 'queued' }
    this.items = [...this.items, operation].slice(-LIMIT)
    this.save()
    return operation
  }

  update(id: string, change: Partial<OfflineOperation>) {
    if (this.retired) return
    this.items = this.items.map((item) => (item.id === id ? { ...item, ...change } : item))
    this.save()
  }

  /** Adds an operation, or replaces the one with its id with the newest edit. */
  put(item: Omit<OfflineOperation, 'createdAt' | 'status'> & { createdAt?: number }) {
    if (this.retired) return null
    const existing = this.find(item.id)
    if (existing) {
      this.update(item.id, { ...item, status: 'queued' })
      return this.find(item.id)
    }
    return this.add(item)
  }

  remove(ids: string[]) {
    if (this.retired) return
    const gone = new Set(ids)
    this.items = this.items.filter((item) => !gone.has(item.id))
    this.save()
  }

  clear() {
    if (this.retired) return
    this.items = []
    this.save()
  }

  /** Called while shutting a store down: no further writes reach the device. */
  retire() {
    this.retired = true
  }

  private save() {
    try {
      this.storage.setItem(this.key, JSON.stringify(this.items))
    } catch {
      this.onSaveError?.()
    }
    for (const listener of this.listeners) listener()
  }
}

/** The operation id for a message/approval/routine replay: stable across relaunches. */
export function offlineId(kind: OfflineKind, nonce: string) {
  return `${kind}:${nonce}`
}
