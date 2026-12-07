import assert from 'node:assert/strict'
import { test } from 'node:test'
import { defaultSnoozeInput, filterBody, noAttentionFilter, sharedActions, snoozeUntil, type AttentionItem } from './attention.ts'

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

test('the date picker starts an hour from now in local wall time and parses back to the same moment', () => {
  const now = new Date(2026, 11, 7, 22, 45)
  const input = defaultSnoozeInput(now)
  assert.equal(input, '2026-12-07T23:45')
  assert.equal(new Date(input).getTime(), now.getTime() + 3_600_000)
  const pad = (n: number) => String(n).padStart(2, '0')
  const rollover = new Date(2026, 11, 31, 23, 30)
  assert.equal(defaultSnoozeInput(rollover), `2027-01-01T${pad(0)}:30`, 'a new year rolls over')
})
