/** A local OpenDesign daemon as a design source, as `designSource` reports it, and its projects. */

export interface DesignSource {
  configured: boolean
  /** Loopback only (`http://127.0.0.1:PORT`); absent until one is connected. */
  url?: string | null
  /** OpenDesign answered its health check just now. */
  healthy: boolean
  /** The OpenDesign Codync runs owns this connection while it runs. */
  managed?: boolean
}

/**
 * `designStudio`'s answer: the connection plus the token, so the desktop's main process can
 * open the daemon's own web UI already signed in. Loopback only; no renderer reads the token.
 */
export interface DesignStudio extends DesignSource {
  /** The stored token, sent as this window's request header. */
  token?: string | null
}

/** What the OpenDesign window's start page shows: the same state, without the token. */
export type DesignStudioStatus = DesignSource

/**
 * The OpenDesign studio Codync runs on this computer (`openDesignStatus`): where it is, whether it
 * answers, the end of its output and the space its data folder uses.
 */
export interface OpenDesignState {
  /** It starts with the host from now on. */
  enabled: boolean
  state: 'stopped' | 'starting' | 'running' | 'missing' | 'error'
  /** Why it isn't running; `missing` carries the one-sentence install path. */
  error: string | null
  /** Its own web UI; null unless it's running. */
  url: string | null
  port: number
  /** The install folder the host runs, or the one it expects. */
  path: string | null
  /** The end of the daemon's output, for Settings → OpenDesign → Log. */
  logTail: string
  /** Bytes under the daemon's data folder. */
  space: number
}

/** One of OpenDesign's own projects (`designProjects`), as the bot's project picker lists it. */
export interface DesignProject {
  id: string
  name: string
}

/** A file the user marked as a bot's design reference (`designReferences`). */
export interface DesignReference {
  /** The attachment's upload id. */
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
