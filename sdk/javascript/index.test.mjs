import { test } from 'node:test'
import assert from 'node:assert/strict'
import { createHmac } from 'node:crypto'
import { HostClient, HostError, eventKinds, verifyEventWebhook } from './index.mjs'

test('refuses remote origins and method traversal before sending credentials', async () => {
  for (const baseUrl of ['https://example.com', 'http://localhost', 'http://127.0.0.1/private', 'http://user:pass@127.0.0.1']) {
    assert.throws(() => new HostClient({ token: 'private', baseUrl }))
  }
  const client = new HostClient({ token: 'private', fetch: () => { throw new Error('must not fetch') } })
  await assert.rejects(client.call('../hello'), /Invalid host method/)
})
test('requests preserve the host error status without retrying mutations', async () => {
  let calls = 0
  const client = new HostClient({ token: 'private', fetch: async (url, init) => {
    calls++; assert.equal(init.headers.Authorization, 'Bearer private'); assert.equal(init.redirect, 'error')
    return new Response(JSON.stringify({ error: 'conflict' }), { status: 409 })
  } })
  await assert.rejects(client.call('createBot'), (error) => error instanceof HostError && error.status === 409)
  assert.equal(calls, 1)
})
test('typed helpers send the documented method bodies', async () => {
  const sent = []
  const client = new HostClient({ token: 'private', fetch: async (url, init) => {
    sent.push([url.pathname, JSON.parse(init.body)])
    return new Response(JSON.stringify({ results: [], next: null, entries: [], reports: [], url: null, events: [], secret: false, lastDelivery: null }), { status: 200 })
  } })
  await client.search('release', { botIds: ['bot'], limit: 10 })
  await client.callEntries('bot', 'call')
  await client.setCallNotes('bot', 'entry', 'ship Friday')
  await client.problemReports()
  await client.retryProblemReport('report')
  await client.eventWebhooks()
  assert.deepEqual(sent.map(([path]) => path), ['/api/searchMessages', '/api/callEntries', '/api/setCallNotes', '/api/problemReports', '/api/retryProblemReport', '/api/eventWebhooks'])
  assert.deepEqual(sent[0][1], { query: 'release', botIds: ['bot'], scope: 'all', limit: 10 })
  assert.deepEqual(sent[2][1], { botId: 'bot', entryId: 'entry', notes: 'ship Friday' })
  assert.deepEqual(sent[4][1], { id: 'report' })
  assert.deepEqual([...eventKinds], ['bot', 'entry', 'artifact'])
  await assert.rejects(client.search('x', { botIds: [] }), /botIds/)
})

test('webhook verification rejects altered and expired bytes', () => {
  const secret = 'a'.repeat(32)
  const body = JSON.stringify({ version: 1, id: 'event', event: 'entry', entityId: 'entry', botId: 'bot', at: 1000, rev: 1 })
  const signature = 'sha256=' + createHmac('sha256', secret).update(body).digest('hex')
  assert.equal(verifyEventWebhook(body, signature, secret, { now: 1000 }).id, 'event')
  assert.throws(() => verifyEventWebhook(body + ' ', signature, secret, { now: 1000 }))
  assert.throws(() => verifyEventWebhook(body, signature, secret, { now: 400000 }))
})
