import assert from 'node:assert/strict'
import { test } from 'node:test'
import { mapLimit } from './map-limit.ts'

test('every item is mapped, in the order it was given', async () => {
  const out = await mapLimit([1, 2, 3, 4, 5], 2, async (n) => n * 10)
  assert.deepEqual(out, [10, 20, 30, 40, 50])
})

test('never more than the limit run at once', async () => {
  let running = 0
  let most = 0
  await mapLimit([1, 2, 3, 4, 5, 6, 7], 3, async (n) => {
    running += 1
    most = Math.max(most, running)
    await new Promise((resolve) => setTimeout(resolve, 5))
    running -= 1
    return n
  })
  assert.equal(most, 3)
})

test('a limit above the number of items, or an empty list, is fine', async () => {
  assert.deepEqual(await mapLimit([1], 8, async (n) => n), [1])
  assert.deepEqual(await mapLimit([], 4, async (n) => n), [])
})

test('a failing task rejects the whole batch, as Promise.all would', async () => {
  await assert.rejects(
    mapLimit([1, 2, 3], 2, async (n) => {
      if (n === 2) throw new Error('no')
      return n
    }),
    /no/,
  )
})
