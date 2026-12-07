import type { HostClient } from '../client/host-client'
import { Observable } from '../lib/observable.ts'
import {
  prepareAction,
  resolveAction,
  type GitCommit,
  type GitPanelState,
  type ToolClient,
  type WorkspaceApproval,
} from './workspace-tools'

/** The bot workspace's git panel: read status/diff/log, then approve commit, branch, push or PR. */
export class WorkspaceGitStore extends Observable {
  panel: GitPanelState | null = null
  diff: { path: string | null; staged: boolean; text: string; truncated: boolean } | null = null
  log: GitCommit[] | null = null
  pending: WorkspaceApproval | null = null
  /** Set when a reviewed pull request would fail because the branch is not on origin yet. */
  needsPush = false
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
      const [panel, log] = await Promise.all([
        this.call<GitPanelState>('gitPanel'),
        this.call<{ commits: GitCommit[] }>('gitLog', { limit: 30 }).catch(() => ({ commits: [] })),
      ])
      if (epoch !== this.epoch) return
      this.panel = panel
      this.log = log.commits
      if (!panel.repository) {
        this.diff = null
        this.log = null
      }
    } catch (error) {
      if (epoch === this.epoch) this.error = message(error)
    } finally {
      if (epoch === this.epoch) {
        this.loading = false
        this.changed()
      }
    }
  }

  async showDiff(path: string | null, staged = false) {
    this.diff = { path, staged, text: '', truncated: false }
    this.error = null
    this.changed()
    try {
      const result = await this.call<{ diff: string; truncated: boolean }>('gitDiff', { ...(path ? { path } : {}), staged })
      this.diff = { path, staged, text: result.diff, truncated: result.truncated }
    } catch (error) {
      this.diff = null
      this.error = message(error)
    }
    this.changed()
  }

  async commit(message: string, all: boolean, paths: string[] = []) {
    await this.prepare('git.commit', { message, all, paths })
  }

  async createBranch(name: string) {
    await this.prepare('git.branch', { name })
  }

  async checkout(name: string) {
    await this.prepare('git.checkout', { name })
  }

  async push() {
    await this.prepare('git.push', {})
  }

  async pullRequest(title: string, body: string, base: string) {
    await this.prepare('git.pullRequest', { title, body, base })
    this.needsPush = this.pending?.details.pushed === false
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
      this.needsPush = false
      this.notice = approve ? doneNote(pending.kind, result) : 'Cancelled'
      this.diff = null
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

function doneNote(kind: string, result: Record<string, unknown>): string {
  switch (kind) {
    case 'git.commit': return `Committed: ${String(result.message ?? '')}`
    case 'git.branch': return `On ${String(result.branch ?? 'the new branch')}`
    case 'git.checkout': return `On ${String(result.branch ?? 'the branch')}`
    case 'git.push': return `Pushed ${String(result.branch ?? 'the branch')}`
    case 'git.pullRequest': return result.url ? `Pull request opened: ${String(result.url)}` : 'Pull request opened'
    default: return 'Done'
  }
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}
