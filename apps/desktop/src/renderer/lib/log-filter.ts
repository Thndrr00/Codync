/**
 * The end of the studio's log, optionally only the lines matching a search. A filter keeps the
 * newest matches and never the whole log, so a noisy daemon can't fill the sheet.
 */
export function filterLog(text: string, query: string, limit = 500): string {
  const lines = text.split(/\r?\n/).filter((line) => line.trim().length > 0)
  const needle = query.trim().toLowerCase()
  const matched = needle ? lines.filter((line) => line.toLowerCase().includes(needle)) : lines
  return matched.slice(-limit).join('\n')
}
