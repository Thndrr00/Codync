import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

/**
 * The report, subscription and brand kits sheets (and the team screen beside them) hold at the
 * largest Dynamic Type / font-scale size: their headings scale with the text style instead of a
 * fixed point size, and a header or title row grows instead of clipping to one line.
 *
 * SwiftUI scales `.headline`/`.body` with Dynamic Type; a `.system(size:)` heading does not.
 * Compose scales `sp`, so the header only needs to stop forcing a fixed height. The desktop scales
 * its `--text-*` tokens with `--scale`, so the same rules reach it through the shared controls.
 */
const read = (path: string) => readFileSync(new URL(`../../../../../${path}`, import.meta.url), 'utf8')

test('the card heading scales with the text size and wraps when it must', () => {
  const controls = read('apps/ios/Kit/Sources/CodyncUI/Controls.swift')
  const section = controls.slice(controls.indexOf('public struct CardSection'), controls.indexOf('public extension CardSection'))
  assert.doesNotMatch(section, /\.font\(\.system\(size: 15/, 'the card heading is a fixed 15pt font')
  assert.match(section, /\.font\(\.headline\)/, 'the card heading uses the headline text style')
  assert.match(section, /ViewThatFits\(in: \.horizontal\)/, 'a long heading stacks over its accessory')
})

test('a modal title grows instead of clipping to one fixed line', () => {
  const chrome = read('apps/ios/Kit/Sources/CodyncUI/Chrome.swift')
  const modal = chrome.slice(chrome.indexOf('public struct ModalHeader'), chrome.indexOf('public extension ModalHeader'))
  assert.match(modal, /\.lineLimit\(2\)/)
  assert.match(modal, /\.frame\(minHeight: 56\)/, 'the Swift modal header keeps a 56pt minimum, not a fixed height')

  const android = read('apps/android/design/src/main/kotlin/com/codync/android/design/Chrome.kt')
  const header = android.slice(android.indexOf('@Composable fun ModalHeader(title: @Composable'))
  assert.match(header.slice(0, 600), /\.heightIn\(min = 56\.dp\)/, 'the Compose header keeps a minimum height')
})

test('the report actions stack at the largest text size', () => {
  const report = read('apps/ios/Views/ReportProblemView.swift')
  assert.match(report, /@Environment\(\\\.dynamicTypeSize\)/)
  assert.match(report, /typeSize\.isAccessibilitySize/)
})
