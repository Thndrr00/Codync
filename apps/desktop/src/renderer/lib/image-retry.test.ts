import assert from 'node:assert/strict'
import { test } from 'node:test'
import {
  IMAGE_RETRY_DELAYS_MS,
  IMAGE_UNAVAILABLE_AFTER_MS,
  image_retry_delay,
  image_retry_total_ms,
  image_retrying,
} from './image-retry.ts'

test('a failed picture waits 1 s, 3 s and 10 s before each retry', () => {
  assert.deepEqual([0, 1, 2].map(image_retry_delay), [...IMAGE_RETRY_DELAYS_MS])
})

test('a picture with no try left is unavailable, and an invalid attempt has no schedule', () => {
  assert.equal(image_retry_delay(IMAGE_RETRY_DELAYS_MS.length), null)
  for (const attempt of [-1, 0.5, Number.NaN, Number.POSITIVE_INFINITY]) assert.equal(image_retry_delay(attempt), null, String(attempt))
})

test('the retries stay under the 15 second unavailable promise', () => {
  assert.equal(image_retry_total_ms(), 14_000)
  assert.ok(image_retry_total_ms() < IMAGE_UNAVAILABLE_AFTER_MS)
})

test('image_retrying is true until every retry has been used', () => {
  assert.equal(image_retrying(0), true)
  assert.equal(image_retrying(IMAGE_RETRY_DELAYS_MS.length - 1), true)
  assert.equal(image_retrying(IMAGE_RETRY_DELAYS_MS.length), false)
  assert.equal(image_retrying(IMAGE_RETRY_DELAYS_MS.length + 3), false)
})
