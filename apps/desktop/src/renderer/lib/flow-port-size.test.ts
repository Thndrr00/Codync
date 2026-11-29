import assert from 'node:assert/strict'
import { test } from 'node:test'
import { connectionCircleSize } from './flow-port-size.ts'

test('a circle is full size at 50% zoom and larger above it', () => {
  assert.equal(connectionCircleSize(0.5), 6)
  assert.equal(connectionCircleSize(1), 6)
  assert.equal(connectionCircleSize(2), 6)
})

test('at 25% zoom the circle is twice its size, capped there', () => {
  assert.equal(connectionCircleSize(0.25), 12)
  assert.equal(connectionCircleSize(0.2), 12)
  assert.equal(connectionCircleSize(0.4), 7.5)
})

test('a missing or broken zoom stays at the base size', () => {
  assert.equal(connectionCircleSize(0), 6)
  assert.equal(connectionCircleSize(NaN), 6)
  assert.equal(connectionCircleSize(-1), 6)
  assert.equal(connectionCircleSize(0.5, 8), 8)
})
