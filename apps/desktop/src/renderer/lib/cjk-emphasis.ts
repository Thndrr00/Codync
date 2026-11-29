/**
 * Underscore emphasis next to CJK text or punctuation (OpenBot 0.70.0, #7015). The chat's emphasis
 * parser keeps `_` literal inside a word so `snake_case` survives; that lookbehind is ASCII-only, so
 * `你好_世界_` never becomes bold. Normalising just those CJK-adjacent markers to `*` lets the existing
 * parser handle them, without touching code spans (the caller splits those out first).
 */
const CJK_ADJACENT = /[\u3000-\u303F\u3400-\u9FFF\uF900-\uFAFF\uFF00-\uFFEF]/

export function cjkEmphasis(text: string): string {
  return text.replace(/_([^_\n]+)_/g, (whole, inner: string, offset: number) => {
    const before = text[offset - 1] ?? ''
    const after = text[offset + whole.length] ?? ''
    return CJK_ADJACENT.test(before) || CJK_ADJACENT.test(after) || CJK_ADJACENT.test(inner) ? `*${inner}*` : whole
  })
}
