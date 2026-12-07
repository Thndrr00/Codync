import { pickedFilesError } from '@shared/files'
import type { PickedFiles } from '@shared/ipc'
import type { SharedFile } from '@shared/models'
import type { HostClient } from '../client/host-client'
import { Observable } from '../lib/observable.ts'
import {
  byteCount,
  decodeBase64,
  encodeBase64,
  prepareAction,
  resolveAction,
  workspacePath,
  type ToolClient,
  type WorkspaceApproval,
  type WorkspaceEntry,
  type WorkspaceHistoryEvent,
  type WorkspaceInfo,
  type WorkspacePreview,
} from './workspace-tools'

const CHUNK = 384 * 1024

export type UploadState = {
  name: string
  received: number
  total: number
  state: 'uploading' | 'done' | 'failed'
  message?: string
}

/** What a retry needs: the file's bytes are already in memory, so resuming never re-reads the disk. */
interface UploadJob {
  name: string
  /** The workspace-relative target, fixed when the upload started, so a retry never lands elsewhere. */
  path: string
  data: Uint8Array
  id: string
  offset: number
}

/** One bot's workspace: browse, preview, upload, download, and the approved rename/delete plans. */
export class WorkspaceFilesStore extends Observable {
  rows: WorkspaceEntry[] | null = null
  path = ''
  truncated = false
  preview: WorkspacePreview | null = null
  info: WorkspaceInfo | null = null
  image: string | null = null
  history: WorkspaceHistoryEvent[] | null = null
  historyPath: string | null = null
  historyNext: number | null = null
  historyTotal = 0
  upload: UploadState | null = null
  pending: WorkspaceApproval | null = null
  loading = false
  busy = false
  error: string | null = null
  notice: string | null = null
  private epoch = 0
  private job: UploadJob | null = null
  private readonly botId: string
  private readonly client: () => Promise<ToolClient>

  constructor(botId: string, client: () => Promise<HostClient>) {
    super()
    this.botId = botId
    this.client = client
  }

  private async call<T>(method: string, body: Record<string, unknown> = {}, timeout = 30_000) {
    const value = await (await this.client()).call<T>(method, { botId: this.botId, ...body }, timeout)
    return value
  }

  async load(path = this.path) {
    const epoch = ++this.epoch
    this.loading = true
    this.error = null
    this.changed()
    try {
      const page = await this.call<{ items: WorkspaceEntry[]; truncated: boolean }>('listComputerFiles', { path })
      if (epoch !== this.epoch) return
      this.rows = page.items
      this.truncated = page.truncated
      this.path = path
      this.preview = null
      this.info = null
      this.image = null
      this.history = null
      this.historyPath = null
      this.historyNext = null
      this.historyTotal = 0
    } catch (error) {
      if (epoch === this.epoch) this.error = message(error)
    } finally {
      if (epoch === this.epoch) {
        this.loading = false
        this.changed()
      }
    }
  }

  up() {
    const parts = this.path.split('/').filter(Boolean)
    void this.load(parts.slice(0, -1).join('/'))
  }

  closePreview() {
    this.info = null
    this.preview = null
    this.image = null
    this.history = null
    this.historyPath = null
    this.historyNext = null
    this.historyTotal = 0
    this.changed()
  }

  async open(entry: WorkspaceEntry) {
    if (entry.directory) {
      await this.load(workspacePath(this.path, entry.name))
      return
    }
    const path = workspacePath(this.path, entry.name)
    const epoch = ++this.epoch
    this.loading = true
    this.error = null
    this.preview = null
    this.image = null
    this.changed()
    try {
      const [info, preview] = await Promise.all([
        this.call<WorkspaceInfo>('workspaceFileInfo', { path }),
        this.call<WorkspacePreview>('previewWorkspaceFile', { path }),
      ])
      if (epoch !== this.epoch) return
      this.info = info
      this.preview = preview
      this.historyPath = path
      this.history = null
      this.historyNext = null
      this.historyTotal = 0
      if (info.image && info.size <= 20 * 1024 * 1024) this.image = await this.imageData(path, info)
    } catch (error) {
      if (epoch === this.epoch) this.error = message(error)
    } finally {
      if (epoch === this.epoch) {
        this.loading = false
        this.changed()
      }
    }
  }

