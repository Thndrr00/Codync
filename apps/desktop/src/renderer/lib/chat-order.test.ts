import assert from 'node:assert/strict'
import { test } from 'node:test'
import { chat_order, working_row_visible } from './chat-order.ts'

const row = (id: string, seq: number, createdAt = seq) => ({ id, seq, createdAt })

test('a reply whose sequence is lower than an appended row goes back under its prompt', () => {
  const prompt = row('prompt', 10)
  const older = row('older', 9)
  const reply = row('reply', 11)
  assert.deepEqual(chat_order([prompt, reply, older]).map((item) => item.id), ['older', 'prompt', 'reply'])
})

test('rows with the same sequence keep their times and arrival order', () => {
  const first = row('first', 10, 100)
  const second = row('second', 10, 90)
  const third = row('third', 10, 100)
  assert.deepEqual(chat_order([first, second, third]).map((item) => item.id), ['second', 'first', 'third'])
})

test('a local row still on its way stays at the end until the host names it', () => {
  const first = row('first', 1)
  const local = row('local', Number.MAX_SAFE_INTEGER)
  const second = row('second', 2)
  assert.deepEqual(chat_order([first, local, second]).map((item) => item.id), ['first', 'second', 'local'])
})

test('the working row leaves as soon as a final reply from this turn is on screen', () => {
  const startedAt = 1_000
  assert.equal(working_row_visible(true, { kind: 'agent', final: true, createdAt: 1_050 }, startedAt), false)
  assert.equal(working_row_visible(true, { kind: 'agent', final: true, createdAt: 1_000 }, startedAt), false)
})

test('a working bot with no answer yet, or with an older answer, keeps its row', () => {
  assert.equal(working_row_visible(true, { kind: 'user', createdAt: 1_050 }, 1_000), true)
  assert.equal(working_row_visible(true, { kind: 'agent', final: false, createdAt: 1_050 }, 1_000), true)
  assert.equal(working_row_visible(true, { kind: 'agent', final: true, createdAt: 900 }, 1_000), true)
  assert.equal(working_row_visible(true, { kind: 'agent', final: true, createdAt: 1_050 }, null), true)
  assert.equal(working_row_visible(false, { kind: 'user', createdAt: 1_050 }, 1_000), false)
  assert.equal(working_row_visible(true, null, 1_000), true)
})
