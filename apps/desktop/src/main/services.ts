import { BrowserWindow, ipcMain } from 'electron'
import { SERVICES } from '../shared/services'
import type { ServicesState } from '../shared/models'
import type { HostController } from './host-controller'
import { serviceLinkId } from './service-link'
import { localPage } from './web-address'
import { lockDashboard, lockNavigation, pageWindow } from './web-window'

/**
 * The user's own web services, each in a window of Codync, beside n8n's editor. They need their own
 * databases, so the host doesn't run them: it keeps the address of each, and these windows show them.
 * Navigation stays inside each service's origin. The list itself is shared with the rail and Settings.
 */

/** One open page: the window, the origin it is locked to, and the session it was opened with. */
interface OpenPage {
  window: BrowserWindow
  origin: string
  partition: string
}

const pages = new Map<string, OpenPage>()
/** Catalog engine dashboards, by address, so a second click focuses the window already open. */
const dashboards = new Map<string, BrowserWindow>()

let chatAllowed: (() => BrowserWindow | null) | null = null
/** Opens a service by id once the IPC side is registered, for a `codync://services/<id>` link. */
let linkOpener: ((id: string) => Promise<unknown>) | null = null

/** A `codync://services/<id>` link opens that service's window; false when it isn't one. */
export function openServiceLink(url: string): boolean {
  const id = serviceLinkId(url)
  if (!id || !linkOpener) return false
  void linkOpener(id)
  return true
}

/** Only the chat window, and only its top document, may ask for a page to open. */
function requireChat(event: Electron.IpcMainInvokeEvent, refusal: string) {
  const chat = chatAllowed?.()
  if (!chat || chat.isDestroyed() || event.sender !== chat.webContents ||
      event.senderFrame !== chat.webContents.mainFrame) {
    throw new Error(refusal)
  }
}

export function registerServices(host: HostController, chatWindow: () => BrowserWindow | null) {
  chatAllowed = chatWindow
  /** Each service's address; null while this computer's host isn't answering. */
  async function status(): Promise<ServicesState | null> {
    if (!host.local) return null
    try {
      return await host.call<ServicesState>('servicesStatus')
    } catch {
      return null
    }
  }

  /** Opens a service's window on its address; `noAddress` when it has none yet (Settings asks for one). */
  async function open(id: string): Promise<'opened' | 'noAddress' | 'offline'> {
    const service = SERVICES.find((s) => s.id === id)
    if (!service) throw new Error('Unknown service.')
    const current = await status()
    if (!current) return 'offline'
    const entry = current.services?.[id] ?? null
    const url = entry?.url ?? null
    if (!url) return 'noAddress'
    const partition = entry?.auth === 'app' ? '' : `persist:service-${id}`
    const existing = pages.get(id)
    if (existing && !existing.window.isDestroyed() && existing.partition === partition) {
      existing.window.show()
      existing.window.focus()
      if (existing.window.webContents.getURL() !== url) await existing.window.loadURL(url)
      return 'opened'
    }
    // The other session was chosen meanwhile: the window starts again with this one.
    if (existing && !existing.window.isDestroyed()) existing.window.destroy()
    const window = pageWindow({ title: service.title, partition, remember: `service:${id}` })
    const origin = new URL(url).origin
    lockNavigation(window, origin)
    pages.set(id, { window, origin, partition })
    window.on('closed', () => pages.delete(id))
    try {
      await window.loadURL(url)
    } catch {
      // The window stays, showing what its own page said; the rail can ask again.
      return 'offline'
    }
    return 'opened'
  }

  ipcMain.handle('services:open', (event, id: unknown) => {
    requireChat(event, 'This window cannot open a service.')
    if (typeof id !== 'string' || !SERVICES.some((s) => s.id === id)) throw new Error('Unknown service.')
    return open(id)
  })

  // A link from outside (a bookmark, another app) opens the same window.
  linkOpener = (id: string) => open(id)

  /**
   * A catalog engine's own dashboard (Qdrant's, Meilisearch's…) opens like a service, in a window of
   * Codync. Only this computer's loopback: the address comes from the host's engine state.
   */
  function openDashboard(value: unknown, title: unknown): boolean {
    if (typeof value !== 'string' || typeof title !== 'string') throw new Error('A dashboard needs an address.')
    const url = localPage(value)
    if (!url) throw new Error('A dashboard opens only on this computer.')
    const key = url.toString()
    const existing = dashboards.get(key)
    if (existing && !existing.isDestroyed()) {
      existing.show()
      existing.focus()
      return true
    }
    const window = pageWindow({
      title,
      width: 1100,
      height: 760,
      minWidth: 640,
      minHeight: 420,
      remember: `dashboard:${url.host}`,
    })
    lockDashboard(window)
    window.on('closed', () => dashboards.delete(key))
    window.loadURL(key).catch(() => {
      // Nothing answered there: leave no window pretending to be the dashboard.
      dashboards.delete(key)
      if (!window.isDestroyed()) window.destroy()
    })
    dashboards.set(key, window)
    return true
  }

  ipcMain.handle('toolbox:open', (event, url: unknown, title: unknown) => {
    requireChat(event, 'This window cannot open a dashboard.')
    return openDashboard(url, title)
  })
}