  private async imageData(path: string, info: WorkspaceInfo) {
    const bytes = new Uint8Array(info.size)
    let offset = 0
    while (offset < info.size) {
      const chunk = await this.call<{ data: string; size: number }>('downloadWorkspaceFile', { path, offset })
      const part = decodeBase64(chunk.data)
      if (part.length === 0) break
      bytes.set(part, offset)
      offset += part.length
    }
    return `data:${info.mime ?? 'application/octet-stream'};base64,${encodeBase64(bytes)}`
  }

  async download(path: string) {
    if (this.busy) return
    this.busy = true
    this.error = null
    this.notice = null
    this.changed()
    let handle: string | null = null
    try {
      const info = await this.call<WorkspaceInfo>('workspaceFileInfo', { path })
      const meta: SharedFile = { id: `workspace-${info.sha256}`, name: info.name, size: info.size, sha256: info.sha256 }
      handle = await window.codync.files.begin(meta)
      if (!handle) return
      let offset = 0
      while (offset < info.size) {
        const chunk = await this.call<{ data: string }>('downloadWorkspaceFile', { path, offset })
        const bytes = decodeBase64(chunk.data)
        if (bytes.length === 0) throw new Error('The download was truncated')
        await window.codync.files.write(handle, offset, bytes)
        offset += bytes.length
      }
      await window.codync.files.finish(handle)
      this.notice = `${info.name} saved (${byteCount(info.size)})`
    } catch (error) {
      if (handle) await window.codync.files.cancel(handle).catch(console.error)
      this.error = message(error)
    } finally {
      this.busy = false
      this.changed()
    }
  }

  async pickAndUpload() {
    if (this.upload?.state === 'uploading' || this.busy) return
    let picked: PickedFiles
    try {
      picked = await window.codync.app.pickFiles()
    } catch (error) {
      this.error = message(error)
      this.changed()
      return
    }
    if (!picked.files.length) {
      this.error = pickedFilesError(picked.rejected)
      this.changed()
      return
    }
    await this.uploadFiles(picked.files)
    const problem = pickedFilesError(picked.rejected)
    if (problem) {
      this.error = problem
      this.changed()
    }
  }

  async uploadFiles(files: { name: string; data: Uint8Array }[]) {
    if (this.busy) return
    this.busy = true
    this.error = null
    this.notice = null
    try {
      for (const file of files) {
        const job: UploadJob = {
          name: file.name,
          path: workspacePath(this.path, file.name),
          data: file.data,
          id: uuid(),
          offset: 0,
        }
        this.job = job
        try {
          await this.send(job)
          this.upload = { name: file.name, received: file.data.length, total: file.data.length, state: 'done' }
          this.job = null
        } catch (error) {
          this.upload = { name: file.name, received: job.offset, total: file.data.length, state: 'failed', message: message(error) }
          throw error
        }
      }
      await this.load(this.path)
    } catch (error) {
      this.error = message(error)
    } finally {
      this.busy = false
      this.changed()
    }
  }

  /** Retries the failed upload from the byte the host already holds, or starts a fresh file. */
  async retryUpload() {
    const job = this.job
    const upload = this.upload
    if (!job || upload?.state !== 'failed' || this.busy) return
    this.busy = true
    this.error = null
    this.upload = { name: job.name, received: job.offset, total: job.data.length, state: 'uploading' }
    this.changed()
    try {
      await this.send(job)
      this.upload = { name: job.name, received: job.data.length, total: job.data.length, state: 'done' }
      this.job = null
      await this.load(this.path)
    } catch (error) {
      this.upload = { name: job.name, received: job.offset, total: job.data.length, state: 'failed', message: message(error) }
      this.error = message(error)
    } finally {
      this.busy = false
      this.changed()
    }
  }

