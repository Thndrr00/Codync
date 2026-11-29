import assert from 'node:assert/strict'
import { test } from 'node:test'
import { best_account, best_accounts_by_provider } from './best-account.ts'

const account = (id: string, percent: number) => ({ id, percent })

test('the account with the most limit left wins, not the tightest one', () => {
  assert.equal(best_account([account('full', 100), account('roomy', 12), account('mid', 60)])?.id, 'roomy')
})

test('a tie keeps the first account', () => {
  assert.equal(best_account([account('first', 30), account('second', 30)])?.id, 'first')
})

test('a note without a numeric share is not a ring', () => {
  assert.equal(best_account([account('note', Number.NaN), account('real', 45)])?.id, 'real')
})

test('no accounts make no ring', () => {
  assert.equal(best_account([]), null)
  assert.equal(best_account([account('note', Number.NaN)]), null)
})

test('a provider with several accounts keeps only the one with the most limit left', () => {
  const rows = [
    { key: 'claude', id: 'full', percent: 95 },
    { key: 'claude', id: 'roomy', percent: 12 },
    { key: 'codex', id: 'solo', percent: 60 },
  ]
  assert.deepEqual(best_accounts_by_provider(rows).map((row) => row.id), ['roomy', 'solo'])
  assert.deepEqual(best_accounts_by_provider([]), [])
})
