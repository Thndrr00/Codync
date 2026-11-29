import { BrowserWindow, ipcMain, nativeTheme, shell } from 'electron'
import { join } from 'node:path'
import type { ServicesState } from '../shared/models'
import type { HostController } from './host-controller'

/**
 * The user's own web services, each in a window of Codync, beside n8n's editor. They need their own
 * databases, so the host doesn't run them: it keeps the address of each, and these windows show them.
 * Navigation stays inside each service's origin.
 */
export const SERVICES: { id: string; title: string }[] = [
  { id: 'penpot', title: 'Penpot' },
  { id: 'gitea', title: 'Gitea' },
  { id: 'forgejo', title: 'Forgejo' },
  { id: 'karakeep', title: 'Karakeep' },
  { id: 'outline', title: 'Outline' },
  { id: 'vaultwarden', title: 'Vaultwarden' },
  { id: 'immich', title: 'Immich' },
  { id: 'uptime-kuma', title: 'Uptime Kuma' },
  { id: 'linkding', title: 'Linkding' },
  { id: 'grafana', title: 'Grafana' },
  { id: 'mealie', title: 'Mealie' },
  { id: 'umami', title: 'Umami' },
  { id: 'paperless', title: 'Paperless-ngx' },
  { id: 'jellyfin', title: 'Jellyfin' },
]

const windows = new Map<string, BrowserWindow>()
const origins = new Map<string, string>()
/** The session each window was opened with: `''` is the app's own, otherwise a partition of its own. */
const partitions = new Map<string, string>()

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

  /** Opens a service's window on its address; false when it has none yet (Settings asks for one). */
  async function open(id: string): Promise<boolean> {
    const service = SERVICES.find((s) => s.id === id)
    if (!service) throw new Error('Unknown service.')
    const s = await status()
    const entry = s?.services?.[id] ?? null
    const url = entry?.url ?? null
    if (!url) return false
    const partition = entry?.auth === 'app' ? '' : `persist:service-${id}`
    origins.set(id, new URL(url).origin)
    const existing = windows.get(id)
    if (existing && !existing.isDestroyed() && partitions.get(id) === partition) {
      existing.show()
      existing.focus()
      if (existing.webContents.getURL() !== url) await existing.loadURL(url)
      return true
    }
    // The other session was chosen meanwhile: the window starts again with this one.
    if (existing && !existing.isDestroyed()) existing.destroy()
    const window = createWindow(id, service.title, partition)
    if (window.isDestroyed()) return false
    await window.loadURL(url)
    return true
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
}
