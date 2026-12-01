import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readdirSync, readFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { fileURLToPath } from 'node:url'

/**
 * Static accessibility rules every renderer view keeps, checked on the source so a new view can't
 * slip past them: images say what they show (or `alt=""` when decorative), and a clicked `div` or
 * `span` names its role so VoiceOver, Narrator and Orca announce it. Backdrops (`*-dim`) are
 * exempt: Escape and the dialog's own buttons close them.
 */
const root = fileURLToPath(new URL('..', import.meta.url))

function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name)
    if (entry.isDirectory()) return entry.name === 'demo' ? [] : sources(path)
    return entry.name.endsWith('.tsx') ? [path] : []
  })
}

/** Each opening tag of `name`, up to its closing `>` outside `{…}` expressions. */
function openingTags(text: string, name: string): { tag: string; line: number }[] {
  const tags: { tag: string; line: number }[] = []
  const pattern = new RegExp(`<${name}(?=[\\s>/])`, 'g')
  for (const match of text.matchAll(pattern)) {
    let depth = 0
    let end = match.index + match[0].length
    for (; end < text.length; end++) {
      const char = text[end]
      if (char === '{') depth++
      else if (char === '}') depth--
      else if (char === '>' && depth === 0) break
    }
    tags.push({ tag: text.slice(match.index, end + 1), line: text.slice(0, match.index).split('\n').length })
  }
  return tags
}

function violations(check: (tag: string) => string | null): string[] {
  return sources(root).flatMap((file) => {
    const text = readFileSync(file, 'utf8')
    return ['img', 'div', 'span'].flatMap((name) => openingTags(text, name)
      .map(({ tag, line }) => ({ problem: check(tag), line }))
      .filter((hit) => hit.problem)
      .map((hit) => `${relative(root, file)}:${hit.line} ${hit.problem}`))
  })
}

test('the tag reader keeps arrow functions and nested JSX inside one tag', () => {
  const [tag] = openingTags('<div onClick={() => a > b ? <i/> : null} role="button">x</div>', 'div')
  assert.equal(tag?.tag, '<div onClick={() => a > b ? <i/> : null} role="button">')
})

test('every image has alt text', () => {
  assert.deepEqual(violations((tag) => tag.startsWith('<img') && !/\balt=/.test(tag) ? 'image without alt' : null), [])
})

test('a clicked div or span names its role', () => {
  assert.deepEqual(violations((tag) => {
    if (!/^<(div|span)\b/.test(tag) || !/\bonClick=/.test(tag)) return null
    if (/\brole=/.test(tag) || /className="[^"]*-dim\b/.test(tag)) return null
    return 'clickable element without role'
  }), [])
})
