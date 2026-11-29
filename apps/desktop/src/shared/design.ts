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
export type DesignStudioStatus = DesignSource & {
  /** `studioOffline` is on: keep the cached artifact page while the daemon is down. */
  offline?: boolean
  /** The cached page's title, when there is one. */
  cachedTitle?: string | null
}

/**
 * One daemon `openDesignSources` lists: the studio Codync runs and the person's own saved connection.
 * No token crosses this type; only the main process reads `designStudio`.
 */
export interface OpenDesignSource {
  id: 'managed' | 'user'
  kind: 'managed' | 'user'
  name: string
  configured: boolean
  url?: string | null
  healthy: boolean
  /** The daemon the host reads projects from right now. */
  active: boolean
}

/** `openDesignSources`: every daemon the Settings picker offers. */
export interface OpenDesignSources {
  sources: OpenDesignSource[]
  /** `managed`, `user`, or `none` when neither is connected. */
  active: string
}

/** One folder in the managed studio's `projects/` (`studioProjects`). */
export interface StudioProject {
  id: string
  name: string
  path?: string
}

/** `studioCatalog`: how many skills, templates, plugins and media models the studio reports. */
export interface StudioCatalog {
  skills: number | null
  /** The first names the studio reports, for the card's caption. */
  skillNames?: string[]
  templates: number | null
  templateNames?: string[]
  plugins: number | null
  media: { images: number | null; videos: number | null } | null
}

/** One zip Codync kept of the studio's data folder (`openDesignBackups`). */
export interface OpenDesignBackup {
  name: string
  path: string
  size: number
  /** When the zip was written (ms); null when the filesystem doesn't say. */
  createdAt: number | null
}

/** `openDesignBackups`: the five newest zips beside the data folder. */
export interface OpenDesignBackups {
  backups: OpenDesignBackup[]
  /** The folder the zips live in. */
  path?: string
  /** One sentence when no backup exists yet or the folder can't be read. */
  message?: string
  /** `backupOpenDesign` only: the zip this run wrote. */
  created?: string
}

/** `studioRenders`: the queue the studio wrote, or an empty list and one sentence. */
export interface StudioRenders {
  renders: unknown[]
  path?: string
  message?: string
}

/** The cached artifact page the start page shows while the daemon is down (`studioOffline`). */
export interface OfflineArtifactPage {
  title: string
  html: string
}

/** The channel the managed engine follows (`openDesignUpdatePolicy`). */
export type OpenDesignChannel = 'stable' | 'prerelease'

/** Where an install is, as the host reports it while the card shows progress. */
export type OpenDesignUpdatePhase =
  | 'idle'
  | 'checking'
  | 'downloading'
  | 'verifying'
  | 'unpacking'
  | 'testing'
  | 'switching'
  | 'done'
  | 'failed'

/**
 * The managed engine's updater (`openDesignUpdatePolicy`, `openDesignUpdateCheck`,
 * `openDesignUpdateApply`): the channel and pin the person chose, what the last check found and
 * where the last install got to.
 */
export interface OpenDesignUpdateState {
  channel: OpenDesignChannel
  /** `major.minor` the updater stays on; null follows the channel wherever it goes. */
  minorPin: string | null
  /** Check and install by itself once a day. */
  auto: boolean
  /** The version the host runs; null when no install is present. */
  installed: string | null
  /** The newest release this channel and pin accept; null before the first check. */
  latest: string | null
  /** `latest` is ahead of `installed`. */
  available: boolean
  /** The release's notes, for the card. */
  notes: string | null
  /** The archive an install downloads; `checksum` says the release carries one. */
  /** `manual`: the release ships a desktop installer Codync can't unpack; the card links to it. */
  asset: { name: string; url: string; size: number; checksum?: boolean; manual?: boolean } | null
  phase: OpenDesignUpdatePhase
  /** One sentence from the last failed check or install. */
  error: string | null
  /** When the last check finished (ms); null before the first one. */
  checkedAt: number | null
}

/** The OpenDesign studio Codync runs on this computer (`openDesignStatus`): where it is, whether it
 * answers, the end of its output and the space its data folder uses.
 */
export interface OpenDesignState {
  /** It starts with the host from now on. */
  enabled: boolean
  /** Keep the last artifact page in the window while the daemon is down (`studioOffline`). */
  offline?: boolean
  state: 'stopped' | 'starting' | 'running' | 'missing' | 'error'
  /** Why it isn't running; `missing` carries the one-sentence install path. */
  error: string | null
  /** Its own web UI; null unless it's running. */
  url: string | null
  port: number
  /** The install folder the host runs, or the one it expects. */
  path: string | null
  /** The version in that folder's `package.json`; null when there is none. */
  version?: string | null
  /** The data folder (`OD_DATA_DIR`) whose projects the host can share; null on an older host. */
  dataPath?: string | null
  /** The end of the daemon's output, for Settings → OpenDesign → Log. */
  logTail: string
  /** Bytes under the daemon's data folder. */
  space: number
  /** The managed engine's updater; null on a host that predates it. */
  update?: OpenDesignUpdateState | null
}

