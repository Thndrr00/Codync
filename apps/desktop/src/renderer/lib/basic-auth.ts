/**
 * HTTP Basic auth sign-in card over the browser's address bar (OpenBot 0.70.0, #8462). The card is
 * offered for an HTTPS page only: sending a password to a plain HTTP address would expose it.
 */
export interface BasicAuthDecision {
  title: string
  host: string
  realm: string
  detail: string
}

export function basicAuth(url: string, scheme = 'basic', realm = ''): BasicAuthDecision | null {
  if (scheme.toLowerCase() !== 'basic') return null
  let parsed: URL
  try {
    parsed = new URL(url)
  } catch {
    return null
  }
  if (parsed.protocol !== 'https:') return null
  return {
    title: 'Sign in to',
    host: parsed.host,
    realm: realm.trim(),
    detail: 'Enter the username and password for this site.',
  }
}

/** A page that needs credentials keeps its path and query; the scheme stays HTTPS. */
export function basicAuthAddress(url: string, username: string, password: string): string | null {
  if (!basicAuth(url)) return null
  const parsed = new URL(url)
  parsed.username = encodeURIComponent(username)
  parsed.password = encodeURIComponent(password)
  return parsed.toString()
}
