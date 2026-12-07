import assert from 'node:assert/strict'
import { test } from 'node:test'
import { SavedReplies } from '../store/saved-replies.ts'
import type { BotStore } from '../store/bot-store'

test('failed writes preserve replies and a retry can recover', async () => {
  const reply = { id: 'r', botId: null, name: 'Code', text: '```ts\nconst x = 1\n```\n' }
  let fail = false
  const calls: { method: string; body: unknown }[] = []
  const store = { ready: async () => ({ call: async (method: string, body: unknown) => {
    calls.push({ method, body })
    if (fail) throw new Error('offline')
    return { replies: [reply] }
  } }) } as unknown as BotStore
  const model = new SavedReplies(store, 'bot')
  assert.equal(await model.request(), true)
  fail = true
  assert.equal(await model.request('deleteReply', { id: 'r' }), false)
  assert.deepEqual(model.replies, [reply])
  assert.match(model.error ?? '', /offline/)
  assert.equal(model.busy, false)
  fail = false
  assert.equal(await model.request(), true)
  assert.equal(model.error, null)
  assert.deepEqual(calls[1], { method: 'deleteReply', body: { id: 'r', botId: 'bot' } })
})

test('inserting a reply fills its variables and an older host falls back to the text as saved', async () => {
  let expandFails = false
  const store = { ready: async () => ({ call: async (method: string, body: unknown) => {
    if (method !== 'expandSavedReply') return { replies: [] }
    if (expandFails) throw new Error('unknown method')
    const { text } = body as { text: string }
    return { text: text.replaceAll('{{bot}}', 'Builder'), variables: [{ name: 'bot', value: 'Builder' }] }
  } }) } as unknown as BotStore
  const model = new SavedReplies(store, 'bot')
  assert.equal(await model.expand('Hi from {{bot}}'), 'Hi from Builder')
  expandFails = true
  assert.equal(await model.expand('Hi from {{bot}}'), 'Hi from {{bot}}', 'the text as saved')
})
