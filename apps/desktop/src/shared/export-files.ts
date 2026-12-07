/** Text files Codync saves through the Save dialog, with the name a dialog shows for each. */
export const TEXT_FILE_KINDS: Record<string, string> = {
  json: 'JSON file',
  csv: 'CSV file',
  md: 'Markdown file',
}

/** The name's extension when it is one Codync saves, else `json` (the account file's own). */
export function exportExtension(name: string): string {
  const extension = name.split('.').pop()?.toLowerCase() ?? ''
  return extension in TEXT_FILE_KINDS && extension !== name.toLowerCase() ? extension : 'json'
}

/** The name a Save dialog offers for `name`: path characters cleaned, capped, with `extension`. */
export function suggestedFileName(name: string, extension: string): string {
  const clean = name.replace(/[/\\\x00-\x1f\x7f]/g, '-').trim().slice(0, 190)
  const base = clean || 'Codync Account'
  if (base.toLowerCase().endsWith(`.${extension}`)) return base
  // Capped without its own extension: say it once, as the dialog's.
  return `${base}.${extension}`
}
