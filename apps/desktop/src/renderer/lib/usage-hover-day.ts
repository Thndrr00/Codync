/**
 * The day under the pointer in a daily bar chart. `bars` holds one value per day and `bar_width` is
 * the pitch (a bar plus its gap), so moving inside a bar keeps the same day and crossing a pitch
 * changes it. `start_x` is the left edge of the first bar. The caller recomputes this on every
 * pointer move, so a tooltip that entered on one day follows the pointer to the next one.
 */
export function usage_hover_day(
  pointer_x: number,
  bars: readonly unknown[],
  start_x: number,
  bar_width: number,
): number | null {
  if (!Number.isFinite(pointer_x) || !Number.isFinite(start_x) || !Number.isFinite(bar_width)) return null
  if (bar_width <= 0 || bars.length === 0) return null
  const offset = pointer_x - start_x
  if (offset < 0 || offset >= bar_width * bars.length) return null
  return Math.min(bars.length - 1, Math.max(0, Math.floor(offset / bar_width)))
}
