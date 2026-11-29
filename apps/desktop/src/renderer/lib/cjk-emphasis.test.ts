import assert from 'node:assert/strict'
import { test } from 'node:test'
import { cjkEmphasis } from './cjk-emphasis.ts'

test('underscore emphasis next to CJK becomes the marker the parser understands', () => {
  assert.equal(cjkEmphasis('你好_世界_。'), '你好*世界*。')
  assert.equal(cjkEmphasis('「_重点_」'), '「*重点*」')
  assert.equal(cjkEmphasis('_中文_ok'), '*中文*ok')
})

test('an underscore inside an ASCII word stays literal', () => {
  assert.equal(cjkEmphasis('snake_case_name'), 'snake_case_name')
  assert.equal(cjkEmphasis('some_file_name.txt'), 'some_file_name.txt')
})

test('existing markers and plain CJK are left alone', () => {
  assert.equal(cjkEmphasis('**加粗** 和 ~~删除~~'), '**加粗** 和 ~~删除~~')
  assert.equal(cjkEmphasis('你好，世界。'), '你好，世界。')
  assert.equal(cjkEmphasis(''), '')
})
