import assert from 'node:assert/strict'
import { test } from 'node:test'
import { mermaidFade } from './mermaid-fade.ts'

test('a short Mermaid diagram keeps a plain frame', () => {
  assert.deepEqual(mermaidFade(8), { faded: false, arrow: false, className: 'md-mermaid' })
})

test('a tall diagram fades at the bottom with a scroll arrow', () => {
  assert.deepEqual(mermaidFade(30), { faded: true, arrow: true, className: 'md-mermaid tall' })
  assert.deepEqual(mermaidFade(17, 16), { faded: true, arrow: true, className: 'md-mermaid tall' })
  assert.deepEqual(mermaidFade(16, 16), { faded: false, arrow: false, className: 'md-mermaid' })
})

test('a broken or negative line count stays short', () => {
  assert.deepEqual(mermaidFade(NaN), { faded: false, arrow: false, className: 'md-mermaid' })
  assert.deepEqual(mermaidFade(-5), { faded: false, arrow: false, className: 'md-mermaid' })
  assert.deepEqual(mermaidFade(Infinity), { faded: false, arrow: false, className: 'md-mermaid' })
})
