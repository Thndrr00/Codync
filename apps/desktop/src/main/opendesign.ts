import { app, BrowserWindow, Menu, dialog, ipcMain, nativeTheme, session, shell, type Session } from 'electron'
import { readFile, writeFile } from 'node:fs/promises'
import { isAbsolute, join, relative, sep } from 'node:path'
import type { DesignStudio, DesignStudioStatus, OfflineArtifactPage, OpenDesignState } from '../shared/design'
import type { WindowCommand } from '../shared/ipc'
import type { HostController } from './host-controller'

/**
 * The OpenDesign window: the OpenDesign daemon's own web UI inside a window of Codync. The host
 * decides which daemon it is: the studio Codync runs (started with the host, `openDesignStatus`)
 * when it's on, else the person's own connection from Settings. `designStudio` hands this process
 * the address and token; this module only decides what the window displays.
 */
let window: BrowserWindow | null = null
/** Set once the UI is loaded: navigation stays inside the daemon. */
let studioOrigin: string | null = null
/** The token every request to the daemon's origin carries; null while the start page shows. */
let studioToken: string | null = null
/** This window's own session, so its cookies and requests never mix with the chat window's. */
let studioSession: Session | null = null
/** The last artifact page opened in the studio window, for `studioOffline`. */
let cachedPage: OfflineArtifactPage | null = null

/** Whether `url` belongs to `origin`, a loopback daemon's. */
function sameOrigin(url: string, origin: string): boolean {
  try {
    return new URL(url).origin === origin
  } catch {
    return false
  }
}

