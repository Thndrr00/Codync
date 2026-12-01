import type { HostClient } from '../client/host-client'
import { Observable } from '../lib/observable.ts'
import {
  prepareAction,
  resolveAction,
  type HealthPanelState,
  type ToolClient,
  type WorkspaceApproval,
} from './workspace-tools'

/** CPU, memory, disk, ports and the reviewed cleanup candidates on this computer. */
export class ComputerHealthStore extends Observable {
  panel: HealthPanelState | null = null
  chosen = new Set<string>()
  pending: WorkspaceApproval | null = null
  loading = false
  busy = false
  error: string | null = null
  notice: string | null = null
  private epoch = 0
  private readonly botId: string
  private readonly client: () => Promise<ToolClient>

  constructor(botId: string, client: () => Promise<HostClient>) {
    super()
    this.botId = botId
    this.client = client
  }

  private async call<T>(method: string, body: Record<string, unknown> = {}, timeout = 60_000) {
    return (await this.client()).call<T>(method, { botId: this.botId, ...body }, timeout)
  }

  async load(clearError = false) {
    const epoch = ++this.epoch
    if (clearError) this.error = null
    this.loading = true
    this.changed()
    try {
      const panel = await this.call<HealthPanelState>('computerHealthPanel', {}, 120_000)
      if (epoch !== this.epoch) return
      this.panel = panel
      const known = new Set(panel.cleanup.candidates.map((candidate) => candidate.id))
      this.chosen = new Set([...this.chosen].filter((id) => known.has(id)))
    } catch (error) {
      if (epoch === this.epoch) this.error = message(error)
    } finally {
      if (epoch === this.epoch) {
        this.loading = false
        this.changed()
      }
    }
  }

  toggle(id: string) {
    if (this.chosen.has(id)) this.chosen.delete(id)
    else this.chosen.add(id)
    this.changed()
  }

  chooseAll() {
    if (!this.panel) return
    this.chosen = new Set(this.chosen.size === this.panel.cleanup.candidates.length ? [] : this.panel.cleanup.candidates.map((candidate) => candidate.id))
    this.changed()
  }

  async clean() {
    if (this.busy || !this.chosen.size) return
    this.busy = true
    this.error = null
    this.changed()
    try {
      this.pending = await prepareAction(await this.client(), this.botId, 'cleanup', { candidateIds: [...this.chosen] })
    } catch (error) {
      this.error = message(error)
    } finally {
      this.busy = false
      this.changed()
    }
  }

  async resolve(approve: boolean) {
    const pending = this.pending
    if (!pending || this.busy) return
    this.busy = true
    this.error = null
    this.changed()
    try {
      const result = await resolveAction(await this.client(), this.botId, pending.approvalId, approve)
      this.pending = null
      if (approve) {
        this.notice = `Freed ${byteCount(Number(result.freed ?? 0))}`
        this.chosen = new Set()
      } else {
        this.notice = 'Cancelled'
      }
      await this.load()
    } catch (error) {
      this.error = message(error)
    } finally {
      this.busy = false
      this.changed()
    }
  }

  cancelApproval() {
    void this.resolve(false)
  }
}

function byteCount(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}
