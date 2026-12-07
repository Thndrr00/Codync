import { app, screen } from 'electron'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { storedBounds, usableBounds, type Bounds } from './window-bounds'

/**
 * Keeps a page window's size, place and text size between runs in one small file: a person who
 * sizes a service window to their screen should not size it again every time. A failed read or
 * write leaves the defaults rather than interrupting them.
 */

interface Kept {
  bounds?: Record<string, Bounds>
  zoom?: Record<string, number>
}

function file(): string {
  return join(app.getPath('userData'), 'window-bounds.json')
}

function read(): Kept {
  try {
    const parsed = JSON.parse(readFileSync(file(), 'utf8')) as Kept
    return { bounds: parsed.bounds ?? {}, zoom: parsed.zoom ?? {} }
  } catch {
    return { bounds: {}, zoom: {} }
  }
}

function write(data: Kept) {
  try {
    writeFileSync(file(), JSON.stringify(data))
  } catch {
    // A read-only profile keeps the default size: not worth interrupting the person over.
  }
}

/** The bounds kept for a window, if a screen still shows them. */
export function restoreBounds(key: string): Bounds | null {
  return usableBounds(read().bounds?.[key] ?? null, screen.getAllDisplays().map((display) => display.bounds))
}

/** Keeps a window's bounds for next time. */
export function rememberBounds(key: string, bounds: Bounds) {
  const data = read()
  data.bounds = { ...data.bounds, [key]: storedBounds(bounds) }
  write(data)
}

/** The text size kept for a window, between -3 and 3 as Electron counts it; 0 when none. */
export function restoreZoom(key: string): number {
  const level = read().zoom?.[key]
  return typeof level === 'number' && Number.isFinite(level) ? Math.max(-3, Math.min(3, level)) : 0
}

/** Keeps a window's text size. */
export function rememberZoom(key: string, level: number) {
  const data = read()
  data.zoom = { ...data.zoom, [key]: Math.max(-3, Math.min(3, level)) }
  write(data)
}
