import assert from 'node:assert/strict'
import { test } from 'node:test'
import { isSheetName, SHEET_LIMIT_BYTES, sheetTooLarge } from './sheet-too-large.ts'

test('a large spreadsheet gets the open/download choice', () => {
  assert.equal(sheetTooLarge('Q3.xlsx', SHEET_LIMIT_BYTES + 1), true)
  assert.equal(sheetTooLarge('data.CSV', 20_000_000), true)
  assert.equal(sheetTooLarge('numbers.numbers', 11 * 1024 * 1024), true)
})

test('a small spreadsheet or a large non-sheet keeps the normal card', () => {
  assert.equal(sheetTooLarge('Q3.xlsx', SHEET_LIMIT_BYTES), false)
  assert.equal(sheetTooLarge('Q3.xlsx', 1000), false)
  assert.equal(sheetTooLarge('movie.mp4', 100_000_000), false)
  assert.equal(sheetTooLarge('Q3.xlsx', NaN), false)
})

test('sheet names are matched by extension, no matter the case', () => {
  assert.equal(isSheetName('a.XLSX'), true)
  assert.equal(isSheetName('a.tsv'), true)
  assert.equal(isSheetName('notes.pdf'), false)
})
