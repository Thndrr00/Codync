// The extension health center's wire shapes: MCP connectors, vault references, plugin reviews and
// ACP adapters. Values never appear in any of them.

export interface ConnectorHealthOverview {
  items: ConnectorHealth[]
}

export interface ConnectorHealth {
  id: string
  name: string
  description: string
  kind: string
  auth: string
  url: string | null
  keys: string[]
  enabled: boolean
  bots: Array<{ id: string; name: string }>
  tools: Array<{ tool: string; mode: string; explicit: boolean }>
  toolCount: number
  lastFailure: ConnectorFailure | null
  lastTest: ConnectorTest | null
}

export interface ConnectorFailure {
  kind: string
  message: string
  at: number
}

export interface ConnectorTest {
  at?: number | null
  ok?: boolean | null
  status?: string | null
  toolCount?: number | null
  message?: string | null
  /** How many tries the last test took, including retries. */
  attempts?: number | null
}

export interface ConnectorTestAnswer {
  status?: string | null
  toolCount?: number | null
  test?: ConnectorTest | null
  /** What one connector answered from `connectorTestAll`. */
  ok?: boolean | null
  message?: string | null
}

export interface ConnectorTestAll {
  tested: number
  passed: number
  failed: number
  results: Array<{ id: string; name: string; ok: boolean; test?: ConnectorTest | null; message?: string | null }>
}

export interface CredentialVault {
  items: CredentialReference[]
  count: number
  /** Credentials expired or expiring soon. */
  due?: number
  /** Days before its date that a credential counts as expiring soon. */
  soonDays?: number
}

export interface CredentialReference {
  id: string
  label: string
  service: string
  serviceName: string
  kind: string
  slot: string
  connectorId?: string | null
  field?: string | null
  updatedAt?: number | null
  fingerprint?: string | null
  rotatable: boolean
  requiresValue: boolean
  testable: boolean
  /** The date it stops working, when the person set one. */
  expiry?: CredentialExpiry | null
}

export interface CredentialExpiry {
  expiresAt: number
  /** `expired`, `soon` (inside the soon window) or `fine`. */
  state: 'expired' | 'soon' | 'fine' | string
  daysLeft: number
  note?: string | null
}

export interface CredentialReminders {
  items: CredentialReference[]
  expired: number
  soon: number
  soonDays: number
}

export interface CredentialTestAnswer {
  ok: boolean
  message: string
  toolCount?: number | null
  testedAt?: number | null
}

export interface CredentialAudit {
  lines: Array<{ at: number; action: string; detail: string }>
}

export interface PluginReviewQueue {
  items: PluginReviewSummary[]
  count: number
}

export interface PluginReviewSummary {
  id: string
  version: string
  title: string
  description: string
  kind: string
  capabilities: string[]
  fileCount: number
  permissions: PluginPermissions
  approved: boolean
  /** How much approving grants, in plain terms. */
  risk?: PluginRisk | null
}

/** What approval grants: `low`, `medium` or `high`, with the reasons. */
export interface PluginRisk {
  level: 'low' | 'medium' | 'high' | string
  reasons: string[]
}

export interface PluginPermissions {
  capabilities: string[]
  actions: string[]
  files: string
}

export interface PluginReview extends PluginReviewSummary {
  files: Array<{ path: string; size: number; sha256: string }>
  diff?: PluginReviewDiff | null
  diffFrom?: string | null
  sha256?: string | null
  signature?: string | null
}

export interface PluginReviewDiff {
  files?: { added: string[]; removed: string[]; changed: string[] } | null
  manifest?: { capabilitiesAdded: string[]; capabilitiesRemoved: string[] } | null
  permissions?: { from: PluginPermissions; to: PluginPermissions } | null
  risk?: { from: PluginRisk; to: PluginRisk } | null
}

/** One file from two versions (`pluginFilePair`), for a side-by-side comparison. */
export interface PluginFilePair {
  id: string
  path: string
  from: string | null
  to: string
  left: PluginFileSide | null
  right: PluginFileSide | null
}

export interface PluginFileSide {
  size: number
  text?: string | null
  truncated?: boolean
  binary?: boolean
}

export interface AcpAdapterOverview {
  adapters: AcpAdapter[]
  checked: string
  workaroundsPath: string
  /** Every issue the workaround table cites, once each, with the adapters it belongs to. */
  upstreamIssues?: Array<{ url: string; adapters: string[] }>
}

export interface AcpAdapter {
  id: string
  name: string
  description: string
  version: string | null
  installed: boolean
  available: boolean
  signedIn: boolean
  health: { state: string; message: string }
  workarounds: Array<{ defect: string; patch: string; upstream: string; links?: string[]; dropWhen: string }>
  upstreamIssues: Array<{ label: string; url: string | null; links?: string[] }>
  failures: Array<{ botId: string; botName: string; at: number; text: string }>
}
