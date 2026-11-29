/**
 * One line for the studio catalog card: the count, then up to three names the studio reports.
 * A count the build doesn't report keeps the card's own "Not reported" text.
 */
export function catalogDetail(
  count: number | null | undefined,
  names: string[] | undefined,
  missing: string,
): string {
  if (count === null || count === undefined) return missing
  const shown = (names ?? []).map((name) => name.trim()).filter(Boolean).slice(0, 3)
  return shown.length ? `${count} · ${shown.join(', ')}` : String(count)
}
