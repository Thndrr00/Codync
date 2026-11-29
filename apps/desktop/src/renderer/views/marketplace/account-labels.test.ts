import assert from 'node:assert/strict'
import { test } from 'node:test'
import { accountLabels } from './account-labels.ts'

test('accounts are numbered and a repeated email names the first one', () => {
  const rows = [{ email: 'a@example.com' }, { email: 'b@example.com' }, { email: 'A@Example.com' }, {}]
  assert.deepEqual(accountLabels(rows, 'Gemini'), [
    { label: 'Gemini Account 1', sameEmailAs: null },
    { label: 'Gemini Account 2', sameEmailAs: null },
    { label: 'Gemini Account 3', sameEmailAs: 1 },
    { label: 'Gemini Account 4', sameEmailAs: null },
  ])
})

test('an empty list and missing emails stay harmless', () => {
  assert.deepEqual(accountLabels([], 'Claude'), [])
  assert.deepEqual(accountLabels([{}, {}], 'Codex'), [
    { label: 'Codex Account 1', sameEmailAs: null },
    { label: 'Codex Account 2', sameEmailAs: null },
  ])
})
