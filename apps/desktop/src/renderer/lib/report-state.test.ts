import { test } from 'node:test'
import assert from 'node:assert/strict'
import { reportState } from './report-state.ts'

test('a report is sent only on the host word, and a failed one says whether it will retry', () => {
  assert.equal(reportState({ state: 'sent' }), 'sent')
  assert.equal(reportState({ state: 'failed', nextAttemptAt: 10 }), 'retrying')
  assert.equal(reportState({ state: 'failed', nextAttemptAt: null }), 'not sent')
  assert.equal(reportState({ state: 'sending' }), 'sending')
})
