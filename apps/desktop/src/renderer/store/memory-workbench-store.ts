import type { HostClient } from '../client/host-client'
import { Observable } from '../lib/observable'
import type { MemoryAction, MemoryWorkbench } from '../../shared/memory-workbench'

export class MemoryWorkbenchStore extends Observable {
  view: MemoryWorkbench | null = null
  error: string | null = null
  busy = false
  private request = 0
  constructor(private botId: string, private client: () => Promise<HostClient>) { super() }

  async load() {
    const request = ++this.request
    try {
      const view = await (await this.client()).call<MemoryWorkbench>('memoryWorkbench', { botId: this.botId })
      if (request === this.request) { this.view = view; this.error = null }
    } catch (error) { if (request === this.request) this.error = String(error) }
    this.changed()
  }

  async act(action: MemoryAction, args: Record<string, string>, confirmed: boolean): Promise<boolean> {
    if (this.busy) return false
    this.busy = true
    const request = ++this.request
    this.error = null
    this.changed()
    try {
      const view = await (await this.client()).call<MemoryWorkbench>('memoryWorkbenchAction', { botId: this.botId, action: action.id, args, confirmed })
      if (request === this.request) this.view = view
      return true
    } catch (error) { this.error = String(error); return false }
    finally { this.busy = false; this.changed() }
  }
}
