import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readFileSync } from 'node:fs'

const directory = new URL('../../../../ios/Kit/Sources/CodyncKit/Resources/Languages/', import.meta.url)
const read = (language: string): Record<string, string> => JSON.parse(readFileSync(new URL(`${language}.json`, directory), 'utf8'))

test('all shipped catalogs have the same keys and preserve interpolation tokens', () => {
  const source = read('zh-Hans')
  for (const locale of ['zh-Hant', 'ja', 'ko', 'fr', 'de', 'es', 'pt-BR', 'ru']) {
    const catalog = read(locale)
    assert.equal(catalog.English, "English", `${locale}: English keeps its native name in language menus`)
    assert.deepEqual(Object.keys(catalog).sort(), Object.keys(source).sort(), locale)
    for (const [key, value] of Object.entries(catalog)) {
      assert.ok(value.trim(), `${locale}: ${key}`)
      assert.deepEqual((value.match(/\{[A-Za-z0-9]+\}/g) ?? []).sort(), (key.match(/\{[A-Za-z0-9]+\}/g) ?? []).sort(), `${locale}: ${key}`)
      assert.doesNotMatch(value, /ZXQ\d|QXZ/, `${locale}: ${key}`)
    }
  }
})

test('no shipped value keeps the encoding damage that turns letters into question marks', () => {
  // A bad import wrote an ASCII '?' where the source had a letter (German "einschließen" became
  // "einschlie?en"). A key only carries the question marks it was written with.
  for (const locale of ['zh-Hans', 'zh-Hant', 'ja', 'ko', 'fr', 'de', 'es', 'pt-BR', 'ru']) {
    for (const [key, value] of Object.entries(read(locale))) {
      assert.ok(!value.includes('?') || key.includes('?'), `${locale}: ${key} → ${value}`)
      assert.ok((value.match(/\?/g) ?? []).length <= (key.match(/\?/g) ?? []).length, `${locale}: ${key} → ${value}`)
    }
  }
})

test('Arabic covers a start of the interface and keeps its tokens', () => {
  // Arabic is still filling in, so its missing keys read English; what it has must be real and keep its tokens.
  const source = read('zh-Hans')
  const catalog = read('ar')
  for (const [key, value] of Object.entries(catalog)) {
    assert.ok(key in source, `ar: unknown key ${key}`)
    assert.ok(value.trim(), `ar: ${key}`)
    assert.deepEqual((value.match(/\{[A-Za-z0-9]+\}/g) ?? []).sort(), (key.match(/\{[A-Za-z0-9]+\}/g) ?? []).sort(), `ar: ${key}`)
  }
  // The chrome every screen shares stays translated as the catalog grows; a new screen adds its words here.
  const chrome = [
    'Activity', 'Add', 'Agent', 'Ask me', 'Back', 'Bots', 'Cancel', 'Close', 'Computers', 'Continue', 'Copy',
    'Default', 'Delete', 'Deny', 'Details', 'Done', 'Library', 'Loading…', 'Memory', 'Model', 'Name', 'Needs you',
    'Report a problem', 'Reply', 'Retry', 'Routines', 'Save', 'Search', 'Settings', 'Screenshot', 'This computer',
    'Turn {n}', 'Usage', 'Voice', '{n} tokens',
    // The report, subscription, brand kits, extensions health, team, routine tools and saved replies screens.
    'Approve', 'Chat', 'Connectors', 'Credentials', 'Edit', 'Error', 'Failed', 'Off', 'On', 'Owner', 'Pause',
    'Review', 'Revoke', 'Rotate', 'Rules', 'Saving…', 'Sending…', 'Signed in', 'Stopped', 'Storage', 'Tasks',
    'This bot', 'Working', 'active', 'Active', 'Check again', 'Checking…',
  ]
  for (const key of chrome) {
    assert.ok(catalog[key]?.trim(), `ar: ${key} is still English`)
  }
})

test('Arabic is written in Arabic and keeps its direction', () => {
  // Arabic mirrors the layout, so an English word left in a value reads the wrong way round inside a
  // right-to-left row. Only the names kept in their own script (English in the language menu,
  // OpenDesign the studio) stay as written.
  const native = new Set(['English', 'OpenDesign'])
  for (const [key, value] of Object.entries(read('ar'))) {
    if (native.has(value)) continue
    assert.match(value, /[\u0600-\u06FF]/, `ar: ${key} → ${value} is still English`)
    assert.ok(!value.includes('\uFFFD'), `ar: ${key} → ${value}`)
    // A product name or a path may sit inside an Arabic sentence; a Latin sentence may not.
    const words = value.split(' ').filter((word) => word.length > 2 && /^[A-Za-z.-]+$/.test(word))
    assert.ok(words.length <= 3, `ar: ${key} → ${value}`)
  }
})
