import assert from 'node:assert/strict'
import { test } from 'node:test'
import { composerFocusAfter } from './composer-focus.ts'

test('sending returns the caret to the composer', () => {
  assert.equal(composerFocusAfter('send'), true)
})

test('stop, interrupt and call do not steal focus', () => {
  assert.equal(composerFocusAfter('stop'), false)
  assert.equal(composerFocusAfter('interrupt'), false)
  assert.equal(composerFocusAfter('call'), false)
})
