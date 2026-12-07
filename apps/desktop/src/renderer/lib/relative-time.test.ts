import assert from 'node:assert/strict'
import { test } from 'node:test'
import { ago } from './relative-time.ts'

const now = Date.UTC(2026, 11, 6, 12, 0, 0)

test('a check from a moment ago is not a minute yet', () => {
  assert.deepEqual(ago(now - 10_000, now), { unit: 'now' })
  assert.deepEqual(ago(now, now), { unit: 'now' })
})

test('minutes, hours and days count whole units', () => {
  assert.deepEqual(ago(now - 5 * 60_000, now), { unit: 'minute', count: 5 })
  assert.deepEqual(ago(now - 59 * 60_000, now), { unit: 'minute', count: 59 })
  assert.deepEqual(ago(now - 60 * 60_000, now), { unit: 'hour', count: 1 })
  assert.deepEqual(ago(now - 26 * 60 * 60_000, now), { unit: 'day', count: 1 })
})

test('nothing to show, and a clock ahead of ours', () => {
  assert.equal(ago(null, now), null)
  assert.equal(ago(undefined, now), null)
  assert.equal(ago(0, now), null)
  // A machine whose clock is slightly ahead must not read "-2 min ago".
  assert.deepEqual(ago(now + 90_000, now), { unit: 'now' })
})
