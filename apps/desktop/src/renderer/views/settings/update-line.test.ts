import assert from 'node:assert/strict'
import { test } from 'node:test'
import { updateLine, type UpdateWords } from './update-line.ts'

const words: UpdateWords = {
  when: '1 Jan 2026, 10:00 (3 h ago)',
  checked: 'checked',
  updateAvailable: 'update available',
  upToDate: 'up to date',
  latestRelease: 'latest release',
  noVersion: 'checked; this instance does not say its version',
  notChecked: 'not checked yet',
}

const state = (patch = {}) => ({
  version: null,
  latest: null,
  updateAvailable: false,
  error: null,
  checkedAt: 1,
  ...patch,
})

test('both versions say whether one is newer, then when it was checked', () => {
  assert.equal(
    updateLine(state({ version: '1.22.0', latest: '1.23.0', updateAvailable: true }), words),
    '1.22.0 → 1.23.0 · update available · checked 1 Jan 2026, 10:00 (3 h ago)',
  )
  assert.equal(
    updateLine(state({ version: '1.22.0', latest: '1.22.0' }), words),
    '1.22.0 · up to date · checked 1 Jan 2026, 10:00 (3 h ago)',
  )
})

test('a service that says only one of them still reads right', () => {
  assert.equal(
    updateLine(state({ latest: '1.23.0' }), words),
    'latest release 1.23.0 · checked 1 Jan 2026, 10:00 (3 h ago)',
  )
  assert.equal(
    updateLine(state({ version: '1.22.0' }), words),
    '1.22.0 · checked 1 Jan 2026, 10:00 (3 h ago)',
  )
  // It answered, but no version came back, and there is still a time to show.
  assert.equal(
    updateLine(state(), words),
    'checked; this instance does not say its version · checked 1 Jan 2026, 10:00 (3 h ago)',
  )
})

test('an error wins, and a service never checked says so', () => {
  assert.equal(
    updateLine(state({ error: 'nothing answers', version: '1.22.0', latest: '1.23.0' }), words),
    'nothing answers',
  )
  assert.equal(updateLine(state({ checkedAt: null }), { ...words, when: null }), 'not checked yet')
})

test('no time means no checked clause, even with both versions', () => {
  assert.equal(
    updateLine(state({ version: '1.22.0', latest: '1.22.0', checkedAt: null }), { ...words, when: null }),
    '1.22.0 · up to date',
  )
})
