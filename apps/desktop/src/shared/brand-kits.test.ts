import assert from 'node:assert/strict'
import { test } from 'node:test'
import {
  brandKitBotsLine,
  brandKitDetailOf,
  brandKitFontDetail,
  brandKitFontsLine,
  brandKitLogoKind,
  brandKitLogosLine,
  brandKitSiteAssetsOf,
  brandKitsOf,
  cssTokenGroups,
} from './brand-kits.ts'

const row = {
  id: 'kit-acme-1a2b',
  name: 'Acme',
  description: 'The site and the deck',
  base: 'neutral',
  systemId: 'kit-acme-1a2b',
  swatch: { background: '#ffffff', surface: '#f4f4f4', text: '#141414', accent: '#ff4d00' },
  rules: ['Use the accent for actions only.'],
  logos: [{ kind: 'icon', url: 'https://acme.example/favicon.ico' }],
  fonts: [{ family: 'Inter', role: 'heading', available: true, fallback: 'Inter' }],
  bots: [{ id: 'b1', name: 'Mika', kind: 'bot' }],
  createdAt: 1,
  updatedAt: 2,
}

test('a brand kit row keeps its palette, marks, fonts, rules and followers', () => {
  const [kit] = brandKitsOf({ kits: [row], count: 1 })
  assert.equal(kit.name, 'Acme')
  assert.equal(kit.swatch.accent, '#ff4d00')
  assert.deepEqual(kit.logos, [{ kind: 'icon', url: 'https://acme.example/favicon.ico' }])
  assert.equal(kit.fonts[0].available, true)
  assert.equal(brandKitBotsLine(kit), 'Mika')
  assert.equal(brandKitLogosLine(kit), '1 logo')
  assert.equal(brandKitFontsLine(kit), 'Inter (heading)')
  assert.equal(brandKitFontDetail(kit.fonts[0]), 'heading · installed')
  assert.equal(brandKitLogoKind('wordmark'), 'Wordmark')
})

test('a kit from an older host or without an id is left out', () => {
  assert.deepEqual(brandKitsOf(null), [])
  assert.deepEqual(brandKitsOf({}), [])
  assert.deepEqual(brandKitsOf({ kits: [null, 'x', { name: 'No id' }, { id: '' }] }), [])
  const [bare] = brandKitsOf({ kits: [{ id: 'kit-bare' }] })
  assert.equal(bare.name, 'kit-bare')
  assert.equal(bare.base, 'neutral')
  assert.deepEqual(bare.rules, [])
  assert.equal(brandKitBotsLine(bare), 'No bot follows it yet')
  assert.equal(brandKitLogosLine(bare), 'No logo listed')
  assert.equal(brandKitFontsLine(bare), 'No font listed')
})

test('the detail keeps resolved and base tokens so an editor can tell an override from inheritance', () => {
  const detail = brandKitDetailOf({
    kit: { ...row, overrides: { colors: { 'color-accent': '#ff4d00' } } },
    tokens: { colors: { 'color-accent': '#ff4d00' }, type: {}, shape: {}, layout: {} },
    baseTokens: { colors: { 'color-accent': '#000000' }, type: {}, shape: {}, layout: {} },
    css: ':root { --color-accent: #ff4d00; }',
    designMd: '# Acme',
    filenames: { tokens: 'tokens.css', design: 'DESIGN.md' },
  })
  assert.equal(detail?.kit.overrides?.colors?.['color-accent'], '#ff4d00')
  assert.equal(detail?.tokens.colors['color-accent'], '#ff4d00')
  assert.equal(detail?.baseTokens.colors['color-accent'], '#000000')
  assert.equal(detail?.css.includes('--color-accent'), true)
  assert.equal(brandKitDetailOf({ kit: { name: 'No id' } }), null)
})

test('a tokens.css sheet is grouped so a new kit can start from its base', () => {
  const groups = cssTokenGroups(`:root {
    color-scheme: light;
    --color-background: #ffffff;
    --font-heading: Inter, sans-serif;
    --text-body-size: 15px;
    --radius-sm: 6px;
    --space-base: 8px;
  }`)
  assert.deepEqual(groups.colors, { 'color-background': '#ffffff' })
  assert.deepEqual(groups.type, { 'font-heading': 'Inter, sans-serif', 'text-body-size': '15px' })
  assert.deepEqual(groups.shape, { 'radius-sm': '6px' })
  assert.deepEqual(groups.layout, { 'space-base': '8px' })
  assert.deepEqual(cssTokenGroups(''), { colors: {}, type: {}, shape: {}, layout: {} })
})

test('site extraction keeps the marks and families a person can add to a kit', () => {
  const assets = brandKitSiteAssetsOf({
    url: 'https://acme.example',
    host: 'acme.example',
    logos: [{ kind: 'icon', url: 'https://acme.example/favicon.ico' }, { kind: '', url: 'https://acme.example/mark.png' }],
    fonts: [{ family: 'Inter', role: 'body', available: false, fallback: 'sans-serif' }],
    licenseWarning: 'Logos belong to their owners.',
  })
  assert.equal(assets?.host, 'acme.example')
  assert.deepEqual(assets?.logos[1], { kind: 'logo', url: 'https://acme.example/mark.png' })
  assert.equal(assets?.fonts[0].available, false)
  assert.equal(brandKitSiteAssetsOf({ host: 'acme.example' }), null)
})
