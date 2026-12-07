import type { HostClient } from '../client/host-client'
import { Observable } from '../lib/observable.ts'
import {
  prepareAction,
  resolveAction,
  type SnapshotRetention,
  type ToolClient,
  type WorkspaceApproval,
  type WorkspaceDiff,
  type WorkspaceSnapshot,
} from './workspace-tools'

/** Snapshots of one bot's workspace: create, compare, and restore the files a person picks. */
export class WorkspaceSnapshotsStore extends Observable {
  snapshots: WorkspaceSnapshot[] | null = null
  retention: SnapshotRetention | null = null
  selected: string | null = null
  diff: WorkspaceDiff | null = null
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

  async load() {
    const epoch = ++this.epoch
    this.loading = true
    this.error = null
    this.changed()
    try {
      const answer = await this.call<{ snapshots: WorkspaceSnapshot[]; retention?: SnapshotRetention }>('workspaceSnapshots')
      if (epoch !== this.epoch) return
      this.snapshots = answer.snapshots
      if (answer.retention) this.retention = answer.retention
      if (this.selected && !answer.snapshots.some((snapshot) => snapshot.id === this.selected)) this.selected = null
    } catch (error) {
      if (epoch === this.epoch) this.error = message(error)
    } finally {
      if (epoch === this.epoch) {
        this.loading = false
        this.changed()
      }
    }
  }

  /** Saves the retention policy; the host prunes at once and answers the new list. */
  async saveRetention(keep: number, days: number | null) {
    if (this.busy) return
    this.busy = true
    this.error = null
    this.notice = null
    this.changed()
    try {
      const answer = await this.call<{ snapshots: WorkspaceSnapshot[]; retention?: SnapshotRetention }>(
        'setSnapshotRetention',
        { keep, days },
        120_000,
      )
      this.snapshots = answer.snapshots
      if (answer.retention) this.retention = answer.retention
      this.selected = null
      this.diff = null
      this.notice = `Retention: keep the newest ${keep}${days ? `, and nothing older than ${days} days` : ''}`
    } catch (error) {
      this.error = message(error)
    } finally {
      this.busy = false
      this.changed()
    }
  }

  /** Prepares the reviewed cleanup of every archive outside the current policy. */
  async cleanUp() {
    await this.prepare('snapshot.cleanup', {})
  }

  async create(label: string) {
    if (this.busy) return
    this.busy = true
    this.error = null
    this.notice = null
    this.changed()
    try {
      const created = await this.call<{ id: string; files: number }>('createWorkspaceSnapshot', { label }, 120_000)
      this.notice = `Snapshot saved (${created.files} file(s))`
      await this.load()
      this.selected = created.id
      await this.compare(created.id)
    } catch (error) {
      this.error = message(error)
    } finally {
      this.busy = false
      this.changed()
    }
  }

  async compare(id: string) {
    this.selected = id
    this.diff = null
    this.error = null
    this.changed()
    try {
      this.diff = await this.call<WorkspaceDiff>('workspaceSnapshotDiff', { snapshotId: id }, 120_000)
    } catch (error) {
      this.error = message(error)
    }
    this.changed()
  }

  async restore(paths: string[]) {
    if (!this.selected) return
    await this.prepare('snapshot.restore', { snapshotId: this.selected, paths })
  }

  async remove(id: string) {
    await this.prepare('snapshot.delete', { snapshotId: id })
  }

  private async prepare(action: string, fields: Record<string, unknown>) {
    if (this.busy) return
    this.busy = true
    this.error = null
    this.changed()
    try {
      this.pending = await prepareAction(await this.client(), this.botId, action, fields)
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
      if (approve && pending.kind === 'snapshot.restore') {
        this.notice = `Restored ${Array.isArray(result.restored) ? result.restored.length : 0} file(s); a safety snapshot was kept`
      } else if (approve && pending.kind === 'snapshot.cleanup') {
        this.notice = `Deleted ${Array.isArray(result.deleted) ? result.deleted.length : 0} snapshot(s)`
        this.selected = null
        this.diff = null
      } else if (approve) {
        this.notice = 'Snapshot deleted'
        if (this.selected === String(pending.details.snapshotId ?? '')) this.selected = null
        this.diff = null
      } else {
        this.notice = 'Cancelled'
      }
      await this.load()
      if (this.selected) await this.compare(this.selected)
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

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}
