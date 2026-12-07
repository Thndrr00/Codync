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
  /** Why the last backup failed, kept until one works (`null` once it does). */
  lastError: string | null
  /** When that failure happened. */
  lastErrorAt: number | null
  /** When a failed scheduled run is tried again. */
  retryAt: number | null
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

/** `recoverBackupKey`'s answer: which key is saved, and whether a backup proved it opens. */
export interface BackupKeyRecovered {
  keyFingerprint: string
  checked: boolean
}
