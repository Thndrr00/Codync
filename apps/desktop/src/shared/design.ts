/** A local OpenDesign daemon as a design source, as `designSource` reports it, and its projects. */

export interface DesignSource {
  configured: boolean
  /** Loopback only (`http://127.0.0.1:PORT`); absent until one is connected. */
  url?: string | null
  /** OpenDesign answered its health check just now. */
  healthy: boolean
}

/** One of OpenDesign's own projects (`designProjects`), as the bot's project picker lists it. */
export interface DesignProject {
  id: string
  name: string
}

/** `designProjects` passes OpenDesign's JSON through: the list itself, or the list under `projects`. */
export function designProjectsOf(raw: unknown): DesignProject[] {
  const list = Array.isArray(raw) ? raw : isRecord(raw) && Array.isArray(raw.projects) ? raw.projects : []
  return list.flatMap((item) => {
    if (!isRecord(item) || typeof item.id !== 'string' || item.id === '') return []
    return [{ id: item.id, name: typeof item.name === 'string' && item.name !== '' ? item.name : item.id }]
  })
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null
}