  cancelUpload() {
    this.job = null
    if (this.upload && this.upload.state !== 'done') this.upload = null
    this.changed()
  }

  /** Sends the job's remaining chunks. A lost chunk or a restart of the host is resumed, not restarted. */
  private async send(job: UploadJob) {
    const path = job.path
    // Where the host already stands for this upload id (a previous attempt may have reached it).
    const asked = await this.call<{ resume?: number | null }>('uploadWorkspaceFile', {
      path,
      uploadId: job.id,
      offset: 0,
      data: '',
      done: false,
    })
    if (typeof asked.resume === 'number' && asked.resume > job.offset) job.offset = asked.resume
    job.offset = Math.min(job.offset, job.data.length)
    while (job.offset < job.data.length) {
      const part = job.data.subarray(job.offset, job.offset + CHUNK)
      const done = job.offset + part.length >= job.data.length
      try {
        await this.call('uploadWorkspaceFile', {
          path,
          uploadId: job.id,
          offset: job.offset,
          data: encodeBase64(part),
          done,
        }, 60_000)
      } catch (error) {
        // Another client, or a restarted host, may hold more than this client thought.
        const again = await this.call<{ resume?: number | null }>('uploadWorkspaceFile', {
          path,
          uploadId: job.id,
          offset: 0,
          data: '',
          done: false,
        })
        if (typeof again.resume !== 'number' || again.resume === job.offset) throw error
        job.offset = again.resume
        continue
      }
      job.offset += part.length
      this.upload = { name: job.name, received: job.offset, total: job.data.length, state: 'uploading' }
      this.changed()
    }
    if (job.data.length === 0) {
      await this.call('uploadWorkspaceFile', { path, uploadId: job.id, offset: 0, data: '', done: true }, 60_000)
    }
    if (this.job === job) this.job = null
  }

  async rename(path: string, name: string) {
    await this.prepare('file.rename', { path, name })
  }

  async remove(path: string) {
    await this.prepare('file.delete', { path })
  }

  async prepare(action: string, fields: Record<string, unknown>) {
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
      this.notice = approve ? addedNote(pending.kind, result) : 'Cancelled'
      await this.load(this.path)
      if (this.historyPath) await this.loadHistory(this.historyPath)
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

  async loadHistory(path: string) {
    this.history = null
    this.historyNext = null
    this.historyTotal = 0
    await this.loadHistoryPage(path, 0)
  }

  /** Older changes append to the list already on screen; `historyNext` is what the host returned. */
  async loadOlderHistory() {
    const path = this.historyPath
    const next = this.historyNext
    if (!path || next === null) return
    await this.loadHistoryPage(path, next)
  }

  private async loadHistoryPage(path: string, before: number) {
    try {
      const answer = await this.call<{
        events: WorkspaceHistoryEvent[]
        total?: number
        next?: number | null
      }>('workspaceFileHistory', { path, before, limit: 50 })
      this.history = before === 0 ? answer.events : [...(this.history ?? []), ...answer.events]
      this.historyPath = path
      this.historyNext = answer.next ?? null
      this.historyTotal = answer.total ?? this.history.length
    } catch (error) {
      this.error = message(error)
    }
    this.changed()
  }
}

function addedNote(kind: string, result: Record<string, unknown>): string {
  if (kind === 'file.delete') return 'File deleted'
  if (kind === 'file.rename') return `Renamed to ${String(result.path ?? '')}`
  return 'Done'
}

/** An upload id inside the host's plain-id policy (letters, digits, - and _). */
function uuid(): string {
  return crypto.randomUUID().replaceAll('-', '')
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}
