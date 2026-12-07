import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { BackupStatus } from '../../shared/backup.ts'
import { backupFailure, restoreStep } from './backup-status.ts'

const status = (change: Partial<BackupStatus> = {}): BackupStatus => ({
  enabled: true,
  cadence: 'daily',
  hour: 3,
  weekday: 1,
  lastRunAt: null,
  nextRunAt: null,
  lastError: null,
  lastErrorAt: null,
  retryAt: null,
  keyFingerprint: 'abcd1234',
  cloudReady: true,
  backups: [],
  notice: '',
  restoreNotice: '',
  ...change,
})

test('a working schedule shows no failure', () => {
  assert.equal(backupFailure(status(), String), null)
  assert.equal(backupFailure(null, String), null)
})

test('a failed schedule shows why and when it tries again', () => {
  const failed = backupFailure(
    status({ lastError: 'the Codync cloud is unreachable', lastErrorAt: 10_000, retryAt: 20_000 }),
    (at) => `${at}`,
  )
  assert.deepEqual(failed, { reason: '10000 · the Codync cloud is unreachable', retry: '20000' })
})

test('a failure with no saved time still names its reason', () => {
  assert.deepEqual(backupFailure(status({ lastError: 'Cloud backup needs this computer in a Codync account' }), String), {
    reason: 'Cloud backup needs this computer in a Codync account',
    retry: null,
  })
})

test('the restore wizard asks for the recovery code before anything else', () => {
  assert.equal(restoreStep(status(), '', null), 'choose')
  assert.equal(restoreStep(status({ keyFingerprint: null }), 'bkp-1', null), 'key')
  assert.equal(restoreStep(status(), 'bkp-1', null), 'preview')
  assert.equal(restoreStep(status(), 'bkp-1', 'bkp-1'), 'restore')
  // A preview of another backup does not carry over to the one now chosen.
  assert.equal(restoreStep(status(), 'bkp-2', 'bkp-1'), 'preview')
})

test('a computer with no key cannot go straight to the preview', () => {
  assert.equal(restoreStep(status({ keyFingerprint: null }), 'bkp-1', 'bkp-1'), 'key')
  assert.equal(restoreStep(null, 'bkp-1', null), 'key')
})
