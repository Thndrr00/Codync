import assert from 'node:assert/strict'
import { test } from 'node:test'
import { THREAD_CARD_MAX_HEIGHT, THREAD_CARD_VIEWPORT_GAP, thread_card_max_height } from './thread-card.ts'

test('a tall window stops the thread card at its own maximum', () => {
  assert.equal(thread_card_max_height(1200), THREAD_CARD_MAX_HEIGHT)
  assert.equal(thread_card_max_height(496), THREAD_CARD_MAX_HEIGHT)
})

test('a short window keeps the card inside its bottom edge', () => {
  assert.equal(thread_card_max_height(400), 400 - THREAD_CARD_VIEWPORT_GAP)
  assert.equal(thread_card_max_height(300.8), 300 - THREAD_CARD_VIEWPORT_GAP)
})

test('the card stays usable when the window is tiny or its height is unknown', () => {
  assert.equal(thread_card_max_height(80), 120)
  assert.equal(thread_card_max_height(0), THREAD_CARD_MAX_HEIGHT)
  assert.equal(thread_card_max_height(Number.NaN), THREAD_CARD_MAX_HEIGHT)
})
