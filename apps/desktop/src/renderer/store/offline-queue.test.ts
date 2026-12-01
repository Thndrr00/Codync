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

test('a damaged queue opens empty instead of failing the app', () => {
  const store = storage()
  store.setItem('queue', '{not json')
  const queue = new OfflineQueue(store, 'queue')
  assert.equal(queue.size, 0)
})
