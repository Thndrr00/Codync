/**
 * The connection circles on a zoomed-out workflow canvas keep a usable size (OpenBot 0.79.0):
 * full size from 50% zoom up, twice as big at 25%. The canvas view owns the zoom transform; this is
 * only the size multiplier it should apply to each circle.
 */
export function connectionCircleSize(zoom: number, base = 6): number {
  if (!Number.isFinite(zoom) || zoom <= 0) return base
  if (zoom >= 0.5) return base
  return base * Math.min(2, 0.5 / zoom)
}
