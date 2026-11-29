import assert from 'node:assert/strict'
import { test } from 'node:test'
import { typed_folder } from './folder-path.ts'

test('a typed or pasted folder path opens hidden folders too', () => {
  assert.equal(typed_folder('  ~/.config  '), '~/.config', 'home-relative hidden folder')
  assert.equal(typed_folder('/home/ana/.config'), '/home/ana/.config', 'absolute hidden folder')
  assert.equal(typed_folder('C:\\Users\\ana\\.config'), 'C:\\Users\\ana\\.config', 'Windows drive path')
  assert.equal(typed_folder('.config'), '.config', 'relative hidden folder under the one being browsed')
})

test('an empty or traversing path is not a folder', () => {
  assert.equal(typed_folder('   '), null)
  assert.equal(typed_folder(''), null)
  assert.equal(typed_folder('../secrets'), null, 'no leaving the folder being browsed')
  assert.equal(typed_folder('a/../b'), null)
  assert.equal(typed_folder('bad\0path'), null)
})
