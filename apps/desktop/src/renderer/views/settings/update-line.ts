/**
 * Which sentence a service's row shows under "Updates": the error it got, the two versions and
 * whether one is newer, or how long ago it was checked. Pure, so every client's wording and the
 * cases that leave one part out are a test.
 */

export interface ServiceUpdateState {
  version: string | null
  latest: string | null
  updateAvailable: boolean
  error: string | null
  checkedAt: number | null
}

export interface UpdateWords {
  /** The absolute time and, when there is one, "3 h ago". */
  when: string | null
  checked: string
  updateAvailable: string
  upToDate: string
  latestRelease: string
  noVersion: string
  notChecked: string
}

/** The line a row shows about its last check. */
export function updateLine(state: ServiceUpdateState, words: UpdateWords): string {
  if (state.error) return state.error
  const checked = words.when ? ` · ${words.checked} ${words.when}` : ''
  if (state.version && state.latest) {
    return state.updateAvailable
      ? `${state.version} → ${state.latest} · ${words.updateAvailable}${checked}`
      : `${state.version} · ${words.upToDate}${checked}`
  }
  if (state.latest) return `${words.latestRelease} ${state.latest}${checked}`
  if (state.version) return `${state.version}${checked}`
  if (words.when) return `${words.noVersion}${checked}`
  return words.notChecked
}
