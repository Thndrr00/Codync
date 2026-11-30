/**
 * Pure wording for a connector's row and its Test connection result (OpenBot 15267/15864/17363).
 * A saved sign-in is not a working one: an `auth` failure or a stored-but-signed-out server is
 * marked "Sign-in needed" instead of showing a generic failure. A sign-in server that refuses to
 * register Codync is marked "Sign-in app needed" and offers the same saved keys as its sign-in app
 * form — no new setting is introduced here.
 */

import type { InstalledConnector } from './market-models'

export const SIGN_IN_NEEDED = 'Sign-in needed'
/** The sign-in server refused to register Codync, so the server needs its own sign-in app (OpenBot 17363). */
export const SIGN_IN_APP_NEEDED = 'Sign-in app needed'
export const SIGN_IN_FIELDS_NOTE = 'If this server needs a sign-in app, add its client id and secret here.'
export const TEST_CONNECTION_SIGN_IN = 'Sign in to this connection before checking it.'

export interface ConnectorStatus {
  label: string
  needsSignIn: boolean
}

/** What the installed row says, and whether it needs a person to sign in. */
export function connectorStatus(c: InstalledConnector): ConnectorStatus {
  if (c.lastFailure?.kind === 'auth' || c.auth === 'signedOut') return { label: SIGN_IN_NEEDED, needsSignIn: true }
  if (c.lastFailure) return { label: `${c.lastFailure.kind.toUpperCase()}: ${c.lastFailure.message}`, needsSignIn: false }
  return { label: c.command ?? c.url ?? c.description ?? '', needsSignIn: false }
}

/**
 * OpenBot 17363: Test connection also asks the sign-in server whether it can register Codync. Its
 * refusal is worded by the host ("refused the registration", "doesn't let new apps sign in", or
 * "add a sign-in app to it"), and those words select the sign-in app form instead of a plain
 * "Sign-in needed". Only the host's own phrases count; no page text reaches this decision.
 */
export function signInAppRefused(message: string | null | undefined): boolean {
  const text = (message ?? '').toLowerCase()
  return text.includes('refused the registration')
    || text.includes("doesn't let new apps sign in")
    || text.includes('add a sign-in app to it')
}

/**
 * The fields shown under a failed Test connection. An auth failure, or a refused sign-in app, on a
 * remote server that actually saved fields gets them; a command server's env keys and every other
 * failure keep their own row. Values are never in this list, only their names.
 */
export function signInFieldsOnFailure(c: InstalledConnector, signInApp = false): string[] {
  if ((!signInApp && c.lastFailure?.kind !== 'auth') || !c.url) return []
  return [...(c.keys ?? [])].sort()
}

/** The text shown when a check on a signed-out server is skipped, or when its sign-in app is refused. */
export function verifyOutcome(c: InstalledConnector, ok: boolean, failure: string | null = null): string {
  if (ok) return 'Connected'
  if (signInAppRefused(failure)) return SIGN_IN_APP_NEEDED
  return c.auth === 'signedOut' ? TEST_CONNECTION_SIGN_IN : 'Test connection failed. Check the server and its sign-in.'
}
