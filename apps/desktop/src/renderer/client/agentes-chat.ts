//! Behaviors brought from agentes.chat: the host owns them, the app just calls and renders.
//! Kept in one small file so the client never reimplements host logic.

import type { HostClient } from './host-client'

export interface PresenceStatus {
  text: string
  until: number | null
}

export interface SetupStep {
  id: string
  done: boolean
  label: string
}

export interface SetupChecklist {
  steps: SetupStep[]
  done: number
  total: number
  complete: boolean
}

export interface StretchCard {
  type: 'stretch_paused'
  agent: string
  reason: string
  action: 'continuar'
  bodyCode: string
}

export interface ApprovalRequest {
  type: 'approval_request'
  requestId: string
  agent: string
  reason: string
  options: { id: string; label: string; kind: string }[]
  status: 'pending' | 'decided'
  selected?: string
}

export interface VaultEntry {
  name: string
  source: string
  masked: string
}

export interface QualityFlag {
  measure: string
  now: number
  usual: number
  fix: string
}

export interface FrameState {
  running: boolean
  still: boolean
  tick: { work: boolean; idle: boolean }
}

/** Typed calls to the host methods; every list is what the host answered, never a local copy. */
export function agentesChat(host: HostClient) {
  return {
    async presence(botId: string) {
      return host.call<{ status: PresenceStatus | null }>('botPresence', { botId })
    },
    setPresence(botId: string, status: string, until?: number) {
      return host.call<{ status: PresenceStatus | null }>('botPresence', { botId, status, until })
    },
    async setup(botId: string) {
      return host.call<SetupChecklist>('botSetup', { botId })
    },
    async stretchCard(agent: string, reason: string) {
      return host.call<StretchCard>('stretchCard', { agent, reason })
    },
    async approvalCard(agent: string, reason: string, requestId: string) {
      return host.call<ApprovalRequest>('agentApproval', { agent, reason, requestId })
    },
    async decideApproval(card: ApprovalRequest, option: string) {
      return host.call<ApprovalRequest>('agentApproval', { op: 'decide', card, option })
    },
    async vaultMask(name: string, secret: string, source = 'keychain') {
      return host.call<VaultEntry>('vaultMask', { name, secret, source })
    },
    async agentQuality(weeks: unknown[]) {
      return host.call<{ flag: QualityFlag | null; week?: number }>('agentQuality', { weeks })
    },
    async agentProxy(address: string | null, tested: boolean, text: string) {
      return host.call<{ useProxy: boolean; sealed: string | null; text: string }>(
        'agentProxy',
        { address, tested, text },
      )
    },
    async mcpTool(enabled: boolean, hidden: boolean, approved: boolean, vaultKey?: string) {
      return host.call<{ allowed: boolean; reason: string; vaultKey: string | null }>(
        'mcpTool',
        { enabled, hidden, approved, vaultKey },
      )
    },
    async mcpTools(tools: { name: string }[], hidden: string[]) {
      return host.call<{ tools: string[] }>('mcpTools', { tools, hidden })
    },
    async egressAllowed(address: string, listed: string[]) {
      return host.call<{ allowed: boolean }>('egressAllowed', { address, listed })
    },
    async turnThread(parts: number, threadsOn: boolean, finished: boolean) {
      return host.call<{ placement: string; closed: boolean }>('turnThread', { parts, threadsOn, finished })
    },
    async routineReport(todayPost: string | null, text: string, day: number) {
      return host.call<{ appendTo: string | null; post?: string; unread: boolean; day: number }>(
        'routineReport',
        { todayPost, text, day },
      )
    },
    async attachmentTiles(count: number) {
      return host.call<{ shown: number; extra: number }>('attachmentTiles', { count })
    },
    async bootRead(returning: boolean, live: boolean) {
      return host.call<{ read: string; liveOnlyNew: boolean }>('bootRead', { returning, live })
    },
    async frameClock(paused: boolean, holds: number, idleHolds: number, workListeners: number, idleListeners: number) {
      return host.call<FrameState>('frameClock', { paused, holds, idleHolds, workListeners, idleListeners })
    },
    async chatScroll(appended: unknown[], landed: string[], openedAt: number) {
      return host.call<{ changed: boolean; readFrom: string | null }>('chatScroll', { appended, landed, openedAt })
    },
    async savepointEvent(body: Record<string, unknown>) {
      return host.call<{ committed: boolean; dropped?: boolean; jobs: number | unknown[]; skipped?: boolean }>(
        'savepointEvent',
        body,
      )
    },
    async messageSplit(text: string, max?: number) {
      return host.call<{ parts: string[] }>('messageSplit', { text, max })
    },
    async messagePartPosting(parts: number, index: number) {
      return host.call<{ notify: boolean; route: boolean; meta: boolean }>('messagePartPosting', { parts, index })
    },
    async factLead(text: string, facts: string) {
      return host.call<{ lead: string | null }>('factLead', { text, facts })
    },
    async talkWork(state: string, mine: boolean, forMe: boolean) {
      return host.call<{ state: [string, string] | null }>('talkWork', { state, mine, forMe })
    },
    async talkFolds(rows: unknown[]) {
      return host.call<{ hidden: string[] }>('talkFolds', { rows })
    },
    async claimQuotes(sides: unknown[], agents: unknown[]) {
      return host.call<{ accepted: unknown | null }>('claimQuotes', { sides, agents })
    },
    async withheldMcp(withheld: unknown[], noted: string[]) {
      return host.call<{ step: unknown | null }>('withheldMcp', { withheld, noted })
    },
  }
}
