/**
 * Where the caret goes after a composer action (OpenBot 0.73.0). Sending keeps it in the box so the
 * next message can be typed at once; a stop or call button leaves it where the person had it.
 */
export function composerFocusAfter(action: 'send' | 'stop' | 'interrupt' | 'call'): boolean {
  return action === 'send'
}
