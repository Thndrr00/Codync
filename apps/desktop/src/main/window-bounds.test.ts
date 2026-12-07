import assert from 'node:assert/strict'
import { test } from 'node:test'
import { storedBounds, usableBounds } from './window-bounds.ts'

const laptop = { x: 0, y: 0, width: 1440, height: 900 }
const second = { x: 1440, y: 0, width: 1920, height: 1080 }

test('no saved bounds means the default size', () => {
  assert.equal(usableBounds(null, [laptop]), null)
})

test('a window that still fits opens where it was', () => {
  const saved = { x: 120, y: 80, width: 1000, height: 700 }
  assert.deepEqual(usableBounds(saved, [laptop]), saved)
})

test('a window from a monitor that is gone keeps its size but not its place', () => {
  // Sized on the second screen, opened after it was unplugged.
  const saved = { x: 1700, y: 100, width: 1200, height: 800 }
  assert.deepEqual(usableBounds(saved, [laptop]), { x: 0, y: 0, width: 1200, height: 800 })
})

test('a sliver left on a screen is not enough to recover a window', () => {
  // Twenty pixels of the window show on the laptop: it would be undraggable.
  const saved = { x: 1420, y: 100, width: 900, height: 700 }
  assert.deepEqual(usableBounds(saved, [laptop]), { x: 0, y: 0, width: 900, height: 700 })
  // A real overlap (a window straddling both screens) is kept as it was.
  assert.deepEqual(usableBounds({ x: 1300, y: 100, width: 900, height: 700 }, [laptop, second]), {
    x: 1300,
    y: 100,
    width: 900,
    height: 700,
  })
})

test('a size below what the window needs is raised, and nothing is fractional', () => {
  assert.deepEqual(usableBounds({ x: 10, y: 10, width: 120, height: 90 }, [laptop]), {
    x: 10,
    y: 10,
    width: 480,
    height: 320,
  })
  assert.deepEqual(usableBounds({ x: 10.4, y: 10.6, width: 999.5, height: 700.2 }, [laptop]), {
    x: 10,
    y: 11,
    width: 1000,
    height: 700,
  })
})

test('a file that says nonsense is ignored', () => {
  assert.equal(usableBounds({ x: 10, y: 10, width: NaN, height: 700 }, [laptop]), null)
  // A place that is not a number keeps the size and lets the platform centre it.
  assert.deepEqual(usableBounds({ x: NaN, y: NaN, width: 900, height: 700 }, [laptop]), {
    x: 0,
    y: 0,
    width: 900,
    height: 700,
  })
})

test('what is stored is whole pixels', () => {
  assert.deepEqual(storedBounds({ x: 10.4, y: 10.6, width: 999.5, height: 700.2 }), {
    x: 10,
    y: 11,
    width: 1000,
    height: 700,
  })
})
