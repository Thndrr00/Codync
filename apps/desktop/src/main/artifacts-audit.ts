import { readFile } from 'node:fs/promises'
import { join } from 'node:path'
import { app, ipcMain, type IpcMainInvokeEvent } from 'electron'
import type { ArtifactAuditReport, ArtifactMetrics } from '../shared/artifact-audit'
import { artifactBytes, artifactViewerFrame, openHiddenArtifact, remember } from './artifacts'

/**
 * Accessibility and weight, read from the artifact's rendered page.
 *
 * `artifacts:audit` injects the copy of axe-core under `node_modules` into the artifact's own frame
 * (or into a hidden window on the same bytes when that frame isn't open) and returns its
 * violations. Without axe-core nothing is claimed: `source: 'lint'` tells the host and the sheet so,
 * and the host's own lint answers alone.
 *
 * `artifacts:measure` is Lighthouse-lite: the transferred bytes, DOM element and image counts, the
 * images' bytes, the font faces the page has, and the largest contentful paint, which only a
 * PerformanceObserver sees. It measures the live viewer frame when there is one, so the numbers
 * describe what the user is looking at.
 */

/** The copies axe-core ships; the minified one is what a page injects. */
const AXE_FILES = ['axe.min.js', 'axe.js']

/** Runs after the vendored copy: only violations, and at most five nodes each to name. */
const AXE_RUN = `(async () => {
  const result = await window.axe.run(document, { resultTypes: ['violations'] })
  return result.violations.map((violation) => ({
    id: violation.id,
    impact: violation.impact,
    help: violation.help,
    nodes: violation.nodes.slice(0, 5).map((node) => ({ target: node.target })),
  }))
})()`

/** A page's weight, counted in the page: the main process only adds the document's own bytes. */
const MEASURE = `(async () => {
  if (document.readyState !== 'complete') await new Promise((done) => { window.addEventListener('load', done, { once: true }); setTimeout(done, 5000) })
  // Two frames, or 500 ms: a hidden window that doesn't paint still gets measured.
  await new Promise((done) => { requestAnimationFrame(() => requestAnimationFrame(done)); setTimeout(done, 500) })
  const size = (entry) => entry.transferSize || entry.encodedBodySize || entry.decodedBodySize || 0
  const resources = performance.getEntriesByType('resource')
  const navigation = performance.getEntriesByType('navigation')[0]
  const isImage = (entry) => entry.initiatorType === 'img' || /[.](png|jpe?g|gif|webp|avif|svg)([?#]|$)/i.test(entry.name)
  const lcp = await new Promise((done) => {
    const seen = []
    let observer = null
    try {
      observer = new PerformanceObserver((list) => { for (const entry of list.getEntries()) seen.push(entry) })
      observer.observe({ type: 'largest-contentful-paint', buffered: true })
    } catch {}
    setTimeout(() => {
      if (observer) observer.disconnect()
      const all = seen.concat(performance.getEntriesByType('largest-contentful-paint'))
      const last = all[all.length - 1]
      done(last ? last.startTime : 0)
    }, 100)
  })
  return {
    resourceBytes: resources.reduce((sum, entry) => sum + size(entry), 0),
    documentBytes: navigation ? size(navigation) : 0,
    nodes: document.getElementsByTagName('*').length,
    images: document.images.length,
    imageBytes: resources.filter(isImage).reduce((sum, entry) => sum + size(entry), 0),
    fonts: document.fonts ? document.fonts.size : 0,
    lcp,
  }
})()`

export function registerArtifactAudit() {
  ipcMain.handle('artifacts:measure', async (event, id: string, html: Uint8Array): Promise<ArtifactMetrics> => {
    remember(id, html)
    const measured = (await inArtifactPage(event, id, MEASURE)) as Measured
    return {
      bytes: measured.resourceBytes + (measured.documentBytes || artifactBytes(id)),
      nodes: measured.nodes,
      images: measured.images,
      imageBytes: measured.imageBytes,
      fonts: measured.fonts,
      lcp: Math.round(measured.lcp * 10) / 10,
    }
  })
  ipcMain.handle('artifacts:audit', async (event, id: string, html: Uint8Array): Promise<ArtifactAuditReport> => {
    remember(id, html)
    const source = await axeSource()
    if (!source) return { source: 'lint', violations: [] }
    const violations = await inArtifactPage(event, id, `${source}\n;${AXE_RUN}`)
    return { source: 'axe', violations: Array.isArray(violations) ? violations : [] }
  })
}

/** What the page counted, before the document's own bytes are known. */
interface Measured {
  resourceBytes: number
  documentBytes: number
  nodes: number
  images: number
  imageBytes: number
  fonts: number
  lcp: number
}

/** The vendored axe-core, when this build carries one under `node_modules`. */
async function axeSource(): Promise<string | null> {
  const roots = [app.getAppPath(), join(__dirname, '..', '..')]
  for (const root of roots) {
    for (const file of AXE_FILES) {
      try {
        return await readFile(join(root, 'node_modules', 'axe-core', file), 'utf8')
      } catch {}
    }
  }
  return null
}

/**
 * Runs `script` in the artifact's open viewer frame, or in a hidden window on the same bytes when it
 * isn't open (navigating away between the check and the run falls back too).
 */
async function inArtifactPage(event: IpcMainInvokeEvent, id: string, script: string): Promise<unknown> {
  const frame = artifactViewerFrame(event.sender, id)
  if (frame) {
    try {
      return await frame.executeJavaScript(script, true)
    } catch {}
  }
  const window = await openHiddenArtifact(id)
  try {
    return await window.webContents.executeJavaScript(script)
  } finally {
    if (!window.isDestroyed()) window.destroy()
  }
}
