import { app, screen } from 'electron'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { storedBounds, usableBounds, type Bounds } from './window-bounds'

/**
 * Keeps a page window's size and place between runs in one small file: a person who sizes a
 * service window to their screen should not size it again every time. A failed read or write
 * leaves the default size rather than interrupting them.
 */

function file(): string {
  return join(app.getPath('userData'), 'window-bounds.json')
}

function read(): Record<string, Bounds> {
  try {
    return JSON.parse(readFileSync(file(), 'utf8')) as Record<string, Bounds>
  } catch {
    return {}
  }
}

/** The bounds kept for a window, if a screen still shows them. */
export function restoreBounds(key: string): Bounds | null {
  return usableBounds(read()[key] ?? null, screen.getAllDisplays().map((display) => display.bounds))
}

/** Keeps a window's bounds for next time. */
export function rememberBounds(key: string, bounds: Bounds) {
  try {
    const all = read()
    all[key] = storedBounds(bounds)
    writeFileSync(file(), JSON.stringify(all))
  } catch {
    // A read-only profile keeps the default size: not worth interrupting the person over.
  }
}
