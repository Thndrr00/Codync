import assert from 'node:assert/strict'
import { test } from 'node:test'
import { MESSAGE_FOCUS_FRAMES, message_focus_step, reader_left_latest, reader_reached_end } from './chat-scroll.ts'

test('an upward move above the end is the reader leaving the newest message', () => {
  assert.equal(reader_left_latest({ moved: -80, atEnd: false, following: true, frameUnderPointer: false }), true)
  assert.equal(reader_left_latest({ moved: -1, atEnd: false, following: true, frameUnderPointer: false }), true)
})

test('an upward move to the bottom, or a programmatic move while reading history, does not count', () => {
  assert.equal(reader_left_latest({ moved: -80, atEnd: true, following: true, frameUnderPointer: false }), false)
  assert.equal(reader_left_latest({ moved: -80, atEnd: false, following: false, frameUnderPointer: false }), false)
  assert.equal(reader_left_latest({ moved: 80, atEnd: false, following: true, frameUnderPointer: false }), false)
})

test('a page frame under the pointer leaves the newest message even when the chat missed the wheel', () => {
  assert.equal(reader_left_latest({ moved: -80, atEnd: false, following: true, frameUnderPointer: true }), true)
  assert.equal(reader_left_latest({ moved: -80, atEnd: true, following: true, frameUnderPointer: true }), false)
})

test('following resumes at the end after a downward move, or with a page frame under the pointer', () => {
  assert.equal(reader_reached_end(40, true, false), true)
  assert.equal(reader_reached_end(40, false, false), false)
  assert.equal(reader_reached_end(0, true, true), true)
  assert.equal(reader_reached_end(0, true, false), false)
})

test('a message focus scrolls once, waits a few frames, then ends even when no row can appear', () => {
  assert.equal(message_focus_step(true, 0), 'scroll')
  assert.equal(message_focus_step(true, 99), 'scroll')
  assert.equal(message_focus_step(false, 0), 'wait')
  assert.equal(message_focus_step(false, MESSAGE_FOCUS_FRAMES - 1), 'wait')
  assert.equal(message_focus_step(false, MESSAGE_FOCUS_FRAMES), 'done')
  assert.equal(message_focus_step(false, MESSAGE_FOCUS_FRAMES + 10), 'done')
})
