import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { ScreenState } from '@shared/models'
import { unreadyPermission } from './computer-use-note.ts'

function screen(patch: Partial<ScreenState> = {}): ScreenState {
  return {
    enabled: true, connected: true, platform: 'darwin', capture: true, input: true,
    displays: [], userControl: false, computerUse: true, viewers: 0, ...patch,
  }
}

test('an unready computer names the missing permission', () => {
  assert.deepEqual(unreadyPermission(screen({ capture: false }))?.kind, 'capture')
  assert.match(unreadyPermission(screen({ capture: false }))!.note, /Screen recording/)
  assert.match(unreadyPermission(screen({ input: false }))!.note, /Input control/)
  assert.equal(unreadyPermission(screen({ capture: false, platform: 'linux' }))?.kind, 'portal')
})

test('an offline or fully granted computer is not called unready', () => {
  assert.equal(unreadyPermission(null), null)
  assert.equal(unreadyPermission(screen({ connected: false, capture: false })), null)
  assert.equal(unreadyPermission(screen({ enabled: false, capture: false })), null)
  assert.equal(unreadyPermission(screen()), null)
})
