import assert from 'node:assert/strict'
import { test } from 'node:test'
import { channel_send_error, channel_send_error_kind } from './channel-send-error.ts'

test('each channel send failure says why, with a fixed wording', () => {
  assert.equal(channel_send_error('offline'), 'Check your connection and try again.')
  assert.equal(channel_send_error('archived'), 'Restore the channel first.')
  assert.equal(channel_send_error('unconfirmed'), 'Check the chat before sending again.')
})

test('unconfirmed comes before offline: the server may already have the message', () => {
  assert.equal(channel_send_error_kind('Server accepted but unconfirmed'), 'unconfirmed')
  assert.equal(channel_send_error_kind('post not confirmed'), 'unconfirmed')
})

test('host failures map to the offline and archived explanations', () => {
  assert.equal(channel_send_error_kind('The computer is offline.'), 'offline')
  assert.equal(channel_send_error_kind('fetch failed: ECONNRESET'), 'offline')
  assert.equal(channel_send_error_kind('this channel is archived'), 'archived')
})

test('an unknown failure keeps its own text, and no error has no kind', () => {
  assert.equal(channel_send_error_kind('rate limited'), null)
  assert.equal(channel_send_error_kind(''), null)
})
