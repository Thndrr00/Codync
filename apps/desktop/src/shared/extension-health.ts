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
}

export interface ConnectorTestAnswer {
  status?: string | null
  toolCount?: number | null
  test?: ConnectorTest | null
}

export interface CredentialVault {
  items: CredentialReference[]
  count: number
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
}

export interface AcpAdapterOverview {
  adapters: AcpAdapter[]
  checked: string
  workaroundsPath: string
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
  workarounds: Array<{ defect: string; patch: string; upstream: string; dropWhen: string }>
  upstreamIssues: Array<{ label: string; url: string | null }>
  failures: Array<{ botId: string; botName: string; at: number; text: string }>
}
