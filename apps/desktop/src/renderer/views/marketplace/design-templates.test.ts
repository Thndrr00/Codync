import assert from 'node:assert/strict'
import { test } from 'node:test'
import { templatePrompt, withTemplateDraft, type DesignTemplate } from './design-templates.ts'

const template: DesignTemplate = {
  id: 'landing',
  name: 'Landing page',
  mode: 'page',
  scenario: 'marketing',
  description: 'Launch a product, a waitlist or a campaign.',
  outline: [],
}

test('a template asks for itself by name and id', () => {
  assert.equal(templatePrompt(template), 'Use the Landing page template (landing) and make Launch a product, a waitlist or a campaign.')
  assert.equal(
    templatePrompt({ ...template, description: 'No full stop' }),
    'Use the Landing page template (landing) and make No full stop.',
  )
})

test('a template goes after what was already typed', () => {
  assert.equal(withTemplateDraft('', 'Use it.'), 'Use it.')
  assert.equal(withTemplateDraft('   ', 'Use it.'), 'Use it.')
  assert.equal(withTemplateDraft('Half a thought\n', 'Use it.'), 'Half a thought\n\nUse it.')
})
