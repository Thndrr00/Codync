export interface SecurityCenter {
  signKey: string
  boxKey: string
  devices: SecurityDevice[]
  activity: { at: number; action: string }[]
  revocationNotice: string
  activityNotice: string
}
export interface SecurityDevice {
  key: string
  name: string
  platform: string
  source: 'local' | 'account'
  scopes: string[]
  createdAt: number
  lastSeenAt: number | null
  leaseUntil: number | null
  connected: boolean
  isCurrent: boolean
  canRevoke: boolean
  alerts: string[]
}
