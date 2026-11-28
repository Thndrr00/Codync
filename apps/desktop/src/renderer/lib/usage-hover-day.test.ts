import assert from 'node:assert/strict'
import { test } from 'node:test'
import { usage_hover_day } from './usage-hover-day.ts'

const bars = [12, 40, 8, 95]

test('the tooltip follows the pointer into the day under it', () => {
  assert.equal(usage_hover_day(3, bars, 0, 10), 0)
  assert.equal(usage_hover_day(14, bars, 0, 10), 1)
  assert.equal(usage_hover_day(25, bars, 0, 10), 2)
  assert.equal(usage_hover_day(32, bars, 0, 10), 3)
})

test('the first and last days still answer at their edges', () => {
  assert.equal(usage_hover_day(0, bars, 0, 10), 0)
  assert.equal(usage_hover_day(39, bars, 0, 10), 3)
})

test('a pointer off the chart has no day', () => {
  assert.equal(usage_hover_day(-1, bars, 0, 10), null)
  assert.equal(usage_hover_day(40, bars, 0, 10), null)
  assert.equal(usage_hover_day(45, bars, 100, 10), null)
})

test('an offset start and an empty chart are handled', () => {
  assert.equal(usage_hover_day(115, bars, 100, 10), 1)
  assert.equal(usage_hover_day(5, [], 0, 10), null)
  assert.equal(usage_hover_day(5, bars, 0, 0), null)
  assert.equal(usage_hover_day(Number.NaN, bars, 0, 10), null)
})
