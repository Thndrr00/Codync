/**
 * A backup zip's readable name: `<time>-<version>.zip` becomes "OpenDesign 0.27.1" or
 * "Manual backup". Anything else keeps its file name.
 */
export function backupLabel(name: string): string {
  const match = name.match(/^\d+-(.+)\.zip$/i)
  if (!match) return name
  return match[1].toLowerCase() === 'manual' ? 'Manual backup' : `OpenDesign ${match[1]}`
}
