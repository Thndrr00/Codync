/**
 * A page window's size and place, kept between runs: a person who sizes a service window to their
 * screen should not size it again every time. The rules are pure so they can be tested without
 * starting Electron.
 */

export interface Bounds {
  x: number
  y: number
  width: number
  height: number
}

export interface DisplayBox {
  x: number
  y: number
  width: number
  height: number
}

const MIN_WIDTH = 480
const MIN_HEIGHT = 320

/** How much of the window must land on a display for it to be worth restoring. */
const VISIBLE = 64

/**
 * The bounds to restore, kept on a screen that still exists. A window from a monitor that is gone
 * would open where nobody can reach it, so only the size survives, centred by the platform.
 */
export function usableBounds(saved: Bounds | null, displays: DisplayBox[]): Bounds | null {
  if (!saved) return null
  if (!Number.isFinite(saved.width) || !Number.isFinite(saved.height)) return null
  const width = Math.max(MIN_WIDTH, Math.round(saved.width))
  const height = Math.max(MIN_HEIGHT, Math.round(saved.height))
  if (!Number.isFinite(saved.x) || !Number.isFinite(saved.y)) return { x: 0, y: 0, width, height }
  const onScreen = displays.some((display) => {
    const overlapX = Math.min(saved.x + width, display.x + display.width) - Math.max(saved.x, display.x)
    const overlapY = Math.min(saved.y + height, display.y + display.height) - Math.max(saved.y, display.y)
    return overlapX >= VISIBLE && overlapY >= VISIBLE
  })
  // No screen holds it: the size is still useful, the place is not.
  return onScreen ? { x: Math.round(saved.x), y: Math.round(saved.y), width, height } : { x: 0, y: 0, width, height }
}

/** What is written to disk: whole pixels, so the file stays readable and small. */
export function storedBounds(bounds: Bounds): Bounds {
  return {
    x: Math.round(bounds.x),
    y: Math.round(bounds.y),
    width: Math.round(bounds.width),
    height: Math.round(bounds.height),
  }
}
