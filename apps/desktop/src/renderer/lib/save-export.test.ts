import assert from 'node:assert/strict'
import { test } from 'node:test'
import { exportName } from './save-export.ts'

test('a studio export keeps a safe title and its own extension', () => {
  assert.equal(exportName('Q3: revenue / costs', 'pdf'), 'Q3- revenue - costs.pdf')
  assert.equal(exportName('  Acme deck  ', 'pptx'), 'Acme deck.pptx')
  assert.equal(exportName('', 'png'), 'OpenDesign.png')
  const long = exportName('x'.repeat(300), 'pdf')
  assert.ok(long.endsWith('.pdf'))
  assert.ok(long.length <= 174)
})
