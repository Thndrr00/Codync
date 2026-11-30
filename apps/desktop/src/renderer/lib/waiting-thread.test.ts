import assert from 'node:assert/strict'
import { test } from 'node:test'
import { waiting_thread, type ThreadWaitSource } from './waiting-thread.ts'

const entry = (id: string, extra: Partial<ThreadWaitSource> & { data?: ThreadWaitSource['data'] } = {}): ThreadWaitSource => ({
  id,
  botId: 'bot',
  threadId: 'thread',
  kind: 'permission',
  createdAt: 1,
  data: { status: 'pending' },
  ...extra,
})

test('an unanswered approval in a side thread names that thread', () => {
  const wait = waiting_thread([entry('ask')])
  assert.equal(wait?.threadId, 'thread')
  assert.equal(wait?.entry.id, 'ask')
})

test('the main chat, an answered card and a thread with no wait are not a side-thread wait', () => {
  assert.equal(waiting_thread([entry('main', { threadId: null })]), null)
  assert.equal(waiting_thread([entry('answered', { data: { status: 'allowed' } })]), null)
  assert.equal(waiting_thread([entry('notice', { kind: 'notice', data: {} })]), null)
})

test('a member question counts, and the newest wait is the one the roster opens', () => {
  const older = entry('older', { createdAt: 5 })
  const question = entry('question', { kind: 'notice', createdAt: 9, data: { memberQuestion: { status: 'pending' } } })
  assert.equal(waiting_thread([older, question])?.entry.id, 'question')
  assert.equal(waiting_thread([entry('answered', { createdAt: 12, data: { status: 'rejected' } }), older])?.entry.id, 'older')
})

test('only the named agent’s entries are read', () => {
  assert.equal(waiting_thread([entry('other', { botId: 'other' })], 'bot'), null)
  assert.equal(waiting_thread([entry('mine', { botId: 'bot' })], 'bot')?.threadId, 'thread')
})
