/**
 * Reader intent in a long chat (OpenBot 0.81.3, `triage-17512` and `triage-18201`). A page shown
 * inside the chat keeps the wheel to its own frame, so the chat must recognize that the reader is
 * looking away from the newest message even when the event reached the transcript through a frame.
 * A focus on an old message happens once and then ends, whether or not the chat could draw its row.
 */

/** How many animation frames a message focus may wait for its row before it is considered done. */
export const MESSAGE_FOCUS_FRAMES = 4

export interface ReaderScroll {
  /** The transcript's scrollTop change, positive downward. */
  moved: number
  /** Whether the transcript is at its bottom right now. */
  atEnd: boolean
  /** Whether the chat is following the latest message. */
  following: boolean
  /** Whether a page frame inside the chat is under the pointer or has focus. */
  frameUnderPointer: boolean
}

/**
 * Whether the reader left the newest message. The chat itself only moves down while it follows,
 * so an upward move that ends above the bottom is the reader's. A page frame under the pointer is
 * enough even if the chat never saw the wheel event, but only while the chat was following: a
 * programmatic focus or unread divider must not turn following off on its own.
 */
export function reader_left_latest(scroll: ReaderScroll): boolean {
  if (scroll.moved >= 0 || scroll.atEnd) return false
  return scroll.following || scroll.frameUnderPointer
}

/** Whether a downward move (or a page frame at the end) lets the chat follow the newest again. */
export function reader_reached_end(moved: number, atEnd: boolean, frameUnderPointer: boolean): boolean {
  return atEnd && (moved > 0 || frameUnderPointer)
}

export type MessageFocusStep = 'scroll' | 'wait' | 'done'

/**
 * What a focus on an old message does in this frame. A visible row is scrolled to once. A missing
 * row waits a few frames for virtualized rows or a history page; then the request is done even if
 * the chat can never show it (a question with no answer draws no row), so later messages never
 * pull the chat back to it.
 */
export function message_focus_step(found: boolean, attempts: number): MessageFocusStep {
  if (found) return 'scroll'
  return attempts >= MESSAGE_FOCUS_FRAMES ? 'done' : 'wait'
}
