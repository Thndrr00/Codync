import assert from 'node:assert/strict'
import { test } from 'node:test'
import { roster_drop_target, roster_order_changed } from './roster-drop.ts'

test('a drop on the dragged row itself has no target', () => {
  assert.equal(roster_drop_target('a', 'a'), null)
  assert.equal(roster_drop_target('a', null), null)
  assert.equal(roster_drop_target('a', undefined), null)
})

test('a drop on another row names it as the target', () => {
  assert.equal(roster_drop_target('a', 'b'), 'b')
})

test('an order that did not change is not sent to the host', () => {
  assert.equal(roster_order_changed(['a', 'b', 'c'], ['a', 'b', 'c']), false)
  assert.equal(roster_order_changed(['b', 'a', 'c'], ['a', 'b', 'c']), true)
  assert.equal(roster_order_changed(['a', 'c'], ['a', 'b', 'c']), true)
})
