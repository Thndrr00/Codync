/**
 * The address rules behind the windows that show a page from outside Codync, kept apart from
 * Electron so they can be checked without starting the app.
 */

/** The loopback hosts that mean "this computer" and nothing else. */
const LOOPBACK = new Set(['127.0.0.1', 'localhost', '::1', '[::1]'])

/**
 * A page on this computer, as a URL, or null when it is not one. A dashboard may only open here.
 */
export function localPage(value: string): URL | null {
  let url: URL
  try {
    url = new URL(value)
  } catch {
    return null
  }
  if (url.protocol !== 'http:' && url.protocol !== 'https:') return null
  return LOOPBACK.has(url.hostname.toLowerCase()) ? url : null
}

/** Whether a destination belongs to `origin`; without one, nothing is locked. A broken address isn't. */
export function sameOrigin(origin: string | null | undefined, destination: string): boolean {
  if (!origin) return true
  try {
    return new URL(destination).origin === origin
  } catch {
    return false
  }
}
