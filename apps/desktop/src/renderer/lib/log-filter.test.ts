import assert from 'node:assert/strict'
import { test } from 'node:test'
import { filterLog } from './log-filter.ts'

const LOG = ['starting', 'listening on 7456', 'error: port busy', 'stopped'].join('\n')

test('a log filter keeps only the matching lines', () => {
  assert.equal(filterLog(LOG, '7456'), 'listening on 7456')
  assert.equal(filterLog(LOG, 'PORT'), 'error: port busy')
})

test('an empty filter keeps the end of the log', () => {
  assert.equal(filterLog(LOG, '  '), LOG)
  assert.equal(filterLog(LOG, '', 2), 'error: port busy\nstopped')
})

test('blank lines and a filter with no match give an empty view', () => {
  assert.equal(filterLog('a\n\n  \nb', ''), 'a\nb')
  assert.equal(filterLog(LOG, 'missing'), '')
})
