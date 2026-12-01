import assert from 'node:assert/strict'
import { test } from 'node:test'
import { filterBody, noAttentionFilter, sharedActions, snoozeUntil, type AttentionItem } from './attention.ts'

const item = (key: string, actions: AttentionItem['actions']): AttentionItem =>
  ({ key, kind: 'approval', botId: 'b', botName: 'Bot', title: 'T', detail: '', since: 0, actions })

test('a batch offers only what every selected item takes', () => {
  const approval = item('approval:a', ['approve', 'reject', 'snooze'])
  const review = item('review:r', ['snooze'])
  assert.deepEqual(sharedActions([approval], false), ['approve', 'reject', 'snooze'])
  assert.deepEqual(sharedActions([approval, review], false), ['snooze'])
  assert.deepEqual(sharedActions([approval, review], true), ['wake'], 'snoozed items only wake')
  assert.deepEqual(sharedActions([], false), [])
})

test('an artifact in review can be approved or rejected on its own', () => {
  const review = item('review:bot:a1', ['approve', 'reject', 'snooze'])
  assert.deepEqual(sharedActions([review], false), ['approve', 'reject', 'snooze'])
})

test('snoozes end in an hour or at nine the next morning', () => {
  const now = new Date(2026, 10, 30, 22, 15)
  assert.equal(snoozeUntil('hour', now), now.getTime() + 3_600_000)
  const tomorrow = new Date(snoozeUntil('tomorrow', now))
  assert.deepEqual([tomorrow.getDate(), tomorrow.getHours(), tomorrow.getMinutes()], [1, 9, 0])
})

test('the request leaves out the filter parts not in use', () => {
  assert.deepEqual(filterBody(noAttentionFilter), {})
  assert.deepEqual(filterBody({ kinds: ['review'], botIds: [], minAgeMs: 3_600_000, snoozed: true }),
    { kinds: ['review'], minAgeMs: 3_600_000, snoozed: true })
})
