/** The one call a tool store needs; keeps the generic result type of `HostClient.call`. */
export interface ToolClient {
  call<T>(method: string, body?: unknown, timeoutMs?: number): Promise<T>
}

/** A folder row from `listComputerFiles`. */
export interface WorkspaceEntry {
  name: string
  directory: boolean
  link: boolean
  size: number
  modified: number | null
}

export interface WorkspaceInfo {
  name: string
  path: string
  size: number
  sha256: string
  modified: number | null
  mime: string | null
  image: boolean
  text: boolean
}

export interface WorkspacePreview {
  text: string | null
  binary: boolean
  truncated: boolean
  size: number
}

export interface WorkspaceHistoryEvent {
  at: number
  path: string
  from?: string | null
  action: string
  size: number
  sha256?: string | null
  actor: string
}

/** The plan `prepareComputerAction` returns; nothing has changed until `resolveComputerAction`. */
export interface WorkspaceApproval {
  approvalId: string
  summary: string
  kind: string
  details: Record<string, unknown>
  expiresAt: number
}

export interface WorkspaceSnapshot {
  id: string
  label: string
  reason: string
  createdAt: number
  files: number
  bytes: number
  archiveBytes: number
  skipped: number
}

/** The host's snapshot policy: how many newest archives stay, and an optional age limit. */
export interface SnapshotRetention {
  keep: number
  days: number | null
  archiveBytes: number
}

export interface WorkspaceDiff {
  snapshotId: string
  added: { path: string; size: number }[]
  modified: { path: string; size: number; before: number }[]
  deleted: { path: string; size: number }[]
  files: number
  bytes: number
}

export interface GitStatusRow {
  path: string
  originalPath: string | null
  index: string
  worktree: string
  status: string
}

export interface GitBranch {
  name: string
  current: boolean
}

export interface GitCommit {
  hash: string
  short: string
  author: string
  at: number
  subject: string
}

export interface GitPanelState {
  available: boolean
  repository: boolean
  message?: string
  branch: string
  branches: GitBranch[]
  status: GitStatusRow[]
  clean: boolean
  lastCommit: { short: string; at: number | null; subject: string } | null
  remote: string | null
  repositoryName: string | null
  /** Branches already on origin, newest remote state; a pull request's base comes from here. */
  remoteBranches: string[]
  /** origin's default branch, or main/master when the remote has no HEAD. */
  defaultBranch: string | null
  githubConfigured: boolean
  ahead: number | null
  behind: number | null
}

export interface TerminalTab {
  id: string
  title: string
  cwd: string
  createdAt: number
  lastActivity: number
  alive: boolean
  exit: number | null
  size: number
}

export interface TerminalChunk {
  id: string
  data: string
  offset: number
  start: number
  reset: boolean
  alive: boolean
  exit: number | null
  size: number
}

export interface HealthService {
  id: string
  name: string
  state: unknown
  pid: number | null
  rss: number | null
  cpu: number | null
}

export interface CleanupCandidate {
  id: string
  kind: string
  label: string
  name: string
  path: string
  size: number
}

export interface HealthPanelState {
  health: {
    ramTotal?: number
    ramFree?: number
    cpu?: number
    ramUsedPercent?: number
    level?: string
    diskTotal?: number
    diskFree?: number
    agents?: { botId: string; botName: string; pid: number; rss: number }[]
    [key: string]: unknown
  }
  diskTotal?: number
  diskFree?: number
  services: HealthService[]
  disk: { services: { id: string; label: string; path: string; bytes: number }[]; total: number }
  largeFiles: { path: string; size: number; name: string }[]
  ports: { ports: { address: string; port: number | null; pid: number | null; process: string | null }[]; note?: string | null }
  cleanup: { candidates: CleanupCandidate[]; bytes: number }
}

export async function prepareAction(
  client: ToolClient,
  botId: string,
  action: string,
  fields: Record<string, unknown> = {},
): Promise<WorkspaceApproval> {
  return client.call<WorkspaceApproval>('prepareComputerAction', { botId, action, ...fields }, 30_000)
}

export async function resolveAction(
  client: ToolClient,
  botId: string,
  approvalId: string,
  approve: boolean,
): Promise<Record<string, unknown>> {
  return client.call<Record<string, unknown>>('resolveComputerAction', { botId, approvalId, approve }, 120_000)
}

/** What an approval's dialog says under its summary. */
export function approvalDetail(kind: string, details: Record<string, unknown>): string {
  switch (kind) {
    case 'file.delete':
      return String(details.path ?? '')
    case 'file.rename':
      return `${String(details.path ?? '')} → ${String(details.name ?? '')}`
    case 'snapshot.restore':
      return `${Array.isArray(details.paths) ? details.paths.length : 0} file(s) from ${String(details.label ?? 'the snapshot')}`
    case 'snapshot.delete':
      return String(details.snapshotId ?? '')
    case 'snapshot.cleanup':
      return `${Array.isArray(details.snapshotIds) ? details.snapshotIds.length : 0} snapshot(s) older than the ${String(details.keep ?? '')} newest`
    case 'git.commit':
      return String(details.message ?? '')
    case 'git.branch':
    case 'git.checkout':
      return String(details.name ?? '')
    case 'git.push':
      return `origin/${String(details.branch ?? '')}`
    case 'git.pullRequest':
      return `${String(details.head ?? '')} → ${String(details.base ?? '')} on ${String(details.repo ?? '')}`
    case 'terminal.close':
      return String(details.tabId ?? '')
    case 'cleanup':
      return `${Array.isArray(details.candidates) ? details.candidates.length : 0} file(s), ${byteCount(Number(details.bytes ?? 0))}`
    default:
      return JSON.stringify(details)
  }
}

export function isDestructive(kind: string): boolean {
  return ['file.delete', 'snapshot.delete', 'snapshot.cleanup', 'snapshot.restore', 'git.push', 'git.pullRequest', 'terminal.close', 'cleanup', 'git.commit'].includes(kind)
}

export function byteCount(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return '0 B'
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`
}

/** base64 without spreading a 384 KiB chunk into a call's arguments. */
export function encodeBase64(bytes: Uint8Array): string {
  let binary = ''
  for (let index = 0; index < bytes.length; index += 0x8000) {
    binary += String.fromCharCode(...bytes.subarray(index, index + 0x8000))
  }
  return btoa(binary)
}

export function decodeBase64(value: string): Uint8Array {
  const binary = atob(value)
  const bytes = new Uint8Array(binary.length)
  for (let index = 0; index < binary.length; index++) bytes[index] = binary.charCodeAt(index)
  return bytes
}

export function workspacePath(folder: string, name: string): string {
  return [folder, name].filter(Boolean).join('/')
}
