/** What the cloud backup screen says and which step of the restore wizard is next (host src/backup). */

import type { BackupStatus } from '@shared/backup'

/** One step of the restore wizard: what the person does before a restore can run. */
export type RestoreStep = 'choose' | 'key' | 'preview' | 'restore'

/**
 * The wizard's next step. A computer without a backup key (`keyFingerprint` is null) asks for the
 * recovery code first: the restore would fail otherwise, and the host never makes a key to open
 * someone else's backup.
 */
export function restoreStep(status: Pick<BackupStatus, 'keyFingerprint'> | null, selected: string, previewId: string | null): RestoreStep {
  if (!selected) return 'choose'
  if (!status?.keyFingerprint) return 'key'
  return previewId === selected ? 'restore' : 'preview'
}

/** Why a backup stopped, and when it tries again; `null` when the last run worked. */
export function backupFailure(status: BackupStatus | null, format: (at: number) => string): { reason: string; retry: string | null } | null {
  if (!status?.lastError) return null
  const reason = status.lastErrorAt ? `${format(status.lastErrorAt)} · ${status.lastError}` : status.lastError
  const retry = status.retryAt ? format(status.retryAt) : null
  return { reason, retry }
}
