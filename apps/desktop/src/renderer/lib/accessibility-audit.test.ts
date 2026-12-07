import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'

/** Every screen the clients share keeps its row in the audit, and the audit says what it is. */
const audit = readFileSync(new URL('../../../../../docs/features/accessibility.md', import.meta.url), 'utf8')

test('the per-screen audit keeps a row for every shared screen', () => {
  for (const screen of [
    'Bot roster, sections, computer headings',
    'Conversation, messages, tool cards',
    'Composer, attachments, dictation',
    'Approvals and questions',
    'Call bar and call conversation',
    'Settings and language',
    'Library, artifacts and review',
    'Routines and flows',
    'Computers and access',
    'Usage and diagnostics',
    'Report a problem',
    'Codync Cloud (subscription)',
    'Brand kits',
    'Extensions health',
    'Team, tasks, handoffs and roles',
    'Full conversation, turn usage and versions',
  ]) {
    assert.match(audit, new RegExp(`^\\| ${screen.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')} \\|`, 'm'), `${screen} has a row`)
  }
})

test('the audit records that a device walk is not a source-level check', () => {
  assert.match(audit, /## How this audit was made/)
  assert.match(audit, /device walkthrough/i)
})
