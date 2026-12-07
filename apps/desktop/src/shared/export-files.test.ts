import assert from 'node:assert/strict'
import { test } from 'node:test'
import { exportExtension, suggestedFileName } from './export-files.ts'

test('a saved file keeps the extension its name carries, and only those Codync knows', () => {
  assert.equal(exportExtension('runs-bot.csv'), 'csv')
  assert.equal(exportExtension('runs-bot.JSON'), 'json')
  assert.equal(exportExtension('notes.md'), 'md')
  // An unknown or missing extension is the account file's JSON, not a guess.
  assert.equal(exportExtension('runs-bot.txt'), 'json')
  assert.equal(exportExtension('runs-bot'), 'json')
  assert.equal(exportExtension(''), 'json')
  // A name that is only an extension isn't one.
  assert.equal(exportExtension('csv'), 'json')
})

test('a save dialog offers a clean name with one extension', () => {
  assert.equal(suggestedFileName('runs-bot.csv', 'csv'), 'runs-bot.csv')
  assert.equal(suggestedFileName('runs-bot', 'csv'), 'runs-bot.csv')
  assert.equal(suggestedFileName('Runs/Bot', 'csv'), 'Runs-Bot.csv', 'path characters never reach the dialog')
  assert.equal(suggestedFileName('', 'json'), 'Codync Account.json')
  const long = suggestedFileName(`a${'b'.repeat(400)}.csv`, 'csv')
  assert.ok(long.length <= 194, 'capped, plus its one extension')
  assert.ok(long.endsWith('.csv'))
  assert.equal(long.slice(0, -4).endsWith('.csv'), false, 'the extension is not doubled')
})
