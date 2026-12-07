import assert from 'node:assert/strict'
import { test } from 'node:test'
import { pageShortcut, type PageKey } from './page-shortcut.ts'

const key = (key: string, patch: Partial<PageKey> = {}): PageKey => ({
  type: 'keyDown',
  key,
  meta: false,
  control: false,
  alt: false,
  ...patch,
})

const mac = (k: string, patch: Partial<PageKey> = {}) => pageShortcut(key(k, { meta: true, ...patch }), 'darwin')
const win = (k: string, patch: Partial<PageKey> = {}) => pageShortcut(key(k, { control: true, ...patch }), 'win32')

test('reload is the command key and R on a Mac, control and R elsewhere', () => {
  assert.equal(mac('r'), 'reload')
  assert.equal(mac('R'), 'reload')
  assert.equal(win('r'), 'reload')
  // The other platform's modifier does nothing on this one.
  assert.equal(pageShortcut(key('r', { control: true }), 'darwin'), null)
  assert.equal(pageShortcut(key('r', { meta: true }), 'linux'), null)
})

test('back and forward take the browser keys as well', () => {
  assert.equal(mac('['), 'back')
  assert.equal(mac(']'), 'forward')
  assert.equal(win('['), 'back')
  assert.equal(pageShortcut(key('ArrowLeft', { alt: true }), 'win32'), 'back')
  assert.equal(pageShortcut(key('ArrowRight', { alt: true }), 'linux'), 'forward')
})

test('zoom is plus, minus and zero with the command key', () => {
  assert.equal(mac('+'), 'zoomIn')
  assert.equal(mac('='), 'zoomIn')
  assert.equal(win('-'), 'zoomOut')
  assert.equal(win('0'), 'zoomReset')
})

test('a key released, or a plain letter, is the page\'s', () => {
  assert.equal(pageShortcut({ ...key('r'), type: 'keyUp' }, 'darwin'), null)
  assert.equal(pageShortcut(key('a'), 'win32'), null)
  assert.equal(pageShortcut(key('r', { alt: true }), 'win32'), null)
  // Alt with the command key is not a shortcut this window knows.
  assert.equal(pageShortcut(key('ArrowLeft', { alt: true, meta: true }), 'darwin'), null)
})
