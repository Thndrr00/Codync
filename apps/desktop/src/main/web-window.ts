import { BrowserWindow, nativeTheme, shell } from 'electron'
import { join } from 'node:path'
import { localPage, sameOrigin } from './web-address'
import { pageShortcut } from './page-shortcut'
import { rememberBounds, rememberZoom, restoreBounds, restoreZoom } from './window-store'

/**
 * The windows that show a page from outside Codync: a service of the person's own, or an engine's
 * dashboard on this computer. They share one shape and one rule: a page keeps its own origin, and
 * anything that leaves it goes to the system browser.
 */

interface PageWindowOptions {
  title: string
  /** A session of its own, when the page must not share the app's sign-in. */
  partition?: string
  width?: number
  height?: number
  minWidth?: number
  minHeight?: number
  /** Keeps this window's size and place between runs, under this key. */
  remember?: string
}

/** A window of Codync that shows a page: hidden until it is ready, never its own menu, links out. */
export function pageWindow(options: PageWindowOptions): BrowserWindow {
  // The window opens where it was last time, when that screen still exists.
  const saved = options.remember ? restoreBounds(options.remember) : null
  const window = new BrowserWindow({
    width: saved?.width ?? options.width ?? 1280,
    height: saved?.height ?? options.height ?? 820,
    ...(saved ? { x: saved.x, y: saved.y } : {}),
    minWidth: options.minWidth ?? 720,
    minHeight: options.minHeight ?? 480,
    title: options.title,
    show: false,
    backgroundColor: nativeTheme.shouldUseDarkColors ? '#0A0A0A' : '#FFFFFF',
    webPreferences: {
      preload: join(__dirname, '../preload/index.js'), sandbox: true, contextIsolation: true,
      nodeIntegration: false, webSecurity: true,
      // A session of its own keeps that service's sign-in apart from the app's, and remembers it.
      ...(options.partition ? { partition: options.partition } : {}),
    },
  })
  if (options.remember) {
    const key = options.remember
    // The text size someone chose for this page is part of how they left it.
    window.webContents.setZoomLevel(restoreZoom(key))
    // A maximized window's bounds are the screen's; the restored one is what a person expects.
    let timer: ReturnType<typeof setTimeout> | null = null
    const save = () => {
      if (window.isMaximized() || window.isFullScreen()) return
      rememberBounds(key, window.getNormalBounds())
    }
    const later = () => {
      if (timer) clearTimeout(timer)
      timer = setTimeout(save, 400)
    }
    window.on('resized', later)
    window.on('moved', later)
    // A pinch or Ctrl+wheel in the page changes the same level; keep that too.
    window.webContents.on('zoom-changed', () => rememberZoom(key, window.webContents.getZoomLevel()))
    window.on('close', () => {
      if (timer) clearTimeout(timer)
      save()
    })
  }
  window.on('ready-to-show', () => window.show())
  window.webContents.setIgnoreMenuShortcuts(true)
  // A link inside the page (its docs, its help) goes to the system browser.
  window.webContents.setWindowOpenHandler(({ url }) => {
    if (/^https?:/i.test(url)) void shell.openExternal(url)
    return { action: 'deny' }
  })
  // There is no menu here, and a page the person is signed in to sometimes needs a reload, a step
  // back or a bigger text size; those are the only keys this window takes from the page.
  window.webContents.on('before-input-event', (event, input) => {
    const action = pageShortcut(input, process.platform)
    if (!action) return
    event.preventDefault()
    if (action === 'reload') window.webContents.reload()
    else if (action === 'back' && window.webContents.canGoBack()) window.webContents.goBack()
    else if (action === 'forward' && window.webContents.canGoForward()) window.webContents.goForward()
    else if (action === 'zoomIn') window.webContents.setZoomLevel(Math.min(window.webContents.getZoomLevel() + 0.5, 3))
    else if (action === 'zoomOut') window.webContents.setZoomLevel(Math.max(window.webContents.getZoomLevel() - 0.5, -3))
    else if (action === 'zoomReset') window.webContents.setZoomLevel(0)
    if (action.startsWith('zoom') && options.remember) rememberZoom(options.remember, window.webContents.getZoomLevel())
  })
  // The taskbar keeps the page's name while it sets its own document title.
  window.webContents.on('page-title-updated', (event) => event.preventDefault())
  return window
}

/**
 * Keeps a page inside its origin once the first load is done. The first load is ours: it may follow
 * the page's own redirects (a canonical host, a sign-in).
 */
export function lockNavigation(window: BrowserWindow, origin: string) {
  let loaded = false
  window.webContents.on('did-finish-load', () => {
    loaded = true
  })
  const guard = (event: Electron.Event, destination: string) => {
    if (loaded && !sameOrigin(origin, destination)) event.preventDefault()
  }
  window.webContents.on('will-navigate', guard)
  window.webContents.on('will-redirect', guard)
}

/**
 * A dashboard's pages: only this computer's loopback, so what leaves it goes to the system browser.
 */
export function lockDashboard(window: BrowserWindow) {
  window.webContents.on('will-navigate', (event, target) => {
    if (localPage(target)) return
    event.preventDefault()
    if (/^https?:/i.test(target)) void shell.openExternal(target)
  })
}
