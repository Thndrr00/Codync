import { test } from 'node:test'
import assert from 'node:assert/strict'
import { EventWebhookStore } from '../store/event-webhook-store.ts'
import type { HostClient } from '../client/host-client'

function fixture(handler: (method: string, body: unknown) => unknown) {
  const calls: { method: string; body: unknown }[] = []
  const client = { call: async (method: string, body: unknown) => { calls.push({ method, body }); return handler(method, body) } } as unknown as HostClient
  return { model: new EventWebhookStore(async () => client), calls }
}

const empty = { url: null, events: [], secret: false, lastDelivery: null }

test('the first save needs a secret and sends kinds in a stable order', async () => {
  const { model, calls } = fixture((method, body) => method === 'eventWebhooks' ? empty
    : { url: (body as { url: string }).url, events: (body as { events: string[] }).events, secret: true, lastDelivery: null })
  await model.load()
  model.setUrl(' https://example.com/hook ')
  model.toggle('artifact', true)
  assert.equal(model.canSave, false)
  model.setSecret('s'.repeat(32))
  assert.equal(model.canSave, true)
  await model.save()
  assert.deepEqual(calls[1], { method: 'setEventWebhook', body: { url: 'https://example.com/hook', events: ['entry', 'artifact'], secret: 's'.repeat(32) } })
  assert.equal(model.secret, '')
  assert.equal(model.status?.secret, true)
})

test('a saved secret is kept when the field stays empty, and removal clears the address', async () => {
  const saved = { url: 'https://example.com/hook', events: ['bot'], secret: true, lastDelivery: null }
  const { model, calls } = fixture((method, body) => method === 'eventWebhooks' || (body as { url: string }).url ? saved : empty)
  await model.load()
  assert.deepEqual([...model.events], ['bot'])
  await model.save()
  assert.deepEqual(calls[1]?.body, { url: 'https://example.com/hook', events: ['bot'] })
  await model.remove()
  assert.deepEqual(calls[2]?.body, { url: '' })
  assert.equal(model.url, '')
})

test('a refused save keeps what was typed and shows the host sentence', async () => {
  const { model } = fixture((method) => { if (method === 'eventWebhooks') return empty; throw new Error('Use an HTTPS address, or plain HTTP on this computer, without a password or #fragment') })
  await model.load()
  model.setUrl('http://example.com'); model.setSecret('s'.repeat(32))
  await model.save()
  assert.match(model.error ?? '', /HTTPS/)
  assert.equal(model.url, 'http://example.com')
  assert.equal(model.busy, false)
})
