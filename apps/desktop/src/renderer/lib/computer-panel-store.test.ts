import { test } from 'node:test'
import assert from 'node:assert/strict'
import type { HostClient } from '../client/host-client'
import { ComputerPanelStore, type ComputerPanelState } from '../store/computer-panel-store.ts'

const state: ComputerPanelState = {
  enabled: true, permissions: { browser: true, files: true, shell: true }, workspace: 'workspace',
  screen: { userControl: false, computerUse: true }, activity: [],
}

test('background polling cannot publish permissions from the middle of a mutation',async()=>{
  const saved=deferred<unknown>()
  const revoked={...state,permissions:{...state.permissions,files:false}}
  const {model,calls}=fixture(async(method)=>method==='updateBot'?saved.promise:structuredClone(revoked))
  const mutation=model.setPermissions(true,revoked.permissions)
  await Promise.resolve();await model.load()
  assert.equal(calls.filter(call=>call.method==='computerPanel').length,0)
  saved.resolve({});await mutation
  assert.equal(calls.filter(call=>call.method==='computerPanel').length,1)
  assert.equal(model.state?.permissions.files,false)
})
function deferred<T>() { let resolve!: (value: T) => void; const promise = new Promise<T>((done) => { resolve = done }); return { promise, resolve } }
test('protected fills send only the immutable entry and owner value and retain no secret in the model',async()=>{
  const {model,calls}=fixture(async()=>({filled:true}))
  await model.protectedBrowser('fillProtectedCode','entry-123','123456')
  const sent=calls.find(call=>call.method==='fillProtectedCode')
  assert.deepEqual(sent?.body,{id:'entry-123',code:'123456'})
  assert.equal(JSON.stringify(model).includes('123456'),false)
})
test('handback distinguishes a preserved session from conservative whole-browser closure',async()=>{
  const {model,calls}=fixture(async(method)=>method==='finishProtectedEntry'?{browserSession:'closed'}:structuredClone(state))
  await model.protectedEntry(null,'entry-123',true)
  assert.deepEqual(calls.find(call=>call.method==='finishProtectedEntry')?.body,{id:'entry-123',keepSession:true})
  assert.match(model.notice??'',/discarded/)
})
function fixture(handle?: (method: string, body: Record<string, unknown>) => Promise<unknown>) {
  const calls: { method: string; body: Record<string, unknown>; timeout?: number }[] = []
  const client = { call: async (method: string, body: Record<string, unknown>, timeout?: number) => {
    calls.push({ method, body, timeout })
    if (handle) return handle(method, body)
    return method === 'computerPanel' ? structuredClone(state) : {}
  } } as unknown as HostClient
  return { model: new ComputerPanelStore('bot', async () => client), calls }
}
test('panel loads actual host state and permission changes are sent as host intents', async () => {
  const { model, calls } = fixture()
  await model.load()
  assert.deepEqual(model.state, state)
  await model.setPermissions(true, { ...state.permissions, shell: false })
  assert.deepEqual(calls.find((call) => call.method === 'updateBot')?.body,
    { id: 'bot', computer: true, computerPermissions: { browser: true, files: true, shell: false } })
})
test('manual entry sends only public site metadata and finishes by immutable entry identity', async () => {
  const { model, calls } = fixture()
  await model.protectedEntry('https://example.com/login')
  await model.protectedEntry(null, 'entry-id')
  assert.deepEqual(calls.find((call) => call.method === 'beginProtectedEntry')?.body, { botId: 'bot', site: 'https://example.com/login' })
  assert.deepEqual(calls.find((call) => call.method === 'finishProtectedEntry')?.body, { id: 'entry-id' })
})
test('a permission mutation supersedes an older background state response', async () => {
  const old = deferred<unknown>()
  let first = true
  const current = { ...state, permissions: { ...state.permissions, shell: false } }
  const { model } = fixture(async (method) => {
    if (method === 'computerPanel' && first) { first = false; return old.promise }
    return method === 'computerPanel' ? current : {}
  })
  const loading = model.load()
  await model.setPermissions(true, current.permissions)
  old.resolve(state)
  await loading
  assert.equal(model.state?.permissions.shell, false)
  assert.equal(model.loading, false)
})
