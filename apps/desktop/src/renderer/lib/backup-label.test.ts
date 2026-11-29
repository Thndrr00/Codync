import assert from 'node:assert/strict'
import { test } from 'node:test'
import { backupLabel } from './backup-label.ts'

test('a backup name says what made it', () => {
  assert.equal(backupLabel('1763913600000-0.27.1.zip'), 'OpenDesign 0.27.1')
  assert.equal(backupLabel('1763913600000-manual.zip'), 'Manual backup')
})

test('an unexpected backup name is kept as it is', () => {
  assert.equal(backupLabel('copy.zip'), 'copy.zip')
  assert.equal(backupLabel('1763913600000-custom-build.ZIP'), 'OpenDesign custom-build')
})
