/** Conversation branches (`branches`, `createBranch`, `updateBranch`) and the palette every client offers. */
import { AVATAR_COLORS } from './theme'

export type BranchState = 'open' | 'working' | 'waiting' | 'merged' | 'archived'

export interface Branch {
  id: string
  botId: string
  name: string
  color: string
  state: BranchState
  parentEntryId?: string
  parentSeq: number
  parentText: string
  createdAt: number
  updatedAt: number
  mergedAt?: number
  summary: string
}

export const branchColors = AVATAR_COLORS

/** The `threadId` a branch's messages carry. */
export const branchThread = (id: string) => `branch:${id}`

export const branchStateLabel: Record<BranchState, string> = {
  open: 'Open', working: 'Working', waiting: 'Needs you', merged: 'Brought back', archived: 'Archived',
}

/** A branch can be written in while it's open (not after coming back or being archived). */
export const branchIsOpen = (branch: Branch) => branch.state === 'open' || branch.state === 'working' || branch.state === 'waiting'
