/**
 * OpenBot 15342: the workspace form accepts a typed or pasted folder path, so a hidden folder such
 * as `.config` can be granted even though browsing doesn't list it. Returns the path to open, or
 * null when the input isn't a usable folder. Pure so the rule is testable without a browser.
 */
export function typed_folder(input: string): string | null {
  const path = input.trim()
  if (!path || path.includes('\0')) return null
  // A relative name is resolved against the folder being browsed; `..` would leave it.
  if (path.split(/[\\/]/).includes('..')) return null
  return path
}
