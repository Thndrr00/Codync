/** Encrypted cloud backup (`backupStatus`, `runBackup`, `previewBackup`, `restoreBackup`). */

export type BackupCadence = 'daily' | 'weekly'

export interface BackupRecord {
  id: string
  sha256: string
  size: number
  createdAt: number
}

export interface BackupStatus {
  enabled: boolean
  cadence: BackupCadence
  /** Local hour, 0–23. */
  hour: number
  /** ISO weekday: 1 is Monday, 7 is Sunday. */
  weekday: number
  lastRunAt: number | null
  nextRunAt: number | null
  keyFingerprint: string | null
  cloudReady: boolean
  backups: BackupRecord[]
  notice: string
  restoreNotice: string
}

export interface BackupKey {
  key: string
  fingerprint: string
  notice: string
}
