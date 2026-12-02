import { BrowserWindow, ipcMain, nativeTheme, shell } from 'electron'
import { join } from 'node:path'
import { SERVICES } from '../shared/services'
import type { ServicesState } from '../shared/models'
import type { HostController } from './host-controller'

/**
 * The user's own web services, each in a window of Codync, beside n8n's editor. They need their own
 * databases, so the host doesn't run them: it keeps the address of each, and these windows show them.
 * Navigation stays inside each service's origin. The list itself is shared with the rail and Settings.
 */

const windows = new Map<string, BrowserWindow>()
const origins = new Map<string, string>()
/** The session each window was opened with: `''` is the app's own, otherwise a partition of its own. */
const partitions = new Map<string, string>()
/** Catalog engine dashboards, by address, so a second click focuses the window already open. */
const dashboards = new Map<string, BrowserWindow>()

let chatAllowed: (() => BrowserWindow | null) | null = null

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

  function allowed(id: string, destination: string): boolean {
    const origin = origins.get(id)
    if (!origin) return true
    try {
      return new URL(destination).origin === origin
    } catch {
      return false
    }
  }

  function createWindow(id: string, title: string, partition: string) {
    const window = new BrowserWindow({
      width: 1280,
      height: 820,
      minWidth: 720,
      minHeight: 480,
      title,
      show: false,
      backgroundColor: nativeTheme.shouldUseDarkColors ? '#0A0A0A' : '#FFFFFF',
      webPreferences: {
        preload: join(__dirname, '../preload/index.js'), sandbox: true, contextIsolation: true,
        nodeIntegration: false, webSecurity: true,
        // A session of its own keeps that service's sign-in apart from the app's, and remembers it.
        ...(partition ? { partition } : {}),
      },
    })
    window.on('ready-to-show', () => window.show())
    window.on('closed', () => {
      windows.delete(id)
      origins.delete(id)
      partitions.delete(id)
    })
    window.webContents.setIgnoreMenuShortcuts(true)
    // Links inside the service (its docs, its help) go to the system browser.
    window.webContents.setWindowOpenHandler(({ url }) => {
      if (/^https?:/i.test(url)) void shell.openExternal(url)
      return { action: 'deny' }
    })
    // The first load is ours: it may follow the service's own redirects (a canonical host, a
    // sign-in). Once loaded, navigation stays inside the address's origin.
    let loaded = false
    window.webContents.on('did-finish-load', () => {
      loaded = true
    })
    window.webContents.on('will-navigate', (event, destination) => {
      if (loaded && !allowed(id, destination)) event.preventDefault()
    })
    window.webContents.on('will-redirect', (event, destination) => {
      if (loaded && !allowed(id, destination)) event.preventDefault()
    })
    // The taskbar keeps the service's name while it sets its own document title.
    window.webContents.on('page-title-updated', (event) => event.preventDefault())
    windows.set(id, window)
    partitions.set(id, partition)
    return window
  }

  /** Opens a service's window on its address; `noAddress` when it has none yet (Settings asks for one). */
  async function open(id: string): Promise<'opened' | 'noAddress' | 'offline'> {
    const service = SERVICES.find((s) => s.id === id)
    if (!service) throw new Error('Unknown service.')
    const s = await status()
    if (!s) return 'offline'
    const entry = s.services?.[id] ?? null
    const url = entry?.url ?? null
    if (!url) return 'noAddress'
    const partition = entry?.auth === 'app' ? '' : `persist:service-${id}`
    origins.set(id, new URL(url).origin)
    const existing = windows.get(id)
    if (existing && !existing.isDestroyed() && partitions.get(id) === partition) {
      existing.show()
      existing.focus()
      if (existing.webContents.getURL() !== url) await existing.loadURL(url)
      return 'opened'
    }
    // The other session was chosen meanwhile: the window starts again with this one.
    if (existing && !existing.isDestroyed()) existing.destroy()
    const window = createWindow(id, service.title, partition)
    if (window.isDestroyed()) return 'offline'
    await window.loadURL(url)
    return 'opened'
  }

  ipcMain.handle('services:open', (event, id: unknown) => {
    const chat = chatAllowed?.()
    if (!chat || chat.isDestroyed() || event.sender !== chat.webContents ||
        event.senderFrame !== chat.webContents.mainFrame) {
      throw new Error('This window cannot open a service.')
    }
    if (typeof id !== 'string' || !SERVICES.some((s) => s.id === id)) throw new Error('Unknown service.')
    return open(id)
  })

  /**
   * A catalog engine's own dashboard (Qdrant's, Meilisearch's…) opens like a service, in a window of
   * Codync. Only this computer's loopback: the address comes from the host's engine state.
   */
  function openDashboard(value: unknown, title: unknown): boolean {
    if (typeof value !== 'string' || typeof title !== 'string') throw new Error('A dashboard needs an address.')
    let url: URL
    try {
      url = new URL(value)
    } catch {
      throw new Error('A dashboard needs an address.')
    }
    if (url.protocol !== 'http:' && url.protocol !== 'https:') throw new Error('Only a web dashboard opens here.')
    if (!['127.0.0.1', 'localhost', '[::1]'].includes(url.hostname)) {
      throw new Error('A dashboard opens only on this computer.')
    }
    const key = url.toString()
    const existing = dashboards.get(key)
    if (existing && !existing.isDestroyed()) {
      existing.show()
      existing.focus()
      return true
    }
    const window = new BrowserWindow({
      width: 1100,
      height: 760,
      minWidth: 640,
      minHeight: 420,
      title,
      show: false,
      backgroundColor: nativeTheme.shouldUseDarkColors ? '#0A0A0A' : '#FFFFFF',
      webPreferences: {
        preload: join(__dirname, '../preload/index.js'), sandbox: true, contextIsolation: true,
        nodeIntegration: false, webSecurity: true,
      },
    })
    window.on('ready-to-show', () => window.show())
    window.on('closed', () => dashboards.delete(key))
    window.webContents.setIgnoreMenuShortcuts(true)
    // A link out of the dashboard (its docs, its help) goes to the system browser.
    window.webContents.setWindowOpenHandler(({ url: target }) => {
      if (/^https?:/i.test(target)) void shell.openExternal(target)
      return { action: 'deny' }
    })
    // The dashboard keeps its own pages; anything that leaves its host goes to the browser instead.
    window.webContents.on('will-navigate', (event, target) => {
      try {
        if (new URL(target).hostname !== url.hostname) event.preventDefault()
      } catch {
        event.preventDefault()
      }
    })
    window.webContents.on('page-title-updated', (event) => event.preventDefault())
    void window.loadURL(key)
    dashboards.set(key, window)
    return true
  }

  ipcMain.handle('toolbox:open', (event, url: unknown, title: unknown) => {
    const chat = chatAllowed?.()
    if (!chat || chat.isDestroyed() || event.sender !== chat.webContents ||
        event.senderFrame !== chat.webContents.mainFrame) {
      throw new Error('This window cannot open a dashboard.')
    }
    return openDashboard(url, title)
  })
}
