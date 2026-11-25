import { mkdir, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { app, BrowserWindow, dialog, ipcMain, protocol, shell, webFrameMain, type IpcMainInvokeEvent, type WebContents, type WebFrameMain } from 'electron'
import { ARTIFACT_QUIET_PARAM, ARTIFACT_SCHEME, artifactDocument, artifactLinkId, artifactWatermark, artifactWatermarkDocument, followsUser, isArtifactURL, isArtifactViewer, REDUCED_MOTION_STYLE, type ArtifactExport } from '../shared/artifacts'
import { saveName } from '../shared/files'

/**
 * Artifacts (a bot's HTML documents, `docs/features/artifacts.md`) shown in the chat window. Each loads from
 * `codync-artifact://<id>`: an origin of its own, apart from the app's, whose scripts run (the window's content
 * security policy would block them in a `srcdoc` frame). The renderer hands over the HTML it read from the host.
 */
const KEPT = 50
/** The bytes a frame serves, and the watermark its viewer and exports carry (`watermarkArtifact`). */
interface Shown {
  html: Uint8Array
  watermark: string | null
}
const shown = new Map<string, Shown>()

/** Before the app is ready. */
export function registerArtifactScheme() {
  protocol.registerSchemesAsPrivileged([{ scheme: ARTIFACT_SCHEME, privileges: { standard: true, secure: true } }])
}

export function registerArtifacts() {
  protocol.handle(ARTIFACT_SCHEME, (request) => {
    const url = new URL(request.url)
    const entry = shown.get(url.hostname)
    if (entry === undefined) return new Response('', { status: 404 })
    const reducedMotion = url.searchParams.has(ARTIFACT_QUIET_PARAM)
    // A card's preview shows the artifact alone; the watermark belongs to the viewer and to exports.
    const watermark = url.searchParams.has('preview') ? null : entry.watermark
    return new Response(withExtras(entry.html, reducedMotion, watermark), { headers: { 'content-type': 'text/html; charset=utf-8' } })
  })
  ipcMain.handle('artifacts:show', (_e, id: string, html: Uint8Array, watermark?: string | null) => {
    remember(id, html, watermark)
  })
  ipcMain.handle('artifacts:openInBrowser', async (_e, id: string, html: Uint8Array) => {
    check(id, html)
    const folder = join(app.getPath('temp'), 'codync-artifacts')
    await mkdir(folder, { recursive: true })
    const path = join(folder, `${id}.html`)
    await writeFile(path, withExtras(html, false, shown.get(id)?.watermark ?? null))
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
  // "Comment on an element": the click handler runs inside the artifact's frame, which the app can't reach from its
  // own page (`codync-artifact://<id>` is an origin apart), and answers with the node's selector.
  ipcMain.handle('artifacts:pick', async (event, id: string) => {
    if (!/^[0-9a-f-]{36}$/.test(id)) throw new Error('Invalid artifact')
    const target = artifactViewerFrame(event.sender, id)
    if (!target) throw new Error('Open the artifact before commenting on it')
    await target.executeJavaScript(PICK_SCRIPT, true)
  })
  ipcMain.handle('artifacts:pickCancel', async (event, id: string) => {
    if (!/^[0-9a-f-]{36}$/.test(id)) throw new Error('Invalid artifact')
    const target = artifactViewerFrame(event.sender, id)
    await target?.executeJavaScript('window.__codyncCancelPick && window.__codyncCancelPick()', true)
  })
}

/**
 * Keeps the bytes `codync-artifact://<id>` serves, for its viewer, its exports and its audit. A card's preview doesn't
 * speak for the label: only the viewer and the exports set or clear it.
 */
export function remember(id: string, html: Uint8Array, watermark?: string | null) {
  check(id, html)
  const label = watermark === undefined ? (shown.get(id)?.watermark ?? null) : checkWatermark(watermark)
  shown.delete(id)
  shown.set(id, { html, watermark: label })
  // The least recently shown go first.
  for (const old of shown.keys()) if (shown.size > KEPT) shown.delete(old)
}

/** How many bytes the HTML the viewer handed over is, for a measurement's document count. */
export function artifactBytes(id: string): number {
  return shown.get(id)?.html.byteLength ?? 0
}

/** The artifact's own viewer frame in this window, when it is open. */
export function artifactViewerFrame(contents: WebContents, id: string): WebFrameMain | null {
  if (!/^[0-9a-f-]{36}$/.test(id)) return null
  return frames(contents).find((frame) => {
    try {
      return isArtifactViewer(frame.url) && new URL(frame.url).hostname === id
    } catch {
      return false
    }
  }) ?? null
}

/** Every frame of a window, the window's own page and the frames inside it. */
function frames(contents: WebContents): WebFrameMain[] {
  const found: WebFrameMain[] = []
  const walk = (frame: WebFrameMain) => {
    found.push(frame)
    for (const child of frame.frames) walk(child)
  }
  walk(contents.mainFrame)
  return found
}

/**
 * Runs in the artifact's frame while the user picks a node: a hover outline, a stable selector for the clicked node
 * (its tag, then an id or up to two classes, and its ancestors until one has an id), and Escape to leave. The answer
 * goes to the app's page as `{type: 'codync:pick', selector}`; `selector: null` means the user cancelled.
 */
const PICK_SCRIPT = `(() => {
  if (window.__codyncCancelPick) window.__codyncCancelPick()
  const style = document.createElement('style')
  style.textContent = '.__codync-pick-hover { outline: 2px solid #0090ff !important; outline-offset: 2px !important; cursor: crosshair !important; }'
  document.documentElement.appendChild(style)
  let hovered = null
  const escape = (value) => (window.CSS && CSS.escape ? CSS.escape(value) : value.replace(/[^a-zA-Z0-9_-]/g, '\\\\$&'))
  const part = (el) => {
    const tag = el.tagName.toLowerCase()
    if (el.id) return tag + '#' + escape(el.id)
    const classes = Array.from(el.classList).filter((name) => !name.startsWith('__codync')).slice(0, 2)
    return tag + classes.map((name) => '.' + escape(name)).join('')
  }
  const selector = (el) => {
    const path = []
    let node = el
    while (node && node.nodeType === 1 && node !== document.body && node !== document.documentElement && path.length < 6) {
      path.unshift(part(node))
      if (node.id) break
      node = node.parentElement
    }
    return path.join(' > ').slice(0, 500) || 'body'
  }
  const done = (value) => {
    cleanup()
    window.parent.postMessage({ type: 'codync:pick', selector: value }, '*')
  }
  const move = (event) => {
    if (hovered) hovered.classList.remove('__codync-pick-hover')
    hovered = event.target
    if (hovered && hovered.classList) hovered.classList.add('__codync-pick-hover')
  }
  const click = (event) => {
    event.preventDefault()
    event.stopPropagation()
    done(selector(event.target))
  }
  const key = (event) => {
    if (event.key !== 'Escape') return
    event.preventDefault()
    done(null)
  }
  const cleanup = () => {
    document.removeEventListener('mousemove', move, true)
    document.removeEventListener('click', click, true)
    document.removeEventListener('keydown', key, true)
    if (hovered) hovered.classList.remove('__codync-pick-hover')
    hovered = null
    style.remove()
    window.__codyncCancelPick = null
  }
  window.__codyncCancelPick = cleanup
  document.addEventListener('mousemove', move, true)
  document.addEventListener('click', click, true)
  document.addEventListener('keydown', key, true)
})()`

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
  const window = await openHiddenArtifact(id)
  try {
    const { webContents } = window
    const data = format === 'pdf'
      ? await webContents.printToPDF({ printBackground: true, pageSize: 'A4' })
      : await capture(window)
    await writeFile(path, data)
  } finally {
    if (!window.isDestroyed()) window.destroy()
  }
}

/**
 * A hidden window on the artifact the viewer handed over, loaded and settled: what an export prints, and where the
 * audit measures when the artifact's own frame isn't open. The caller destroys it.
 */
export async function openHiddenArtifact(id: string): Promise<BrowserWindow> {
  if (!shown.has(id)) throw new Error('Open the artifact before measuring it')
  const window = new BrowserWindow({
    ...EXPORT_WINDOW,
    useContentSize: true,
    show: false,
    backgroundColor: '#FFFFFF',
    // Hidden, but painted: printing, capturing and measuring read what the page drew.
    webPreferences: {
      sandbox: true,
      contextIsolation: true,
      backgroundThrottling: false,
      paintWhenInitiallyHidden: true,
    } as Electron.WebPreferences,
  })
  try {
    const { webContents } = window
    // The page opens nothing and stays on its artifact.
    webContents.setAudioMuted(true)
    webContents.setWindowOpenHandler(() => ({ action: 'deny' }))
    webContents.on('will-navigate', (event, url) => {
      if (!isArtifactURL(url)) event.preventDefault()
    })
    await loadArtifact(window, `${ARTIFACT_SCHEME}://${id}/`)
    await settle(window)
    return window
  } catch (error) {
    if (!window.isDestroyed()) window.destroy()
    throw error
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

/** The watermark the renderer may hand over: one short line, or null for none. */
function checkWatermark(value: unknown): string | null {
  if (value === null || value === undefined) return null
  if (typeof value !== 'string') throw new Error('Invalid watermark')
  const text = value.trim()
  if (!text) return null
  if (text.length > 120 || /[\u0000-\u001f\u007f]/.test(text)) throw new Error('Invalid watermark')
  return text
}

/**
 * Gives the artifact `window.codyncFetch`: it asks its viewer (the app's own page) for a URL, which asks the host
 * (`artifactFetch`), so the artifact never reaches the network itself and the host's egress policy decides. A page
 * that already defines one keeps it. Cards get it too; a card has no parent listening, so its call never settles.
 */
const BRIDGE = `<script>(function () {
  if (window.codyncFetch) return;
  var next = 0, waiting = {};
  window.codyncFetch = function (url, options) {
    options = options || {};
    var id = String(++next) + '-' + Math.random().toString(36).slice(2);
    return new Promise(function (resolve, reject) {
      waiting[id] = { resolve: resolve, reject: reject };
      window.parent.postMessage({ type: 'codync:fetch', requestId: id, url: String(url),
        method: options.method || 'GET', body: options.body }, '*');
      setTimeout(function () {
        if (!waiting[id]) return;
        delete waiting[id];
        reject(new Error('The request took too long'));
      }, 30000);
    });
  };
  window.addEventListener('message', function (event) {
    var data = event.data;
    if (!data || data.type !== 'codync:fetchResult') return;
    var pending = waiting[data.requestId];
    if (!pending) return;
    delete waiting[data.requestId];
    if (data.error) pending.reject(new Error(String(data.error)));
    else pending.resolve(data.json !== undefined ? data.json : data.text);
  });
})();</script>`

/**
 * The bytes a frame serves: the fetch bridge (unless the page brings one) and, while the user stills motion, the style
 * that stops the artifact's own animation and transitions (`viewerPreferences`). Both go in the same place, inside the
 * document's head. A watermark goes just before its `</body>`, so the label draws over the page and into an export.
 */
function withExtras(html: Uint8Array, reducedMotion: boolean, watermark: string | null): Uint8Array<ArrayBuffer> {
  const text = new TextDecoder().decode(html)
  const bridge = text.includes('codyncFetch') ? '' : BRIDGE
  const extras = bridge + (reducedMotion ? REDUCED_MOTION_STYLE : '')
  let output = extras ? artifactDocument(text, extras) : text
  if (watermark) output = artifactWatermarkDocument(output, artifactWatermark(watermark))
  if (output === text) return html as Uint8Array<ArrayBuffer>
  return new TextEncoder().encode(output) as Uint8Array<ArrayBuffer>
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
    // A `codync://artifact/<id>` link inside an artifact moves the viewer to that artifact, in its own chat.
    const linked = artifactLinkId(event.url)
    if (linked) {
      if (isViewer(frame)) contents.send('artifacts:openLink', linked)
      return
    }
    if (isViewer(frame)) follow(event.url)
  })
  // A new window: an artifact's target=_blank link or window.open (the app opens its own links through `app:openExternal`).
  contents.setWindowOpenHandler(({ url }) => {
    const linked = artifactLinkId(url)
    if (linked) contents.send('artifacts:openLink', linked)
    else follow(url)
    return { action: 'deny' }
  })
}

/** The viewer: an artifact frame in the chat window's own page (one inside an artifact never is), not a card's. */
const isViewer = (frame: WebFrameMain | null | undefined) => frame?.parent?.parent === null && isArtifactViewer(frame.url)

/** A web or mail link opens in the system's app for it; any other scheme (an app's, a file share's) goes nowhere. */
function openWebLink(url: string) {
  if (/^(https?|mailto):/.test(url)) void shell.openExternal(url)
}
