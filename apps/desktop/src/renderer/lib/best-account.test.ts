import assert from 'node:assert/strict'
import { test } from 'node:test'
import { best_account } from './best-account.ts'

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
