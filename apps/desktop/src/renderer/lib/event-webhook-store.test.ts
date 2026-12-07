import { test } from 'node:test'
import assert from 'node:assert/strict'
import { EventWebhookStore } from '../store/event-webhook-store.ts'
import type { HostClient } from '../client/host-client'

function fixture(handler: (method: string, body: unknown) => unknown) {
  const calls: { method: string; body: unknown }[] = []
  const client = { call: async (method: string, body: unknown) => { calls.push({ method, body }); return handler(method, body) } } as unknown as HostClient
  return { model: new EventWebhookStore(async () => client), calls }
}

const empty = {
  subscriptions: [], kinds: ['bot', 'entry', 'artifact', 'routine', 'approval', 'report'],
  url: null, events: [], secret: false, lastDelivery: null,
}

test('the first save adds one and sends every selected kind in catalog order', async () => {
  const { model, calls } = fixture((method, body) => method === 'eventWebhooks' ? empty : {
    ...empty,
    subscriptions: [{ id: 'one', url: (body as { url: string }).url, events: (body as { events: string[] }).events, secret: true, lastDelivery: null }],
    url: (body as { url: string }).url, events: (body as { events: string[] }).events, secret: true,
  })
  await model.load()
  model.add()
  model.setUrl(' https://example.com/hook ')
  model.toggle('artifact', true)
  model.toggle('approval', true)
  assert.equal(model.canSave, false)
  model.setSecret('s'.repeat(32))
  assert.equal(model.canSave, true)
  await model.save()
  assert.deepEqual(calls[1], {
    method: 'setEventWebhook',
    body: { create: true, url: 'https://example.com/hook', events: ['entry', 'artifact', 'approval'], secret: 's'.repeat(32) },
  })
  assert.equal(model.secret, '')
  assert.equal(model.subscriptions[0]?.secret, true)
  assert.equal(model.creating, false, 'a saved webhook leaves the new form')
})

test('several subscriptions coexist: editing one names its id and removing one names only that id', async () => {
  const saved = [
    { id: 'one', url: 'https://example.com/one', events: ['entry'], secret: true, lastDelivery: null },
    { id: 'two', url: 'https://example.com/two', events: ['report'], secret: true, lastDelivery: null },
  ]
  const { model, calls } = fixture((method) => method === 'eventWebhooks'
    ? { ...empty, subscriptions: saved, url: saved[0].url, events: saved[0].events, secret: true }
    : { ...empty, subscriptions: saved.slice(1), url: saved[1].url, events: saved[1].events, secret: true })
  await model.load()
  assert.deepEqual(model.subscriptions.map((s) => s.id), ['one', 'two'])
  // The first subscription fills the form; editing the second keeps its saved secret.
  assert.deepEqual([...model.events], ['entry'])
  model.edit(saved[1])
  assert.equal(model.editing, 'two')
  assert.deepEqual([...model.events], ['report'])
  assert.equal(model.canSave, true, 'a saved secret does not have to be retyped')
  await model.save()
  assert.deepEqual(calls[1], {
    method: 'setEventWebhook',
    body: { id: 'two', url: 'https://example.com/two', events: ['report'] },
  })
  await model.remove('one')
  assert.deepEqual(calls[2], { method: 'deleteEventWebhook', body: { id: 'one' } })
})

test('a refused save keeps what was typed and shows the host sentence', async () => {
  const { model } = fixture((method) => {
    if (method === 'eventWebhooks') return empty
    throw new Error('That address already has an event webhook; edit it instead')
  })
  await model.load()
  model.setUrl('https://example.com/one'); model.setSecret('s'.repeat(32))
  await model.save()
  assert.match(model.error ?? '', /already has an event webhook/)
  assert.equal(model.url, 'https://example.com/one')
  assert.equal(model.busy, false)
})

test('a new webhook keeps what was typed while the list reloads', async () => {
  const saved = { id: 'one', url: 'https://example.com/one', events: ['entry'], secret: true, lastDelivery: null }
  const { model } = fixture((method) => method === 'eventWebhooks'
    ? { ...empty, subscriptions: [saved], url: saved.url, events: saved.events, secret: true }
    : { ...empty, subscriptions: [saved, { ...saved, id: 'two', url: 'https://example.com/two' }] })
  await model.load()
  model.add()
  assert.equal(model.creating, true)
  model.setUrl('https://example.com/new')
  model.setSecret('s'.repeat(32))
  // A reload while the new form is open leaves the typed address in place.
  await model.load()
  assert.equal(model.url, 'https://example.com/new')
  assert.equal(model.creating, true)
  await model.save()
  assert.equal(model.creating, false, 'the saved webhook returns to the list')
  assert.ok(model.subscriptions.length >= 1)
})

test('the host\'s own kinds win when it knows one this build does not', async () => {
  const { model } = fixture((method) => method === 'eventWebhooks'
    ? { ...empty, kinds: ['bot', 'entry', 'artifact', 'routine', 'approval', 'report', 'deploy'] }
    : empty)
  await model.load()
  assert.ok(model.kinds.includes('deploy'))
})
