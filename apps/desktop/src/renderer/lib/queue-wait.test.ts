import assert from 'node:assert/strict'
import { test } from 'node:test'
import { queue_held_by, type QueueEntry } from './queue-wait.ts'

const message = (id: string, status: string, threadId: string | null = null): QueueEntry => ({
  id, kind: 'user', threadId, data: { status },
})

test('a queued message behind a failed one names the failed message', () => {
  assert.equal(queue_held_by([message('failed', 'failed'), message('queued', 'queued')], null)?.id, 'failed')
})

test('a queued message with no failed message before it is not held', () => {
  assert.equal(queue_held_by([message('queued', 'queued')], null), null)
  assert.equal(queue_held_by([message('sent', 'sent'), message('queued', 'queued')], null), null)
})

test('another thread or a non-message row does not hold the queue', () => {
  assert.equal(queue_held_by([message('failed', 'failed', 'other'), message('queued', 'queued')], null), null)
  assert.equal(queue_held_by([
    { id: 'notice', kind: 'notice', threadId: null, data: { status: 'failed' } },
    message('queued', 'queued'),
  ], null), null)
})

test('a failed message after the queued one does not hold it', () => {
  assert.equal(queue_held_by([message('queued', 'queued'), message('failed', 'failed')], null), null)
})
