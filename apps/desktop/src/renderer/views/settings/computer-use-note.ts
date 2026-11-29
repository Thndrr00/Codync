/**
 * OpenBot 15424: "Computer Use isn't ready" is useless when one grant is missing. The host's
 * screen state is enough to name the grant, and the row's existing Open action goes to Computer
 * access. Pure: no system prompt, no address and no display name leave this function.
 */

import type { ScreenState } from '@shared/models'

export type UnreadyKind = 'capture' | 'input' | 'portal'

export interface UnreadyNote {
  kind: UnreadyKind
  note: string
}

export function unreadyPermission(screen: ScreenState | null): UnreadyNote | null {
  if (!screen || !screen.enabled || !screen.connected) return null
  if (!screen.capture) {
    return screen.platform === 'linux'
      ? { kind: 'portal', note: 'The desktop portal is not connected. Open Computer access to connect it.' }
      : { kind: 'capture', note: 'Screen recording is not allowed. Open Computer access to grant it.' }
  }
  if (!screen.input) return { kind: 'input', note: 'Input control is not allowed. Open Computer access to grant it.' }
  return null
}
