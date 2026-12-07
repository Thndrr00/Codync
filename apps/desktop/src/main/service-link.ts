import { SERVICES } from '../shared/services.ts'

/**
 * A `codync://services/<id>` link, kept apart from Electron so what the app accepts is a test and
 * not a guess. Anything else (a marketplace link, a sign-in callback) is not ours.
 */
export function serviceLinkId(url: string): string | null {
  let parsed: URL
  try {
    parsed = new URL(url)
  } catch {
    return null
  }
  const scheme = parsed.protocol.replace(':', '').toLowerCase()
  if (scheme !== 'codync' && scheme !== 'codync-dev') return null
  if (parsed.hostname !== 'services') return null
  const id = parsed.pathname.split('/').filter(Boolean)[0]
  return id && SERVICES.some((service) => service.id === id) ? id : null
}
