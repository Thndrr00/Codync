/**
 * Keyboard shortcuts inside a page window (a service or an engine dashboard). They have no menu of
 * their own, so these are the only keys that reach the page besides its own. Kept pure so what a
 * key does is a test rather than a guess.
 */

export type PageAction = 'reload' | 'back' | 'forward' | 'zoomIn' | 'zoomOut' | 'zoomReset'

export interface PageKey {
  type: string
  key: string
  meta: boolean
  control: boolean
  alt: boolean
}

/**
 * The action a key asks for, or null. On a Mac the command key is the modifier, elsewhere control;
 * back and forward also accept the browser's Alt+Left/Right.
 */
export function pageShortcut(input: PageKey, platform: string): PageAction | null {
  if (input.type !== 'keyDown') return null
  const command = platform === 'darwin' ? input.meta : input.control
  const key = input.key.toLowerCase()

  if (input.alt && !command) {
    if (key === 'arrowleft') return 'back'
    if (key === 'arrowright') return 'forward'
    return null
  }
  if (!command) return null
  switch (key) {
    case 'r':
      return 'reload'
    case '[':
      return 'back'
    case ']':
      return 'forward'
    case '+':
    case '=':
      return 'zoomIn'
    case '-':
      return 'zoomOut'
    case '0':
      return 'zoomReset'
    default:
      return null
  }
}
