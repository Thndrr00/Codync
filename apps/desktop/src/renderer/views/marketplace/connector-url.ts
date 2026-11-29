/**
 * OpenBot triage-16362: an MCP server that expects `?token=` in its address stops working if a
 * client moves that token into an `Authorization` header. The address is saved exactly as typed,
 * and a bearer header that would override it is dropped for that server only. Pure and bounded.
 */

const TOKEN_QUERY = /^(token|access_token|api_key)$/i
const BEARER_HEADER = /^(authorization|proxy-authorization)$/i

/** Whether this server's token is part of its address. */
export function urlHasToken(value: string): boolean {
  const raw = value.trim()
  if (!URL.canParse(raw)) return false
  for (const [name] of new URL(raw).searchParams) if (TOKEN_QUERY.test(name)) return true
  return false
}

/** The URL and headers to save: the full address stays intact; no bearer header shadows a query token. */
export function mcpTarget(value: string, headers: Record<string, string>): { url: string; headers: Record<string, string> } {
  const url = value.trim()
  if (!urlHasToken(url)) return { url, headers: { ...headers } }
  const kept: Record<string, string> = {}
  for (const [name, header] of Object.entries(headers)) if (!BEARER_HEADER.test(name)) kept[name] = header
  return { url, headers: kept }
}
