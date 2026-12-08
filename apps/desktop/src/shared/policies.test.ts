import assert from 'node:assert/strict'
import { test } from 'node:test'
import { blankPolicy, cleanPolicy, fromPreset, type PolicyPreset } from './policies.ts'

const preset: PolicyPreset = {
  id: 'noShell',
  name: 'No shell',
  about: 'Shell commands are refused.',
  expression: 'tool.kind == "execute"',
  effect: 'deny',
  message: 'Shell commands are off.',
}

test('a new rule is CEL unless the person picks Cedar', () => {
  assert.equal(blankPolicy().language, 'cel')
  assert.equal(fromPreset(preset).language, 'cel')
})

test('saving keeps the language the rule was written in', () => {
  const draft = { ...blankPolicy(), language: 'cedar' as const, expression: ' permit(principal, action, resource); ' }
  const cleaned = cleanPolicy(draft)
  assert.equal(cleaned.language, 'cedar')
  assert.equal(cleaned.expression, 'permit(principal, action, resource);')
})