/** The account behind OpenDesign's plan, as its daemon reports it (`openDesignAccount`). */
export interface OpenDesignAccountUser {
  id: string
  email: string
  name?: string
  image?: string | null
  plan?: string
}

/**
 * The optional OpenDesign account bridge. `supported` is false on a build without the account
 * runtime, and the local studio keeps working; `signedIn` and `plan` are only what the daemon
 * reports.
 */
export interface OpenDesignAccount {
  /** This computer has an OpenDesign daemon to ask. */
  configured: boolean
  /** That daemon can sign in and report a plan. */
  supported: boolean
  signedIn: boolean
  /** `authenticated`, `signed_out` or `reauth_required`. */
  session?: string
  user: OpenDesignAccountUser | null
  /** `design`, `go`, … as OpenDesign names it. */
  plan?: string | null
  /** Wallet balance in USD, as OpenDesign reports it. */
  balanceUsd?: string | null
  loginInFlight: boolean
  /** Where the person finishes the device sign-in, while one is running. */
  activationUrl?: string | null
  userCode?: string | null
  browserOpenFailed?: boolean
  /** The OpenDesign web console for plan and billing links. */
  consoleOrigin?: string | null
  /** Why the account isn't available; the local studio still works. */
  reason?: string | null
  /** Whether this answer started a sign-in (`openDesignSignIn`). */
  started?: boolean
}

/** One pinned local build of the studio (`~/.codync/opendesign/versions/<version>`). */
export interface OpenDesignVersion {
  version: string
  path: string
  /** The build the host is running now. */
  current: boolean
}

/** `openDesignUpdate`: the installed version and the newer build already on this computer. */
export interface OpenDesignUpdate {
  installed: string | null
  /** The newest local build ahead of `installed`; null when there is none. */
  available: string | null
  versions: OpenDesignVersion[]
}

/** One of OpenDesign's own projects (`designProjects`), as the bot's project picker lists it. */
export interface DesignProject {
  id: string
  name: string
}

/**
 * A design project shared with this computer's team (`designProjectsShared`): a bot workspace folder, the
 * artifacts its bots published and the design system they follow. Local to this computer: nothing syncs
 * to your other computers or the cloud.
 */
export interface SharedDesignProject {
  id: string
  name: string
  /** The workspace folder the project's bots read. */
  path: string
  /** The bots that read it, as the user sees them. */
  members: Array<{ id: string; name: string }>
  /** The artifacts its member bots published. */
  artifactCount: number
}

/** One entry in `designSystems`: a built-in or imported system the picker offers. */
export interface DesignSystem {
  id: string
  name: string
  description: string
  swatch: { background: string; surface: string; text: string; accent: string }
}

/**
 * `importDesignFolder`'s answer: the saved system, the folder it was read from and which of its files
 * became the swatch. `updated` is true when the same folder was imported before.
 */
export interface ImportedDesignFolder {
  system: DesignSystem
  path: string
  /** `manifest.json`, `DESIGN.md` or `design.md`. */
  manifest: string
  /** The sheet that filled colors, or null when the folder has none. */
  tokens: string | null
  updated: boolean
}

/** The projects in a `designProjectsShared` answer; an older host has no method, so there are none. */
export function sharedDesignProjectsOf(raw: unknown): SharedDesignProject[] {
  const list = isRecord(raw) && Array.isArray(raw.projects) ? raw.projects : []
  return list.flatMap((item) => {
    if (!isRecord(item) || typeof item.id !== 'string' || !item.id) return []
    const name = typeof item.name === 'string' && item.name.trim() ? item.name.trim() : item.id
    const members = Array.isArray(item.members)
      ? item.members.flatMap((member) => {
          if (!isRecord(member) || typeof member.id !== 'string' || !member.id) return []
          return [{ id: member.id, name: typeof member.name === 'string' ? member.name : member.id }]
        })
      : []
    const count = typeof item.artifactCount === 'number' && Number.isFinite(item.artifactCount) ? item.artifactCount : 0
    return [{ id: item.id, name, path: typeof item.path === 'string' ? item.path : '', members, artifactCount: count }]
  })
}

/** Who reads a project, as its row says it: "Mika, Owen" or "Shared with nobody yet". */
export function sharedDesignProjectMembers(project: SharedDesignProject): string {
  if (!project.members.length) return 'Shared with nobody yet'
  return project.members.map((member) => member.name).join(', ')
}

/** What a project's row counts: "1 artifact" or "4 artifacts". */
export function sharedDesignProjectArtifacts(project: SharedDesignProject): string {
  return project.artifactCount === 1 ? '1 artifact' : `${project.artifactCount} artifacts`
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
