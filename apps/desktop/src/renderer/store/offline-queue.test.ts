import assert from 'node:assert/strict'
import test from 'node:test'
import { OfflineQueue, offlineId } from './offline-queue.ts'

function storage() {
  const values = new Map<string, string>()
  return { getItem: (key: string) => values.get(key) ?? null, setItem: (key: string, value: string) => values.set(key, value) }
}

test('operations survive a relaunch in the order they were made', () => {
  const store = storage()
  const queue = new OfflineQueue(store, 'queue')
  queue.add({ id: offlineId('message', 'a'), kind: 'message', botId: 'b1', clientNonce: 'a', text: 'hello' })
  queue.add({ id: offlineId('approval', 'c'), kind: 'approval', botId: 'b1', entryId: 'e', optionId: 'allow' })
  const reopened = new OfflineQueue(store, 'queue')
  assert.deepEqual(reopened.all.map((item) => item.id), ['message:a', 'approval:c'])
  assert.equal(reopened.all[0]?.status, 'queued')
})

test('an applied operation is dropped and a retry keeps one row per id', () => {
  const queue = new OfflineQueue(storage(), 'queue')
  queue.add({ id: 'message:a', kind: 'message', botId: 'b1', clientNonce: 'a', text: 'hello' })
  queue.add({ id: 'message:a', kind: 'message', botId: 'b1', clientNonce: 'a', text: 'hello' })
  assert.equal(queue.size, 1)
  queue.update('message:a', { status: 'conflict', detail: 'changed' })
  assert.equal(queue.find('message:a')?.status, 'conflict')
  queue.remove(['message:a'])
  assert.equal(queue.size, 0)
})

test('a queued draft keeps one row with its newest text', () => {
  const queue = new OfflineQueue(storage(), 'queue')
  queue.put({ id: 'draft:b1', kind: 'draft', botId: 'b1', baseRev: 1, draft: 'first' })
  queue.put({ id: 'draft:b1', kind: 'draft', botId: 'b1', baseRev: 1, draft: 'second' })
  assert.equal(queue.size, 1)
  assert.equal(queue.find('draft:b1')?.draft, 'second')
  queue.put({ id: 'reading:b1', kind: 'reading', botId: 'b1', baseRev: 9, payload: { seq: 9, ratio: 0.4 } })
  assert.equal(queue.find('reading:b1')?.baseRev, 9)
})

test('a damaged queue opens empty instead of failing the app', () => {
  const store = storage()
  store.setItem('queue', '{not json')
  const queue = new OfflineQueue(store, 'queue')
  assert.equal(queue.size, 0)
})
