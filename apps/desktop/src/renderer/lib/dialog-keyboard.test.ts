import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

/**
 * The new desktop dialogs (report, subscription, extensions health, brand kits, team) are reached
 * by keyboard alone and keep focus inside while open:
 * - every form sheet and dialog renders through the shared Sheet/Dialog, which traps Tab on the
 *   top modal, moves focus in when it opens, and restores it on close;
 * - each opens on a sensible control (`data-autofocus`) and closes on Escape through the shared
 *   escape stack;
 * - a focus ring is drawn for keyboard focus.
 * This reads the source, since the renderer is not run here.
 */
const read = (path: string) => readFileSync(new URL(`../../../../../${path}`, import.meta.url), 'utf8')

test('the shared overlay traps focus on the top modal and restores it', () => {
  const overlay = read('apps/desktop/src/renderer/components/Overlay.tsx')
  // Tab is caught and wrapped inside the top layer.
  assert.match(overlay, /e\.key !== 'Tab' \|\| node\.inert/)
  assert.match(overlay, /FOCUSABLE = 'button:not\(:disabled\)/)
  assert.match(overlay, /const wrap = e\.shiftKey/)
  assert.match(overlay, /\(e\.shiftKey \? last : first\)\.focus\(\)/)
  // The layer goes inert behind, focus moves in, and returns on close.
  assert.match(overlay, /el\.inert = true/)
  assert.match(overlay, /querySelector<HTMLElement>\('\[data-autofocus\]'\)/)
  assert.match(overlay, /previous\.focus\(\{ preventScroll: true \}\)/)
  assert.match(overlay, /useEscape\(/)
})

test('the new sheets open on a control and have a labelled title and a close button', () => {
  const brandKit = read('apps/desktop/src/renderer/views/settings/BrandKitEditor.tsx')
  assert.match(brandKit, /<Field label="Name" value=\{name\} onChange=\{setName\} placeholder="e\.g\. Acme" autofocus \/>/)
  assert.match(brandKit, /<ModalHeader[\s\S]*?onClose=\{onClose\}/)

  const health = read('apps/desktop/src/renderer/views/settings/ExtensionsHealthView.tsx')
  // Rotate a credential opens on its value; approving a plugin opens on Approve.
  assert.match(health, /<Field value=\{value\} onChange=\{setValue\} placeholder="New value" secret label="New value" autofocus \/>/)
  assert.match(health, /hint="Installs the files and permissions shown above\." data-autofocus/)
  // Both sheets render through the shared frame, which carries the header, title and close button.
  assert.equal((health.match(/<SheetFrame/g) ?? []).length, 2)

  const apply = read('apps/desktop/src/renderer/views/settings/BrandKitSettings.tsx')
  assert.match(apply, /applyIds\.length === 0\} data-autofocus/)
})

test('a keyboard focus ring is drawn on the desktop', () => {
  const theme = read('apps/desktop/src/renderer/styles/theme.css')
  assert.match(theme, /button:focus-visible/)
  assert.match(theme, /outline: 2px solid var\(--secondary\)/)
})

test('the SheetFrame helper renders a ModalHeader and a real close', () => {
  const overlay = read('apps/desktop/src/renderer/components/Overlay.tsx')
  const frame = overlay.slice(overlay.indexOf('export function SheetFrame'), overlay.indexOf('export function ModalHeader'))
  assert.match(frame, /<ModalHeader title=\{title\}/)
  assert.match(frame, /onClose=\{onClose\}/)
})
