import assert from 'node:assert/strict'
import { test } from 'node:test'
import { queuedCount } from './queued-count.ts'

const entry = (id: string, status: string, kind = 'user') => ({ id, botId: 'a', kind, createdAt: 1, data: { status, text: id } }) as never

test('only queued user messages count; in-flight ones do not', () => {
  assert.equal(queuedCount([entry('1', 'queued'), entry('2', 'sending'), entry('3', 'sent'), entry('4', 'failed')]), 1)
  assert.equal(queuedCount([]), 0)
})

test('a tool or agent row with a queued status is not a queued message', () => {
  assert.equal(queuedCount([entry('1', 'queued', 'tool'), entry('2', 'queued', 'agent')]), 0)
})
