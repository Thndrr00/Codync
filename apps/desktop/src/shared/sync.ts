/** What the host shares between every device of the same person. */

export interface SyncedChat {
  botId: string
  draft: string
  draftRev: number
  draftAt: number
  draftDevice: string
  lastReadSeq: number
  /** A scroll anchor owned by the clients: `{ seq, ratio }`. */
  scrollAnchor: { seq?: number; ratio?: number } | null
  readAt: number
}

export interface SyncedChatValue {
  chat: SyncedChat
  latestSeq: number
  unread: number
}

export type NotificationEvent = 'done' | 'needsInput' | 'failed' | 'paused' | 'all'
export type NotificationChannel = 'push' | 'inApp' | 'off'

export interface NotificationRule {
  id: string
  botId: string | null
  event: NotificationEvent
  channel: NotificationChannel
  /** Minutes from midnight in the settings' time zone; null uses the global quiet hours. */
  quietStart: number | null
  quietEnd: number | null
  enabled: boolean
}

export interface NotificationSettings {
  timezone: string
  quietStart: number | null
  quietEnd: number | null
  digest: 'off' | 'daily'
  digestHour: number
  rules: NotificationRule[]
  /** A device's own channel, window and summary, which win over the shared ones for that device only. */
  deviceRules: DeviceNotificationRule[]
}

/** One device's adjustment of the shared rules, keyed by the key its push tickets bind to. */
export interface DeviceNotificationRule {
  device: string
  /** The name to show; the host keeps it even after the device is gone. */
  name: string
  /** `push`, `inApp`, `off`, or empty to keep the shared rules' channel. */
  channel: '' | 'push' | 'inApp' | 'off'
  /** Minutes from midnight in the settings' time zone; both null use the shared window. */
  quietStart: number | null
  quietEnd: number | null
  /** `off`, `daily`, or empty to keep the shared summary. */
  digest: '' | 'off' | 'daily'
}

/** A device an alert can reach, for the notification sheet's overrides. */
export interface NotificationDevice {
  key: string
  name: string
}

export interface NotificationDigestItem {
  botId: string
  botName: string
  kind: string
  title: string
  body: string
  from: string | null
  at: number
}

export interface NotificationView {
  settings: NotificationSettings
  pending: NotificationDigestItem[]
  nextDigest: { hour: number; timezone: string } | null
  /** The devices an alert can reach, so each override names its target. */
  devices?: NotificationDevice[]
}

export interface SearchAction {
  kind: 'openBot' | 'openMessage' | 'openArtifact' | 'openFile' | 'openRoutine' | 'openSettings'
  /** Filled by the window that merged several computers' results. */
  computerId?: string
  botId?: string
  entryId?: string
  artifactId?: string
  routineId?: string
  settingsId?: string
  path?: string
}

export interface GlobalSearchResults {
  query: string
  bots: { id: string; kind: string; name: string; description: string; avatarColor: string; avatarShape: string; action: SearchAction }[]
  messages: { id: string; botId: string; botName: string; seq: number; text: string; createdAt: number; action: SearchAction }[]
  artifacts: { id: string; botId: string; botName: string; title: string; updatedAt: number; approval: string; action: SearchAction }[]
  files: { name: string; path: string; action: SearchAction }[]
  routines: { id: string; botId: string; botName: string; name: string; enabled: boolean; nextRuns: number[] | null; action: SearchAction }[]
  settings: { id: string; label: string; detail: string; action: SearchAction }[]
}

export type OfflineKind = 'message' | 'approval' | 'routine' | 'draft' | 'reading'

/** One operation written while the computer was unreachable. */
export interface OfflineOperation {
  id: string
  kind: OfflineKind
  botId: string
  clientNonce?: string
  entryId?: string
  optionId?: string | null
  routineId?: string
  routineName?: string
  /** A routine save's request, replayed as it was written. */
  routine?: Record<string, unknown>
  baseRev?: number
  draft?: string
  /** The method-specific request, replayed as it was written. */
  payload?: Record<string, unknown>
  /** Kept on the device only: what the user typed, for the dialog and the retry. */
  text?: string
  createdAt: number
  status: 'queued' | 'sending' | 'conflict' | 'failed'
  detail?: string
}

