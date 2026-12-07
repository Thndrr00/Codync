import type { HostClient } from '../client/host-client'
import { Observable } from '../lib/observable.ts'
import {
  decodeBase64,
  encodeBase64,
  prepareAction,
  resolveAction,
  type TerminalChunk,
  type TerminalTab,
  type ToolClient,
  type WorkspaceApproval,
} from './workspace-tools'

/** The bot's terminals: several PTYs, their scrollback, search and an approved close. */
export class WorkspaceTerminalStore extends Observable {
  tabs: TerminalTab[] | null = null
  selected: string | null = null
  output = ''
  alive = false
  exit: number | null = null
  matches: { line: number; text: string }[] = []
  pending: WorkspaceApproval | null = null
  loading = false
  busy = false
  error: string | null = null
  notice: string | null = null
  private offset = 0
  private epoch = 0
  private readonly botId: string
  private readonly client: () => Promise<ToolClient>

  constructor(botId: string, client: () => Promise<HostClient>) {
    super()
    this.botId = botId
    this.client = client
  }

  private async call<T>(method: string, body: Record<string, unknown> = {}, timeout = 30_000) {
    return (await this.client()).call<T>(method, { botId: this.botId, ...body }, timeout)
  }

  async load() {
    const epoch = ++this.epoch
    this.loading = true
    this.error = null
    this.changed()
    try {
      const answer = await this.call<{ tabs: TerminalTab[] }>('terminalTabs')
      if (epoch !== this.epoch) return
      this.tabs = answer.tabs
      if (this.selected && !answer.tabs.some((tab) => tab.id === this.selected)) this.selected = null
      if (!this.selected && answer.tabs.length) await this.attach(answer.tabs[0].id)
    } catch (error) {
      if (epoch === this.epoch) this.error = message(error)
    } finally {
      if (epoch === this.epoch) {
        this.loading = false
        this.changed()
      }
    }
  }

  async open(snapshotFirst = false, cols = 100, rows = 30) {
    if (this.busy) return
    this.busy = true
    this.error = null
    this.notice = null
    this.changed()
    try {
      const opened = await this.call<{ id: string }>(
        'openTerminalTab',
        { cols, rows, snapshotBefore: snapshotFirst },
        snapshotFirst ? 120_000 : 30_000,
      )
      this.notice = snapshotFirst ? 'Snapshot saved before the terminal' : null
      this.selected = opened.id
      this.output = ''
      this.offset = 0
      this.matches = []
      await this.load()
      await this.attach(opened.id)
    } catch (error) {
      this.error = message(error)
    } finally {
      this.busy = false
      this.changed()
    }
  }

  async attach(id: string) {
    this.selected = id
    this.output = ''
    this.offset = 0
    this.matches = []
    this.alive = false
    this.exit = null
    this.error = null
    this.changed()
    try {
      const chunk = await this.call<TerminalChunk>('reconnectTerminalTab', { tabId: id })
      this.apply(chunk, true)
    } catch (error) {
      this.error = message(error)
    }
    this.changed()
  }

  /** Reads new output; called while the panel is open. */
  async poll() {
    if (!this.selected || this.loading) return
    try {
      const chunk = await this.call<TerminalChunk>('readTerminalTab', { tabId: this.selected, since: this.offset })
      this.apply(chunk, chunk.reset)
      const tab = this.tabs?.find((row) => row.id === this.selected)
      if (tab && (tab.alive !== chunk.alive || tab.exit !== chunk.exit)) await this.loadTabsOnly()
    } catch (error) {
      this.error = message(error)
    }
    this.changed()
  }

  private apply(chunk: TerminalChunk, reset: boolean) {
    const text = stripTerminal(new TextDecoder().decode(decodeBase64(chunk.data)))
    this.output = reset ? text : this.output + text
    this.offset = chunk.offset
    this.alive = chunk.alive
    this.exit = chunk.exit
    if (this.output.length > 512 * 1024) this.output = this.output.slice(-512 * 1024)
  }

  /** Replays the host's whole scrollback for the selected terminal, after a dropped stream or a restart. */
  async reconnect() {
    if (!this.selected) return
    const id = this.selected
    this.output = ''
    this.offset = 0
    this.matches = []
    this.changed()
    await this.attach(id)
    this.notice = 'Reconnected'
  }

  private async loadTabsOnly() {
    try {
      const answer = await this.call<{ tabs: TerminalTab[] }>('terminalTabs')
      this.tabs = answer.tabs
    } catch {
      // The next poll reloads; a stale alive flag never affects typing into another tab.
    }
  }

  async write(data: string) {
    if (!this.selected || !this.alive || this.busy) return
    try {
      await this.call('writeTerminalTab', { tabId: this.selected, data: encodeBase64(new TextEncoder().encode(data)) })
      await this.poll()
    } catch (error) {
      this.error = message(error)
      this.changed()
    }
  }

  async search(query: string) {
    if (!this.selected || !query.trim()) {
      this.matches = []
      this.changed()
      return
    }
    try {
      const answer = await this.call<{ matches: { line: number; text: string }[] }>('searchTerminalTab', { tabId: this.selected, query })
      this.matches = answer.matches
    } catch (error) {
      this.error = message(error)
    }
    this.changed()
  }

  async close(id: string) {
    if (this.busy) return
    this.busy = true
    this.error = null
    this.changed()
    try {
      this.pending = await prepareAction(await this.client(), this.botId, 'terminal.close', { tabId: id })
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
      await resolveAction(await this.client(), this.botId, pending.approvalId, approve)
      this.pending = null
      this.notice = approve ? 'Terminal closed' : 'Cancelled'
      if (approve && this.selected === String(pending.details.tabId ?? '')) {
        this.selected = null
        this.output = ''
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

/** Terminal colors are not rendered in this text view; keep only what a person reads. */
export function stripTerminal(text: string): string {
  return text
    .replace(/\u001b\][^\u0007]*\u0007/g, '')
    .replace(/\u001b\[[0-?]*[ -/]*[@-~]/g, '')
    .replace(/\r(?!\n)/g, '')
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}
