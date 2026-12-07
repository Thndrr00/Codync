import assert from 'node:assert/strict'
import { test } from 'node:test'
import { mergeRosterViews, type RosterView } from './roster-query.ts'
import { RosterViewsModel } from '../store/roster-views.ts'
import type { BotStore } from '../store/bot-store'

/** A minimal BotStore whose `rosterViews`/`saveRosterView`/`deleteRosterView` keep one list per computer. */
function computer(name: string, initial: RosterView[] = []) {
  const views = [...initial]
  const calls: { method: string; body: unknown }[] = []
  const store = {
    computer: { id: name, name },
    ready: async () => ({
      call: async (method: string, body: unknown) => {
        calls.push({ method, body })
        const view = (body as { view?: RosterView }).view
        const id = (body as { id?: string }).id
        if (method === 'saveRosterView' && view) {
          const at = views.findIndex((saved) => saved.id === view.id)
          const withCount = { ...view, count: 1 }
          if (at >= 0) views[at] = withCount
          else views.unshift(withCount)
        }
        if (method === 'deleteRosterView') {
          const at = views.findIndex((saved) => saved.id === id)
          if (at >= 0) views.splice(at, 1)
        }
        return { views: views.map((saved) => ({ ...saved })) }
      },
    }),
    subscribe: () => () => {},
  } as unknown as BotStore
  return { store, calls, views: () => views }
}

test('saving one view on two computers keeps one id, and each host keeps its own copy', async () => {
  const mac = computer('mac')
  const linux = computer('linux')
  const model = new RosterViewsModel()
  model.follow([mac.store, linux.store])
  await model.refresh()

  assert.equal(await model.save({ id: '', name: 'Reviewers', filter: 'attention' }), true)
  const saved = mac.views()
  assert.equal(saved.length, 1)
  const id = saved[0].id
  assert.ok(id.length > 0, 'a client without an id makes one')
  assert.equal(linux.views()[0].id, id, 'the same id reaches every computer')
  const saveBodies = mac.calls.filter((call) => call.method === 'saveRosterView').map((call) => call.body as { view: RosterView })
  assert.equal(saveBodies.length, 1)

  // The merged roster is one row whose badge sums both computers.
  assert.deepEqual(model.views, [{ id, name: 'Reviewers', filter: 'attention', count: 2 }])

  // Deleting it on both computers removes the row; the merge sees nothing left.
  assert.equal(await model.remove(id), true)
  assert.deepEqual(mac.views(), [])
  assert.deepEqual(linux.views(), [])
  assert.deepEqual(model.views, [])
  assert.equal(mergeRosterViews(mac.views(), linux.views()).length, 0)
})

test('a failed save keeps its id so a retry updates the computers it already reached', async () => {
  const mac = computer('mac')
  const model = new RosterViewsModel()
  let offline = true
  const flaky = {
    computer: { id: 'linux', name: 'linux' },
    ready: async () => ({
      call: async (method: string, body: unknown) => {
        if (offline) throw new Error('offline')
        return (await computer('linux').store.ready()).call(method, body)
      },
    }),
    subscribe: () => () => {},
  } as unknown as BotStore
  model.follow([mac.store, flaky])
  await model.refresh()
  assert.equal(await model.save({ id: '', name: 'Mine', filter: 'pinned' }), false)
  const first = mac.views()
  assert.equal(first.length, 1, 'the computer that answered kept the row')

  // Retrying with a blank id reuses the id the first save reached, so no duplicate row appears.
  offline = false
  assert.equal(await model.save({ id: '', name: 'Mine', filter: 'pinned' }), true)
  assert.equal(mac.views().length, 1, 'the retry updated the row instead of adding one')
  assert.equal(mac.views()[0].id, first[0].id)
  assert.deepEqual(model.views.map((view) => view.id), [first[0].id])
})
