import { Observable, useModel } from '../../lib/observable'
import type { BotStore } from '../../store/bot-store'
import { market, needsSignIn, sleep, type InstalledConnector, type InstalledSkill, type MarketApp, type MarketConnector } from './market-models'
import { signInCode } from './sign-in-code'
import { withoutDuplicatePrompt } from './sign-in-url'
import { signInAddress } from './sign-in-address'

/** What's installed on one computer, for the Marketplace and bot settings (kit BotStore's plugin state). */
export class Plugins extends Observable {
  installedConnectors: InstalledConnector[] = []
  installedSkills: InstalledSkill[] = []

  constructor(readonly store: BotStore) {
    super()
  }

  async refresh() {
    const client = this.store.client
    if (!client) return
    const [c, s] = await Promise.allSettled([market.connectors(client), market.skills(client)])
    if (c.status === 'fulfilled') this.installedConnectors = c.value
    if (s.status === 'fulfilled') this.installedSkills = s.value
    this.changed()
  }

  private async after<T>(op: Promise<T>) {
    const result = await op
    await this.refresh()
    return result
  }

  async installConnector(item: MarketConnector, option: string, inputs: Record<string, string>) {
    return this.after(market.installConnector(await this.store.ready(), item.name, option, inputs))
  }

  async addConnector(body: Parameters<typeof market.addConnector>[1]) {
    return this.after(market.addConnector(await this.store.ready(), body))
  }

  async importConnectors(config: string) {
    return this.after(market.importConnectors(await this.store.ready(), config))
  }

  async finishConnectorSignIn(state: string, code: string | null, error: string | null) {
    return this.after(market.finishConnectorSignIn(await this.store.ready(), state, code, error))
  }

  /**
   * Waits while the user signs in in the computer's browser (the host catches the return).
   * A connector with a saved token reads `none` until then, so only `signedIn` ends the wait.
   */
  async waitForSignIn(id: string) {
    for (let i = 0; i < 150; i++) {
      await sleep(2000)
      await this.refresh()
      if (this.installedConnectors.find((c) => c.id === id)?.auth === 'signedIn') return
    }
  }

  /** Test connection: the host checks the handshake and records a classified failure if it fails. */
  async verify(id: string) {
    const result = await this.after(market.verifyConnector(await this.store.ready(), id))
    return result.status
  }

  /**
   * Test connection asks the sign-in server whether it can register Codync (OpenBot 17363). The
   * host answers with a plan or refuses; no browser opens until `signIn` uses the plan.
   */
  async probeSignIn(id: string) {
    return market.connectorSignIn(await this.store.ready(), id)
  }

  /** Saves values for the keys a remote connector already declared; it never adds a new key. */
  async saveFields(id: string, fields: Record<string, string>) {
    await this.after(market.updateConnectorCredentials(await this.store.ready(), id, fields))
  }

  async removeConnector(id: string) {
    await this.after(market.removeConnector(await this.store.ready(), id))
  }

  async installSkill(source: string) {
    await this.after(market.installSkill(await this.store.ready(), source))
  }

  /** Adds a marketplace app as a connector with the values the user typed, and starts its sign-in. */
  async installApp(app: MarketApp, values: Record<string, string>) {
    const value = (id: string) => values[id]?.trim() ?? ''
    const headers: Record<string, string> = {}
    const env: Record<string, string> = {}
    let url = app.server.url ?? null
    for (const field of app.fields) {
      const typed = value(field.id)
      if (field.url) url = typed || url
      else if (field.header) headers[field.header] = typed
      else if (field.env) env[field.env] = typed
    }
    const connector = await this.addConnector({
      name: app.server.name || app.name,
      description: app.description,
      command: app.server.command ?? null,
      args: app.server.args,
      url,
      env,
      headers,
      catalog: app.id,
    })
    if (needsSignIn(connector)) await this.signIn(connector.id)
    return connector
  }

  async addSkill(name: string, description: string, instructions: string) {
    await this.after(market.addSkill(await this.store.ready(), name, description, instructions))
  }

  async removeSkill(id: string) {
    await this.after(market.removeSkill(await this.store.ready(), id))
  }

  /**
   * Signs in to a remote connector (host/src/market/oauth.rs). With an `app` callback the system
   * browser returns `codync://oauth?…` and the code goes to the host; with `host` the browser
   * returns to the host directly and we wait for the connector to flip to signed in.
   * A sign-in with a code (GitHub) shows the code first, then waits the same way.
   * False when the user cancels, so the caller stops there too.
   */
  async signIn(id: string) {
    const plan = await market.connectorSignIn(await this.store.ready(), id)
    if (!URL.canParse(plan.url)) return false
    // A server (Microsoft 365 in particular) may already have a `prompt` param: keep one only.
    const url = withoutDuplicatePrompt(new URL(plan.url)).toString()
    if (plan.code) {
      if (!(await signInCode.ask(plan.code))) return false
      window.codync.app.copy(plan.code)
    }
    if (plan.callback !== 'app') {
      window.codync.app.openExternal(url)
      await this.waitForSignIn(id)
      return true
    }
    let back: string
    try {
      back = await window.codync.app.authenticate(url, window.codync.appScheme)
    } catch {
      // The browser can finish after the app stopped waiting (Gemini in particular). Let the
      // person paste the final address; its state/code go through the same host finish method.
      const pasted = await signInAddress.ask()
      if (!pasted) return false
      await this.finishConnectorSignIn(pasted.state, pasted.code, pasted.error)
      return true
    }
    const items = new URL(back).searchParams
    await this.finishConnectorSignIn(items.get('state') ?? '', items.get('code'), items.get('error_description') ?? items.get('error'))
    return true
  }
}

const byStore = new WeakMap<BotStore, Plugins>()

export function pluginsFor(store: BotStore) {
  let p = byStore.get(store)
  if (!p) byStore.set(store, (p = new Plugins(store)))
  return p
}

/** The store's plugin state, re-rendering on its changes. */
export const usePlugins = (store: BotStore) => useModel(pluginsFor(store))
