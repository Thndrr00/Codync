/**
 * OpenBot 13892: when a Gemini sign-in opens a browser that never returns to the app, the person
 * can paste the address it finally showed. Only `state`, `code` and `error` are kept; the address
 * itself is never stored, logged or sent anywhere but the host's existing sign-in finish method.
 */

import { Observable } from '../../lib/observable.ts'

export interface PastedSignIn {
  state: string
  code: string | null
  error: string | null
}

const MAX_ADDRESS = 8_192

/** The sign-in result in a pasted address, or null when it is not one. Pure. */
export function pastedSignIn(value: string): PastedSignIn | null {
  const raw = value.trim()
  if (!raw || raw.length > MAX_ADDRESS || !URL.canParse(raw)) return null
  const url = new URL(raw)
  if (!['https:', 'http:', 'codync:'].includes(url.protocol)) return null
  const fragment = url.hash.startsWith('#') && url.hash.includes('=') ? url.hash.slice(1) : ''
  const pairs = [...url.searchParams, ...(fragment ? [...new URLSearchParams(fragment)] : [])]
  let state = ''
  let code: string | null = null
  let error: string | null = null
  for (const [name, item] of pairs) {
    if (name === 'state' && !state) state = item
    else if (name === 'code' && !code) code = item
    else if ((name === 'error' || name === 'error_description') && !error) error = item
  }
  if (!state || (!code && !error)) return null
  return { state, code, error }
}

/** One pending paste prompt, shared by every sheet that can start a sign-in. */
export class SignInAddress extends Observable {
  open = false
  value = ''
  error: string | null = null
  #reply: ((answer: PastedSignIn | null) => void) | null = null

  ask() {
    this.#settle(null)
    this.open = true
    this.value = ''
    this.error = null
    this.changed()
    return new Promise<PastedSignIn | null>((resolve) => (this.#reply = resolve))
  }

  set(value: string) {
    this.value = value
    this.error = null
    this.changed()
  }

  submit() {
    const parsed = pastedSignIn(this.value)
    if (!parsed) {
      this.error = 'Paste the http or app address the other browser showed.'
      this.changed()
      return
    }
    this.#settle(parsed)
  }

  close() {
    queueMicrotask(() => this.#settle(null))
  }

  #settle(answer: PastedSignIn | null) {
    const reply = this.#reply
    if (!reply) return
    this.#reply = null
    this.open = false
    this.value = ''
    this.error = null
    this.changed()
    reply(answer)
  }
}

export const signInAddress = new SignInAddress()