export interface OfflineResult {
  id: string
  kind: OfflineKind
  botId: string
  status: 'applied' | 'pending' | 'conflict'
  result: Record<string, unknown>
}

export const defaultNotificationSettings: NotificationSettings = {
  timezone: '',
  quietStart: null,
  quietEnd: null,
  digest: 'off',
  digestHour: 9,
  rules: [],
  deviceRules: [],
}

/** Whether `minute` (minutes from midnight) is inside a quiet window. Equal ends turn it off. */
export function inQuietHours(start: number | null, end: number | null, minute: number): boolean {
  if (start === null || end === null || start === end) return false
  return start < end ? minute >= start && minute < end : minute >= start || minute < end
}

/** The most specific enabled rule for a bot and event; the same order as the host. */
export function ruleFor(settings: NotificationSettings, botId: string, event: NotificationEvent): NotificationRule | null {
  const matches = settings.rules
    .filter((rule) => rule.enabled)
    .filter((rule) => rule.botId === null || rule.botId === botId)
    .filter((rule) => rule.event === 'all' || rule.event === event)
    .map((rule) => ({ rule, rank: Number(rule.botId !== null) * 2 + Number(rule.event !== 'all') }))
  matches.sort((a, b) => a.rank - b.rank)
  return matches[0]?.rule ?? null
}

/** The local minute in the settings' zone, for the quiet-hours preview. */
export function localMinute(settings: NotificationSettings, at = new Date()): number {
  try {
    const parts = new Intl.DateTimeFormat('en-US', {
      hour: 'numeric',
      minute: 'numeric',
      hourCycle: 'h23',
      timeZone: settings.timezone || undefined,
    }).formatToParts(at)
    const hour = Number(parts.find((part) => part.type === 'hour')?.value ?? 0)
    const minute = Number(parts.find((part) => part.type === 'minute')?.value ?? 0)
    return hour * 60 + minute
  } catch {
    return at.getHours() * 60 + at.getMinutes()
  }
}

/** What the notification sheet says happens now, without waiting for a push. */
export function deliveryNow(settings: NotificationSettings, botId: string, event: NotificationEvent, at = new Date()): 'push' | 'digest' | 'quiet' | 'off' {
  const rule = ruleFor(settings, botId, event)
  if (rule?.channel === 'off' || rule?.channel === 'inApp') return 'off'
  const start = rule?.quietStart ?? settings.quietStart
  const end = rule?.quietEnd ?? settings.quietEnd
  if (settings.digest === 'daily') return 'digest'
  if (inQuietHours(start, end, localMinute(settings, at))) return 'quiet'
  return 'push'
}

/** A device's override for its key, if it has one. */
export function deviceRuleFor(settings: NotificationSettings, device: string): DeviceNotificationRule | null {
  return settings.deviceRules.find((rule) => rule.device === device) ?? null
}

/** What the sheet says happens now for one device; its own override wins over the shared rules. */
export function deviceDeliveryNow(
  settings: NotificationSettings,
  device: string,
  botId: string,
  event: NotificationEvent,
  at = new Date(),
): 'push' | 'digest' | 'quiet' | 'off' {
  const shared = deliveryNow(settings, botId, event, at)
  if (shared === 'off') return 'off'
  const rule = deviceRuleFor(settings, device)
  if (!rule) return shared
  if (rule.channel === 'off' || rule.channel === 'inApp') return 'off'
  const start = rule.quietStart ?? settings.quietStart
  const end = rule.quietEnd ?? settings.quietEnd
  if ((rule.digest || settings.digest) === 'daily') return 'digest'
  if (inQuietHours(start, end, localMinute(settings, at))) return 'quiet'
  return 'push'
}
