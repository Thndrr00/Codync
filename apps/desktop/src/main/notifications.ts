import { Notification } from 'electron'
import type { AppNotification, WindowCommand } from '../shared/ipc'

/**
 * A native notification for a bot that needs the person while Codync is not focused.
 * The buttons answer an approval straight from the system card; both paths come back
 * through the same window commands the tray uses.
 */
export function showAppNotification(notification: AppNotification, send: (command: WindowCommand, show?: boolean) => void) {
  if (!Notification.isSupported()) return
  const options = notification.options ?? []
  // Windows and Linux ignore actions on some desktop environments; the click still opens
  // the chat, which is why the action list is additive.
  const note = new Notification({
    title: notification.title,
    body: notification.body,
    actions: options.map((option) => ({ type: 'button', text: option.title })),
    closeButtonText: 'Dismiss',
  })
  note.on('click', () => send({ kind: 'openBot', ref: notification.ref }))
  note.on('action', (_event, index) => {
    const option = options[index]
    if (option) send({ kind: 'respondPermission', ref: notification.ref, entryId: option.entryId, optionId: option.optionId }, false)
    else send({ kind: 'openBot', ref: notification.ref })
  })
  note.show()
}
