import assert from 'node:assert/strict'
import { test } from 'node:test'
import { thinkingText } from './thinking-text.ts'

test('thinking steps read without markdown marks and keep their lines', () => {
  assert.equal(thinkingText('**Checking files**\n- `src/app.ts`\n- the build'), 'Checking files\nsrc/app.ts\nthe build')
  assert.equal(thinkingText('1. Read the log\n2. Retry'), 'Read the log\nRetry')
  assert.equal(thinkingText('> quoted\n### Heading'), 'quoted\nHeading')
  assert.equal(thinkingText('2 * 3 = 6, snake_case stays'), '2 * 3 = 6, snake_case stays')
})

test('a thought with only a comment is not a step, and the raw text stays for the trace title', () => {
  assert.equal(thinkingText('<!-- internal note -->'), '')
  assert.equal(thinkingText('  \n\t'), '')
  assert.equal(thinkingText('Reads the file\n\n<!-- more? -->\nThen edits'), 'Reads the file\n\nThen edits')
  assert.equal(thinkingText('Reads\n<!-- one\ntwo -->\nThen edits'), 'Reads\nThen edits')
})
