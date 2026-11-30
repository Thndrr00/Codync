import assert from 'node:assert/strict'
import test from 'node:test'
import { chosenRotation, settledRotation, type RotationChoice } from './account-rotation.ts'

const policy = (patch: Partial<RotationChoice> = {}): RotationChoice => ({ mode: 'manual', accountId: null, ...patch })

test('picking a mode shows it before the host answers', () => {
  assert.deepEqual(chosenRotation(policy(), 'onRateLimit', null), { mode: 'onRateLimit', accountId: null })
  assert.deepEqual(chosenRotation(policy({ accountId: 'a' }), 'roundRobin', 'a'), { mode: 'roundRobin', accountId: 'a' })
})

test('the newest saved policy replaces the shown choice', () => {
  const picked = chosenRotation(policy(), 'roundRobin', null)
  const saved = policy({ mode: 'roundRobin' })
  assert.deepEqual(settledRotation(picked, saved, true), saved)
})

test('an older answer or a refresh cannot snap the choice back', () => {
  const picked = chosenRotation(policy(), 'roundRobin', null)
  assert.deepEqual(settledRotation(picked, policy({ mode: 'manual' }), false), picked, 'an older save is ignored')
  assert.deepEqual(settledRotation(picked, null, true), picked, 'a failed save keeps what was picked')
})
