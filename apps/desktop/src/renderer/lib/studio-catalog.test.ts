import assert from 'node:assert/strict'
import { test } from 'node:test'
import { catalogDetail } from './studio-catalog.ts'

test('a catalog line shows the count and at most three names', () => {
  assert.equal(catalogDetail(3, ['Logo', 'Deck', 'Poster', 'Menu'], 'Not reported'), '3 · Logo, Deck, Poster')
})

test('a catalog line without names is just the count', () => {
  assert.equal(catalogDetail(0, [], 'Not reported'), '0')
  assert.equal(catalogDetail(12, ['  '], 'Not reported'), '12')
})

test('an unreported catalog count keeps the missing text', () => {
  assert.equal(catalogDetail(null, ['Logo'], 'Not reported'), 'Not reported')
  assert.equal(catalogDetail(undefined, undefined, 'Not reported'), 'Not reported')
})
