/**
 * The height of an agent's thread card (OpenBot 0.81.3, `scrollable-thread-list`). The list can
 * grow with its threads, but never past the window: the card stops at 480 px, and at the window's
 * bottom edge minus a small gap on a short window. "New thread" stays above the scrolling list.
 */
export const THREAD_CARD_MAX_HEIGHT = 480
export const THREAD_CARD_VIEWPORT_GAP = 16

/** The tallest the card may be for a window `viewportHeight` tall; never so small it is unusable. */
export function thread_card_max_height(viewportHeight: number): number {
  const viewport = Number.isFinite(viewportHeight) && viewportHeight > 0
    ? Math.floor(viewportHeight)
    : THREAD_CARD_MAX_HEIGHT + THREAD_CARD_VIEWPORT_GAP
  return Math.max(120, Math.min(THREAD_CARD_MAX_HEIGHT, viewport - THREAD_CARD_VIEWPORT_GAP))
}
