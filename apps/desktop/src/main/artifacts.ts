import { mkdir, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { app, BrowserWindow, dialog, ipcMain, protocol, shell, webFrameMain, type IpcMainInvokeEvent, type WebContents, type WebFrameMain } from 'electron'
import { ARTIFACT_SCHEME, followsUser, isArtifactURL, isArtifactViewer, type ArtifactExport } from '../shared/artifacts'
import { saveName } from '../shared/files'

/**
 * Artifacts (a bot's HTML documents, `docs/features/artifacts.md`) shown in the chat window. Each loads from
 * `codync-artifact://<id>`: an origin of its own, apart from the app's, whose scripts run (the window's content
 * security policy would block them in a `srcdoc` frame). The renderer hands over the HTML it read from the host.
 */
const KEPT = 50
const shown = new Map<string, Uint8Array>()

/** Before the app is ready. */
export function registerArtifactScheme() {
  protocol.registerSchemesAsPrivileged([{ scheme: ARTIFACT_SCHEME, privileges: { standard: true, secure: true } }])
}

export function registerArtifacts() {
  protocol.handle(ARTIFACT_SCHEME, (request) => {
    const html = shown.get(new URL(request.url).hostname)
    if (html === undefined) return new Response('', { status: 404 })
    return new Response(html as Uint8Array<ArrayBuffer>, { headers: { 'content-type': 'text/html; charset=utf-8' } })
  })
  ipcMain.handle('artifacts:show', (_e, id: string, html: Uint8Array) => {
    check(id, html)
    shown.delete(id)
    shown.set(id, html)
    // The least recently shown go first.
    for (const old of shown.keys()) if (shown.size > KEPT) shown.delete(old)
  })
  ipcMain.handle('artifacts:openInBrowser', async (_e, id: string, html: Uint8Array) => {
    check(id, html)
    const folder = join(app.getPath('temp'), 'codync-artifacts')
    await mkdir(folder, { recursive: true })
    const path = join(folder, `${id}.html`)
    await writeFile(path, html)
    const failed = await shell.openPath(path)
    if (failed) throw new Error(failed)
  })
  // A PDF or a PNG is printed by this process: the renderer has no engine to do it, and the artifact's own frame is a
  // part of the chat window, not a page of its own to print.
  ipcMain.handle('artifacts:export', async (event, request: ArtifactExport) => {
    const { id, title, format } = checkExport(request)
    const path = await askExportPath(event, title, format)
    if (!path) return null
    await renderExport(id, format, path)
    return path
  })
}

/** The window an export renders in, before it grows to a longer page. */
const EXPORT_WINDOW = { width: 1440, height: 900 }
/** Chromium captures up to about this much; a very long artifact is cut at the end. */
const CAPTURE_LIMIT = { width: 4096, height: 8192 }
const EXPORT_TIMEOUT = 20_000
const SETTLE_MS = 300

function checkExport(request: ArtifactExport) {
  if (!request || typeof request !== 'object') throw new Error('Invalid artifact')
  const { id, title, format } = request
  if (!/^[0-9a-f-]{36}$/.test(id)) throw new Error('Invalid artifact')
  if (format !== 'pdf' && format !== 'png') throw new Error('Invalid export format')
  if (typeof title !== 'string' || title.length > 200) throw new Error('Invalid artifact title')
  // The viewer hands its HTML over before it shows, so its share menu always has bytes here.
  if (!shown.has(id)) throw new Error('Open the artifact before saving it')
  return { id, title, format }
}

/** Where the file goes: the Save dialog, as Save as HTML opens it. */
async function askExportPath(event: IpcMainInvokeEvent, title: string, format: ArtifactExport['format']) {
  const clean = title.replace(/[/\\\x00-\x1f\x7f]/g, '-').slice(0, 190)
  const options = {
    defaultPath: `${saveName(clean || 'Artifact')}.${format}`,
    buttonLabel: 'Save',
    filters: [{ name: format === 'pdf' ? 'PDF document' : 'PNG image', extensions: [format] }],
  }
  const window = BrowserWindow.fromWebContents(event.sender)
  const { canceled, filePath } = window ? await dialog.showSaveDialog(window, options) : await dialog.showSaveDialog(options)
  return canceled ? null : filePath
}

/**
 * Renders the artifact in a hidden window loaded from `codync-artifact://<id>` (the bytes the viewer handed over): the
 * same origin and storage as the viewer, its own page, so it prints alone. It waits for the load and a short settle,
 * then prints A4 or captures the page.
 */
async function renderExport(id: string, format: ArtifactExport['format'], path: string) {
  const window = new BrowserWindow({
    ...EXPORT_WINDOW,
    useContentSize: true,
    show: false,
    backgroundColor: '#FFFFFF',
    // Hidden, but painted: printing and capturing read what the page drew.
    webPreferences: {
      sandbox: true,
      contextIsolation: true,
      backgroundThrottling: false,
      paintWhenInitiallyHidden: true,
    } as Electron.WebPreferences,
  })
  try {
    const { webContents } = window
    // An export opens nothing and stays on its artifact.
    webContents.setAudioMuted(true)
    webContents.setWindowOpenHandler(() => ({ action: 'deny' }))
    webContents.on('will-navigate', (event, url) => {
      if (!isArtifactURL(url)) event.preventDefault()
    })
    await loadArtifact(window, `${ARTIFACT_SCHEME}://${id}/`)
    await settle(window)
    const data = format === 'pdf'
      ? await webContents.printToPDF({ printBackground: true, pageSize: 'A4' })
      : await capture(window)
    await writeFile(path, data)
  } finally {
    if (!window.isDestroyed()) window.destroy()
  }
}

/** Resolves once the page loads; a failed or slow load rejects, so no hidden window is left behind. */
function loadArtifact(window: BrowserWindow, url: string): Promise<void> {
  const { webContents } = window
  return new Promise((resolve, reject) => {
    let timer: ReturnType<typeof setTimeout> | null = null
    const finish = (error?: Error) => {
      if (timer) clearTimeout(timer)
      webContents.removeListener('did-finish-load', loaded)
      webContents.removeListener('did-fail-load', failed)
      if (error) reject(error)
      else resolve()
    }
    const loaded = () => finish()
    const failed = (_event: unknown, code: number, description: string, _url: string, isMainFrame: boolean) => {
      if (isMainFrame) finish(new Error(description || `Couldn't open the artifact (${code})`))
    }
    timer = setTimeout(() => finish(new Error('The artifact took too long to open')), EXPORT_TIMEOUT)
    webContents.once('did-finish-load', loaded)
    webContents.on('did-fail-load', failed)
    window.loadURL(url).catch((error: unknown) => finish(error instanceof Error ? error : new Error(String(error))))
  })
}

/** Gives fonts and a couple of frames time to land, so the artifact has drawn what it is going to show. */
async function settle(window: BrowserWindow) {
  // A page whose own script breaks `document.fonts` still gets the delay below.
  await window.webContents.executeJavaScript(
    'document.fonts.ready.then(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))))',
  ).catch(() => {})
  await new Promise((done) => setTimeout(done, SETTLE_MS))
}

/** The page's whole size (a slide fills the window, so it measures its own viewport and stays as it is). */
function pageSize(window: BrowserWindow): Promise<{ width: number; height: number }> {
  return window.webContents.executeJavaScript(`(() => {
    const doc = document.documentElement
    return {
      width: Math.ceil(Math.max(doc.scrollWidth, document.body ? document.body.scrollWidth : 0)),
      height: Math.ceil(Math.max(doc.scrollHeight, document.body ? document.body.scrollHeight : 0)),
    }
  })()`)
}

/** The artifact as a PNG: the window grows to a longer page, then the whole page is captured. */
async function capture(window: BrowserWindow): Promise<Buffer> {
  for (let pass = 0; pass < 2; pass++) {
    const measured = await pageSize(window)
    const [width, height] = window.getContentSize()
    if (measured.width <= width && measured.height <= height + 24) break
    window.setContentSize(
      Math.min(Math.max(measured.width, width), CAPTURE_LIMIT.width),
      Math.min(Math.max(measured.height, height), CAPTURE_LIMIT.height),
    )
    await settle(window)
  }
  const image = await window.webContents.capturePage()
  if (image.isEmpty()) throw new Error("Couldn't capture the artifact")
  return image.toPNG()
}

function check(id: string, html: Uint8Array) {
  if (!/^[0-9a-f-]{36}$/.test(id) || !(html instanceof Uint8Array)) throw new Error('Invalid artifact')
}

/**
 * An artifact stays in its frame (frames inside it go where they go). What it opens goes to the browser only when the
 * user just clicked or pressed Return/Space in the window, after its viewer loaded, one link per press: a card opens
 * nothing, and neither does a script sending the artifact or a new window elsewhere on its own. The window's input
 * comes from here, not the page, so an artifact can't fake it. Electron reports no touchscreen tap in an artifact's
 * frame here, so a tapped link opens nothing.
 */
export function keepArtifactsInFrame(contents: WebContents) {
  let input = 0
  let loaded = 0
  contents.on('before-mouse-event', (_e, mouse) => {
    if (mouse.type === 'mouseUp') input = Date.now()
  })
  contents.on('before-input-event', (_e, key) => {
    if (key.type === 'keyDown' && (key.key === 'Enter' || key.key === ' ')) input = Date.now()
  })
  // At commit, before the viewer's scripts run: the click that opened it doesn't count for what they open.
  contents.on('did-frame-navigate', (_e, _url, _code, _status, _isMainFrame, processId, routingId) => {
    if (isViewer(webFrameMain.fromId(processId, routingId))) loaded = Date.now()
  })
  const follow = (url: string) => {
    if (!followsUser(input, loaded, Date.now())) return
    input = 0
    openWebLink(url)
  }
  contents.on('will-frame-navigate', (event) => {
    const { frame } = event
    if (!isArtifactURL(frame?.url)) return
    if (isArtifactURL(event.url)) {
      // A card can't make itself a viewer.
      if (!isArtifactViewer(frame.url) && isArtifactViewer(event.url)) event.preventDefault()
      return
    }
    event.preventDefault()
    if (isViewer(frame)) follow(event.url)
  })
  // A new window: an artifact's target=_blank link or window.open (the app opens its own links through `app:openExternal`).
  contents.setWindowOpenHandler(({ url }) => {
    follow(url)
    return { action: 'deny' }
  })
}

/** The viewer: an artifact frame in the chat window's own page (one inside an artifact never is), not a card's. */
const isViewer = (frame: WebFrameMain | null | undefined) => frame?.parent?.parent === null && isArtifactViewer(frame.url)

/** A web or mail link opens in the system's app for it; any other scheme (an app's, a file share's) goes nowhere. */
function openWebLink(url: string) {
  if (/^(https?|mailto):/.test(url)) void shell.openExternal(url)
}
