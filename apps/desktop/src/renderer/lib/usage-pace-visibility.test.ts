import assert from 'node:assert/strict'
import { test } from 'node:test'
import { paceShown, togglePace } from './usage-pace-visibility.ts'

test('pace lines start hidden and a missing or unreadable store stays hidden', () => {
  assert.equal(paceShown({}, 'claude'), false)
  assert.equal(paceShown(undefined, 'claude'), false)
  assert.equal(paceShown(null, 'claude'), false)
  assert.equal(paceShown({ claude: false }, 'claude'), false)
})

test('the eye button flips one provider and leaves the others alone', () => {
  const off = togglePace({}, 'claude')
  assert.deepEqual(off, { claude: true })
  assert.equal(paceShown(off, 'claude'), true)
  const both = togglePace(off, 'codex')
  assert.deepEqual(both, { claude: true, codex: true })
  const back = togglePace(both, 'claude')
  assert.deepEqual(back, { codex: true }, 'turning one off removes only that provider')
  assert.equal(paceShown(back, 'claude'), false)
  assert.equal(paceShown(back, 'codex'), true)
})
