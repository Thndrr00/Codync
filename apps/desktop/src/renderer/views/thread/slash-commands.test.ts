import assert from 'node:assert/strict'
import { test } from 'node:test'
import { groupFastMode } from '../../../shared/fast-mode.ts'
import { normalizeBot } from '../../../shared/models.ts'
import type { HostSlashCommand } from '../../../shared/slash.ts'
import { argumentCommands, builtInCommand, returnRuns, slashCommands as allSlashCommands, slashQuery } from './slash-commands.ts'

const slashCommands = (...args: Parameters<typeof allSlashCommands>) => allSlashCommands(...args).filter((c) => !['replies', 'template'].includes(c.name))

const installed = [
  { id: 'pdf', name: 'PDF', description: 'PDFs' },
  { id: 'code-review', name: 'Code Review', description: '' },
  { id: 'xlsx', name: 'xlsx', description: '' },
]

test('a leading slash opens the list until the name ends', () => {
  assert.equal(slashQuery('/'), '')
  assert.equal(slashQuery('/pd'), 'pd')
  assert.equal(slashQuery('/pdf merge'), null)
  assert.equal(slashQuery('hi /pdf'), null)
})

test('built-in commands come first, then only the bot\'s own skills, by name or title', () => {
  const bot = normalizeBot({ id: 'b', skills: ['pdf', 'code-review'], fastModeSupport: 'offered' })
  assert.deepEqual(slashCommands(bot, '', installed).map((c) => c.name), ['fast', 'pdf', 'code-review'])
  assert.deepEqual(slashCommands(bot, 'review', installed).map((c) => c.name), ['code-review'])
  assert.deepEqual(slashCommands(bot, 'new', installed), [], 'a new session is in the bot\'s menu')
  assert.deepEqual(slashCommands(normalizeBot({ id: 'b', skills: ['pdf'] }), 'xl', installed), [])
  assert.deepEqual(slashCommands(normalizeBot({ id: 'b' }), '', []).map((c) => c.name), ['fast'], 'offered until the agent says otherwise')
  assert.deepEqual(slashCommands(normalizeBot({ id: 'b', fastModeSupport: 'unsupported' }), '', []), [], 'no Fast mode on offer')
})

test('a group lists its bots\' commands: Fast mode for all of them, then every skill one of them has', () => {
  const group = normalizeBot({ id: 'g', kind: 'group', members: ['a', 'b'] })
  const a = normalizeBot({ id: 'a', name: 'Ada', skills: ['pdf'], fastModeSupport: 'offered' })
  const b = normalizeBot({ id: 'b', name: 'Bo', skills: ['pdf', 'xlsx'], fastModeSupport: 'unsupported' })
  assert.deepEqual(slashCommands(group, '', installed, [a, b]).map((c) => c.name), ['fast', 'pdf', 'xlsx'])
  assert.deepEqual(slashCommands(group, '', installed, [b]).map((c) => c.name), ['pdf', 'xlsx'], 'no bot here has Fast mode')
  assert.equal(builtInCommand(group, '/fast', [a, b])?.action.kind, 'fast')
  assert.equal(builtInCommand(group, '/fast', [b]), null)

  const both = [a, normalizeBot({ ...b, fastModeSupport: 'offered' })]
  assert.equal(groupFastMode(both)?.state, 'off')
  assert.equal(groupFastMode([{ ...a, fastMode: true }, both[1]!])?.state, 'off', 'on once every bot has it on')
  const on = both.map((m) => ({ ...m, fastMode: true }))
  assert.equal(groupFastMode(on)?.state, 'on')
  const refused = groupFastMode([on[0]!, { ...on[1]!, fastModeSupport: 'refused', fastModeIssue: 'quota' }])
  assert.equal(refused?.state, 'refused')
  assert.match(refused?.detail ?? '', /^Bo: The agent turned it off: quota/)
  assert.deepEqual(groupFastMode([a, b])?.members.map((m) => m.id), ['a'], 'only the bots that have it')
})

test('sending just a built-in command runs it; anything else is a message', () => {
  const bot = normalizeBot({ id: 'b', fastModeSupport: 'offered' })
  assert.equal(builtInCommand(bot, '/fast ')?.action.kind, 'fast')
  assert.equal(builtInCommand(bot, '/new'), null, 'reaches the agent as typed')
  assert.equal(builtInCommand(bot, '/fast please'), null)
  assert.equal(builtInCommand(normalizeBot({ id: 'b', fastModeSupport: 'unsupported' }), '/fast'), null, 'without Fast mode it reaches the agent')
})

test('Return runs the highlighted command, but sends a skill already typed out', () => {
  const bot = normalizeBot({ id: 'b', skills: ['pdf'], fastModeSupport: 'offered' })
  const [fast, pdf] = slashCommands(bot, '', installed)
  assert.equal(returnRuns(fast!, '/'), true)
  assert.equal(returnRuns(pdf!, '/pd'), true)
  assert.equal(returnRuns(pdf!, '/pdf'), false)
})

test('saved replies and prompt templates open from slash or the send button without an agent turn', () => {
  const bot = normalizeBot({ id: 'b', fastModeSupport: 'unsupported' })
  const replies = allSlashCommands(bot, 'repl', []).find((c) => c.name === 'replies')
  assert.equal(replies?.action.kind, 'replies')
  assert.equal(builtInCommand(bot, '/replies')?.action.kind, 'replies')
  assert.equal(returnRuns(replies!, '/replies'), true)
  assert.equal(builtInCommand(bot, '/template')?.action.kind, 'template')
  assert.equal(returnRuns(builtInCommand(bot, '/template')!, '/template'), false, 'the picker always opens')
})

test('an argument completes with the host\'s own values for that command', () => {
  const catalog: HostSlashCommand[] = [
    { name: 'fast', title: 'Fast mode', detail: '', kind: 'builtin', args: [{ name: 'state', placeholder: 'on or off', required: false, values: ['on', 'off'] }] },
    { name: 'template', title: 'Prompt template', detail: '', kind: 'builtin', args: [{ name: 'name', placeholder: 'a prompt template', required: true, values: ['Review', 'Ship'] }] },
    { name: 'replies', title: 'Saved replies', detail: '', kind: 'builtin', args: [{ name: 'query', placeholder: 'part of a name', required: false, values: [] }] },
  ]
  assert.deepEqual(argumentCommands(catalog, '/fast '), null, 'nothing yet after the space')
  assert.deepEqual(argumentCommands(catalog, '/fast o'), { command: catalog[0]!, partial: 'o', values: ['on', 'off'] })
  assert.deepEqual(argumentCommands(catalog, '/fast of')?.values, ['off'])
  assert.deepEqual(argumentCommands(catalog, '/template s')?.values, ['Ship'])
  assert.equal(argumentCommands(catalog, '/template'), null, 'still the bare command')
  assert.equal(argumentCommands(catalog, '/replies x'), null, 'no listed values')
  assert.equal(argumentCommands(catalog, '/unknown x'), null)
})