export function registerOpenDesign(
  host: HostController,
  rendererURL: (page: string) => string,
  chatWindow: () => BrowserWindow | null,
  openSettings: () => void,
) {
  const chatLocation = new URL(rendererURL('chat'))
  const pageLocation = new URL(rendererURL('opendesign'))

  /** The host's view of the daemon, token included: only this process ever reads it. */
  async function connection(): Promise<DesignStudio | null> {
    if (!host.local) return null
    try {
      return await host.call<DesignStudio>('designStudio')
    } catch {
      return null
    }
  }

  /** The managed studio's state: its data folder is what Import to Codync picks files from. */
  async function studioState(): Promise<OpenDesignState | null> {
    if (!host.local) return null
    try {
      return await host.call<OpenDesignState>('openDesignStatus')
    } catch {
      return null
    }
  }

  /** Where the cached page lives across a restart of the app. */
  const offlineFile = () => join(app.getPath('userData'), 'opendesign-offline.json')

  /**
   * Keeps the artifact a deep link opened, so the start page can show it when the daemon goes away.
   * The host owns the artifact's HTML; this process only needs its bytes for the cached page.
   */
  async function cacheArtifact(botId: string, artifactId: string) {
    try {
      const answer = await host.call<{ data?: string; artifact?: { title?: string } }>(
        'readArtifact',
        { botId, artifactId },
        30_000,
      )
      if (typeof answer?.data !== 'string' || !answer.data) return
      const html = Buffer.from(answer.data, 'base64').toString('utf8')
      if (!html) return
      cachedPage = { title: answer.artifact?.title ?? 'Last artifact', html }
      await writeFile(offlineFile(), JSON.stringify(cachedPage), 'utf8').catch(() => {})
    } catch {
      // No cached copy is better than a wrong one; the start page keeps its normal message.
    }
  }

  async function offlinePage(): Promise<OfflineArtifactPage | null> {
    if (cachedPage) return cachedPage
    try {
      const saved = JSON.parse(await readFile(offlineFile(), 'utf8')) as OfflineArtifactPage
      if (saved && typeof saved.title === 'string' && typeof saved.html === 'string') {
        cachedPage = saved
        return saved
      }
    } catch {}
    return null
  }

  /**
   * "Import to Codync" in the studio window: picks one HTML file inside a project and asks the chat
   * window to publish it as an artifact in the bot it has selected. The studio's own UI is another
   * origin, so this is the window's menu, not a page control.
   */
  async function importToCodync(win: BrowserWindow) {
    const state = await studioState()
    if (!state || state.state !== 'running' || !state.dataPath) {
      void dialog.showMessageBox(win, {
        message: "The OpenDesign studio Codync runs isn't ready.",
        detail: 'Start it in Settings → OpenDesign, then try Import to Codync again.',
      })
      return
    }
    const projects = join(state.dataPath, 'projects')
    const picked = await dialog.showOpenDialog(win, {
      defaultPath: projects,
      properties: ['openFile'],
      filters: [{ name: 'HTML', extensions: ['html', 'htm'] }],
    })
    if (picked.canceled || !picked.filePaths[0]) return
    const file = picked.filePaths[0]
    const inside = relative(projects, file)
    const parts = inside.split(sep)
    if (isAbsolute(inside) || inside.startsWith('..') || parts.length < 2) {
      void dialog.showMessageBox(win, {
        message: 'Pick a file inside one of the studio’s project folders.',
        detail: `Projects live in ${projects}.`,
      })
      return
    }
    const projectId = parts[0]
    if (!projectId) return
    const chat = chatWindow()
    if (!chat || chat.isDestroyed()) {
      void dialog.showMessageBox(win, { message: 'Open the Codync window first, so the file has a bot to land in.' })
      return
    }
    const command = {
      kind: 'importFromOpenDesign',
      projectId,
      path: parts.slice(1).join('/'),
    } satisfies WindowCommand
    // A chat window still loading would drop a command sent now.
    if (chat.webContents.isLoading()) chat.webContents.once('did-finish-load', () => chat.webContents.send('app:command', command))
    else chat.webContents.send('app:command', command)
    chat.show()
    chat.focus()
  }

  /** What the start page shows: the connection, with the token left in this process. */
  function publicStatus(s: DesignStudio | null): DesignStudioStatus | null {
    return s && { configured: s.configured, url: s.url ?? null, healthy: s.healthy }
  }

  /**
   * The window's own session. The daemon expects its token on every request, so each one to the
   * daemon's origin carries it, and nothing sent anywhere else (a CDN its UI loads) does.
   */
  function sessionFor(): Session {
    if (studioSession) return studioSession
    const ses = session.fromPartition('opendesign')
    // The UI may copy to the clipboard; it gets nothing else.
    ses.setPermissionRequestHandler((_contents, permission, done) => done(permission === 'clipboard-sanitized-write'))
    ses.webRequest.onBeforeSendHeaders({ urls: ['http://*/*'] }, (details, callback) => {
      if (studioOrigin && studioToken && sameOrigin(details.url, studioOrigin))
        details.requestHeaders.Authorization = `Bearer ${studioToken}`
      callback({ requestHeaders: details.requestHeaders })
    })
    studioSession = ses
    return ses
  }

  function allowed(destination: string): boolean {
    if (studioOrigin) return sameOrigin(destination, studioOrigin)
    return destination === pageLocation.href
  }

  function createWindow() {
    window = new BrowserWindow({
      width: 1280,
      height: 820,
      minWidth: 720,
      minHeight: 480,
      title: 'OpenDesign',
      show: false,
      backgroundColor: nativeTheme.shouldUseDarkColors ? '#0A0A0A' : '#FFFFFF',
      webPreferences: {
        preload: join(__dirname, '../preload/index.js'),
        // The bridge belongs to this window's start page only: the daemon's own UI is another origin
        // and gets none of it.
        additionalArguments: [`--codync-own-origin=${encodeURIComponent(pageLocation.origin)}`],
        session: sessionFor(),
        sandbox: true,
        contextIsolation: true,
        nodeIntegration: false,
        webSecurity: true,
      },
    })
    window.on('ready-to-show', () => window?.show())
    window.on('closed', () => {
      window = null
      studioOrigin = null
      studioToken = null
    })
    window.webContents.setIgnoreMenuShortcuts(true)
    // The studio is another origin, so "Import to Codync" is a menu of this window, not a page
    // control: the menu bar on Windows and Linux, a context menu on macOS (the app menu is shared).
    const importItem = { label: 'Import to Codync…', click: () => void importToCodync(window!) }
    if (process.platform !== 'darwin') {
      window.setMenu(Menu.buildFromTemplate([{ label: 'OpenDesign', submenu: [importItem] }]))
    }
    window.webContents.on('context-menu', (_event, params) => {
      const template: Electron.MenuItemConstructorOptions[] = []
      if (params.isEditable) template.push({ role: 'cut' }, { role: 'copy' }, { role: 'paste' }, { type: 'separator' })
      else if (params.selectionText) template.push({ role: 'copy' }, { type: 'separator' })
      template.push(importItem)
      Menu.buildFromTemplate(template).popup({ window: window! })
    })
    // Links inside the UI (its docs, its GitHub) go to the system browser.
    window.webContents.setWindowOpenHandler(({ url }) => {
      if (/^https?:/i.test(url)) void shell.openExternal(url)
      return { action: 'deny' }
    })
    window.webContents.on('will-navigate', (event, destination) => {
      if (allowed(destination)) return
      event.preventDefault()
      if (/^https?:/i.test(destination)) void shell.openExternal(destination)
    })
    window.webContents.on('will-redirect', (event, destination) => {
      if (!allowed(destination)) event.preventDefault()
    })
    // The taskbar keeps "OpenDesign" while the UI sets its own document title.
    window.webContents.on('page-title-updated', (event) => event.preventDefault())
    return window
  }

  /** Back to the start page; the daemon's origin stops receiving the token. */
  async function startPage(win: BrowserWindow) {
    studioOrigin = null
    studioToken = null
    await win.loadURL(pageLocation.href)
  }

  /** The daemon's own UI, signed in with the stored token, in place of the start page. */
  async function loadStudio(win: BrowserWindow, s: DesignStudio, url: string) {
    studioOrigin = new URL(url).origin
    studioToken = s.token ?? null
    sessionFor()
    await win.loadURL(url)
  }

  async function open() {
    if (window && !window.isDestroyed()) {
      window.show()
      window.focus()
      // Still on the start page (the daemon wasn't answering): show its UI now that it might.
      if (studioOrigin === null) {
        const s = await connection()
        if (s && s.configured && s.healthy && s.url) {
          try {
            await loadStudio(window, s, s.url)
          } catch {
            if (!window.isDestroyed()) await startPage(window).catch(() => {})
          }
        }
      }
      return
    }
    const win = createWindow()
    const s = await connection()
    if (win.isDestroyed()) return
    try {
      if (s && s.configured && s.healthy && s.url) await loadStudio(win, s, s.url)
      else await startPage(win)
    } catch {
      // The daemon went away between the health check and the load: the start page explains it.
      if (!win.isDestroyed()) await startPage(win).catch(() => {})
    }
  }

  /** Opens (or focuses) the window at one of the studio's own routes. */
  async function openAt(route: string) {
    await open()
    const s = await connection()
    const win = window
    if (!win || win.isDestroyed() || !s || !s.configured || !s.healthy || !s.url) return
    try {
      await loadStudio(win, s, new URL(route, s.url).href)
    } catch {
      if (!win.isDestroyed()) await startPage(win).catch(() => {})
    }
  }

  ipcMain.handle('opendesign:open', (event) => {
    const chat = chatWindow()
    if (!chat || chat.isDestroyed() || event.sender !== chat.webContents ||
        event.senderFrame !== chat.webContents.mainFrame || new URL(event.senderFrame.url).href !== chatLocation.href) {
      throw new Error('This window cannot open OpenDesign.')
    }
    return open()
  })

  // The start page's health poll: configured, address and health, never the token.
  ipcMain.handle('opendesign:status', async (event) => {
    const win = window
    if (!win || win.isDestroyed() || event.sender !== win.webContents ||
        event.senderFrame !== win.webContents.mainFrame ||
        new URL(event.senderFrame.url).href !== pageLocation.href) {
      return null
    }
    const state = await studioState()
    const page = await offlinePage()
    const base = publicStatus(await connection()) ?? { configured: false, healthy: false }
    return {
      ...base,
      offline: state?.offline === true,
      cachedTitle: page?.title ?? null,
    } satisfies DesignStudioStatus
  })

  // The start page calls it once the daemon answers.
  ipcMain.handle('opendesign:gotoStudio', async (event) => {
    const win = window
    if (!win || win.isDestroyed() || event.sender !== win.webContents ||
        event.senderFrame !== win.webContents.mainFrame || studioOrigin !== null ||
        new URL(event.senderFrame.url).href !== pageLocation.href) {
      throw new Error('This window cannot load OpenDesign.')
    }
    const s = await connection()
    if (!s || !s.configured) throw new Error('Connect OpenDesign first.')
    if (!s.healthy || !s.url) throw new Error("OpenDesign isn't answering.")
    if (win.isDestroyed()) return
    await loadStudio(win, s, s.url)
  })

  ipcMain.on('opendesign:openSettings', (event) => {
    const win = window
    if (!win || win.isDestroyed() || event.sender !== win.webContents || event.senderFrame !== win.webContents.mainFrame) {
      return
    }
    openSettings()
  })

  // The artifact viewer's "Send to OpenDesign": only the chat window's own page may ask, and only
  // for ids it names. The studio opens so the person sees where the file went.
  ipcMain.handle('opendesign:sendToStudio', async (event, request: { botId?: unknown; artifactId?: unknown }) => {
    const chat = chatWindow()
    if (!chat || chat.isDestroyed() || event.sender !== chat.webContents ||
        event.senderFrame !== chat.webContents.mainFrame || new URL(event.senderFrame.url).href !== chatLocation.href) {
      throw new Error('This window cannot send to OpenDesign.')
    }
    const botId = typeof request?.botId === 'string' ? request.botId : ''
    const artifactId = typeof request?.artifactId === 'string' ? request.artifactId : ''
    if (!botId || !artifactId) throw new Error('Send to OpenDesign needs an artifact.')
    const answer = await host.call<{ projectId: string; path: string }>('publishToStudio', { botId, artifactId }, 30_000)
    await cacheArtifact(botId, artifactId)
    void open()
    return answer
  })

  // The artifact viewer's "Open in OpenDesign": share exactly as Send to OpenDesign does, remember the
  // page for the offline start page, and land the window in the project the file went to.
  ipcMain.handle('opendesign:openInStudio', async (event, request: { botId?: unknown; artifactId?: unknown }) => {
    const chat = chatWindow()
    if (!chat || chat.isDestroyed() || event.sender !== chat.webContents ||
        event.senderFrame !== chat.webContents.mainFrame || new URL(event.senderFrame.url).href !== chatLocation.href) {
      throw new Error('This window cannot open OpenDesign.')
    }
    const botId = typeof request?.botId === 'string' ? request.botId : ''
    const artifactId = typeof request?.artifactId === 'string' ? request.artifactId : ''
    if (!botId || !artifactId) throw new Error('Open in OpenDesign needs an artifact.')
    const answer = await host.call<{ projectId: string; route: string }>('openInStudio', { botId, artifactId }, 30_000)
    await cacheArtifact(botId, artifactId)
    await openAt(answer.route || `/projects/${encodeURIComponent(answer.projectId)}`)
    return answer
  })

  // A project row: the studio's own project folder, in the same window it always uses.
  ipcMain.handle('opendesign:openStudioProject', async (event, projectId: unknown) => {
    const chat = chatWindow()
    if (!chat || chat.isDestroyed() || event.sender !== chat.webContents ||
        event.senderFrame !== chat.webContents.mainFrame || new URL(event.senderFrame.url).href !== chatLocation.href) {
      throw new Error('This window cannot open OpenDesign.')
    }
    if (typeof projectId !== 'string' || !projectId || projectId === '.' || projectId === '..' ||
        /[\\/]/.test(projectId) || /[\u0000-\u001f]/.test(projectId)) {
      throw new Error('That is not an OpenDesign project.')
    }
    await openAt(`/projects/${encodeURIComponent(projectId)}`)
  })

  // Settings' offline switch: the flag lives in the host, so every client shows the same choice.
  ipcMain.handle('opendesign:setOffline', async (event, on: unknown) => {
    const chat = chatWindow()
    if (!chat || chat.isDestroyed() || event.sender !== chat.webContents ||
        event.senderFrame !== chat.webContents.mainFrame || new URL(event.senderFrame.url).href !== chatLocation.href) {
      throw new Error('This window cannot change OpenDesign.')
    }
    if (typeof on !== 'boolean') throw new Error('OpenDesign offline needs a boolean.')
    return host.call<{ on: boolean }>('studioOffline', { on })
  })

  // The start page's cached artifact, only while the host says offline is on.
  ipcMain.handle('opendesign:offlinePage', async (event) => {
    const win = window
    if (!win || win.isDestroyed() || event.sender !== win.webContents ||
        event.senderFrame !== win.webContents.mainFrame ||
        new URL(event.senderFrame.url).href !== pageLocation.href) {
      return null
    }
    const state = await studioState()
    if (state?.offline !== true) return null
    return offlinePage()
  })
}
