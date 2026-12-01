import assert from 'node:assert/strict'
import test from 'node:test'
import { outlineDuration } from './outline.ts'

test('outline durations read as minutes, then hours', () => {
  assert.equal(outlineDuration(0), '0:00')
  assert.equal(outlineDuration(65_000), '1:05')
  assert.equal(outlineDuration(3_723_000), '1:02:03')
})
