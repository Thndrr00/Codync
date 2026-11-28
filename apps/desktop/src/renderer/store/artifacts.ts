import { readArtifactHTML, type Artifact, type ArtifactApproval, type ArtifactCollection, type ArtifactExport, type ArtifactLinkCheck, type ArtifactOutline, type ArtifactPublicLink, type ArtifactPublicLinkCreated, type ArtifactReviewItem, type ArtifactSearchItem, type LibraryItem } from '@shared/artifacts'
import type { ArtifactAudit, ArtifactMetricsReport, ArtifactVisualBatch } from '@shared/artifact-audit'
import { FILE_CHUNK_SIZE, sha256Hex } from '../../shared/files.ts'
import { zipArchive, zipName, type ZipEntry } from '../../shared/zip.ts'
import type { HostClient } from '../client/host-client'

/** An artifact's HTML as last read; `updatedAt` and `sha256` name the version it is. */
export interface ArtifactHTML { updatedAt: number; sha256: string; bytes: Uint8Array }

/**
 * One computer's artifacts (`host/src/chat/artifacts.rs`): their details by id, from `library`, `readArtifact` and the `artifact`
 * events, and the HTML of each one shown, read again once a newer version is published.
 */
export class Artifacts {
  readonly byId = new Map<string, Artifact>()
  readonly html = new Map<string, ArtifactHTML>()
  readonly failed = new Map<string, string>()
  private reading = new Map<string, Promise<ArtifactHTML>>()
  private changed: () => void
  /** The artifacts waiting for the user's review (`reviewItems`), newest first. */
  readonly review: ArtifactReviewItem[] = []
  /**
   * Whether the viewers still an artifact's own motion (`viewerPreferences`), kept by this computer so every app that
   * shows one follows the same choice. Read once, the first time a frame asks.
   */
  reducedMotion = false
  private preferencesLoaded = false
  private preferencesReading: Promise<void> | null = null
  constructor(changed: () => void) { this.changed = changed }

  upsert(artifact: Artifact) {
    const known = this.byId.get(artifact.id)
    if (known && known.updatedAt > artifact.updatedAt) return
    this.byId.set(artifact.id, artifact)
    this.changed()
  }

  /** The chat's Library (`library`); its artifacts join the ones known here. */
  async library(client: HostClient | null, botId: string): Promise<LibraryItem[]> {
    if (!client) throw new Error('Connect to this computer to see its library')
    const { items } = await client.library(botId)
    for (const item of items) if (item.kind === 'artifact') this.upsert(item.artifact)
    return items
  }

  /** Reads the artifact's HTML in the background unless the newest version known is already here; a failure shows. */
  load(client: HostClient | null, botId: string, id: string, updatedAt = 0) {
    if (this.current(id, updatedAt) || this.reading.has(id) || !client) return
    this.failed.delete(id)
    // The card's chat can differ from the artifact's owner (a group shows a member's card): its details know which bot.
    this.fetch(client, this.byId.get(id)?.botId ?? botId, id).catch((error: unknown) => {
      this.failed.set(id, error instanceof Error ? error.message : String(error))
      this.changed()
    })
  }

  async rename(client: HostClient | null, botId: string, id: string, title: string) {
    if (!client) throw new Error('Connect to this computer to rename the artifact')
    this.upsert((await client.renameArtifact(botId, id, title)).artifact)
  }

  /** Pins or unpins the artifact; `updatedAt` stays, so the upsert keeps the version shown. */
  async pin(client: HostClient | null, botId: string, id: string, pinned: boolean) {
    if (!client) throw new Error('Connect to this computer to pin the artifact')
    this.upsert((await client.pinArtifact(botId, id, pinned)).artifact)
  }

  /** The artifact's corner label, or none when `text` is empty (`watermarkArtifact`). */
  async watermark(client: HostClient | null, botId: string, id: string, text: string) {
    if (!client) throw new Error('Connect to this computer to watermark the artifact')
    this.upsert((await client.watermarkArtifact(botId, id, text)).artifact)
  }

  /** Where the artifact is in the user's review (`setArtifactApproval`). */
  async approve(client: HostClient | null, botId: string, id: string, approval: ArtifactApproval = 'approved') {
    if (!client) throw new Error('Connect to this computer to approve the artifact')
    this.upsert((await client.setArtifactApproval(botId, id, approval)).artifact)
    this.review.splice(0, this.review.length, ...(await client.reviewItems()).items)
    this.changed()
  }

  /**
   * One slide of a deck, by its position in `slides` (0-based). The deck's own approval follows its slides
   * (`setSlideApproval`): approved only when every slide is.
   */
  async approveSlide(client: HostClient | null, botId: string, id: string, index: number, approval: ArtifactApproval = 'approved') {
    if (!client) throw new Error('Connect to this computer to approve the slide')
    this.upsert((await client.setSlideApproval(botId, id, index, approval)).artifact)
    this.review.splice(0, this.review.length, ...(await client.reviewItems()).items)
    this.changed()
  }

  /** Reads the computer's viewer settings once; every artifact frame follows `reducedMotion` afterwards. */
  loadViewerPreferences(client: HostClient | null) {
    if (!client || this.preferencesLoaded || this.preferencesReading) return
    this.preferencesReading = client.viewerPreferences().then(
      ({ reducedMotion }) => {
        this.reducedMotion = reducedMotion
        this.changed()
      },
      // An older host has no such setting: the viewers play motion as they always did.
      () => {},
    ).finally(() => {
      this.preferencesLoaded = true
      this.preferencesReading = null
    })
  }

  /** Stills the viewers' motion, or lets it play; the choice stays on this computer for every app. */
  async setReducedMotion(client: HostClient | null, reducedMotion: boolean) {
    if (!client) throw new Error('Connect to this computer to change the viewer')
    this.reducedMotion = (await client.setViewerPreferences(reducedMotion)).reducedMotion
    this.preferencesLoaded = true
    this.changed()
  }

  /** The artifact's headings, landmarks and images, read by the host for screen-reader inspection (`pageOutline`). */
  async outline(client: HostClient | null, botId: string, id: string): Promise<ArtifactOutline> {
    if (!client) throw new Error('Connect to this computer to inspect the artifact')
    return client.pageOutline(botId, id)
  }

  /** Probes the artifact's http(s) links under the host's egress policy (`checkLinks`); it can take a few seconds. */
  async links(client: HostClient | null, botId: string, id: string): Promise<ArtifactLinkCheck> {
    if (!client) throw new Error('Connect to this computer to check the links')
    return client.checkLinks(botId, id)
  }

  /** Uploads the version shown as a public HTTPS snapshot (`publishArtifactLink`). */
  async publishLink(client: HostClient | null, botId: string, id: string, days = 7): Promise<ArtifactPublicLinkCreated> {
    if (!client) throw new Error('Connect to this computer to publish a public link')
    return client.publishArtifactLink(botId, id, days)
  }

  /** The artifact's public links, newest first (`artifactLinks`). */
  async publicLinks(client: HostClient | null, botId: string, id: string): Promise<ArtifactPublicLink[]> {
    if (!client) throw new Error('Connect to this computer to see its public links')
    return (await client.artifactLinks(botId, id)).links
  }

  /** Stops a public link at once (`revokeArtifactLink`). */
  async revokeLink(client: HostClient | null, botId: string, id: string, linkId: string) {
    if (!client) throw new Error('Connect to this computer to revoke a public link')
    return client.revokeArtifactLink(botId, id, linkId)
  }

  /**
   * Audits the artifact's rendered page here: axe-core's violations (when this build vendors it) merged by the host with
   * its lint (`artifactAudit`).
   */
  async audit(client: HostClient | null, artifact: Artifact): Promise<ArtifactAudit> {
    if (!client) throw new Error('Connect to this computer to audit the artifact')
    const html = await this.newest(client, artifact)
    return client.artifactAudit(artifact.botId, artifact.id, await window.codync.artifacts.audit(artifact.id, html.bytes))
  }

  /**
   * Measures the artifact's rendered page here (transferred bytes, DOM nodes, images, fonts, LCP) and has the host keep
   * the run beside the last one (`artifactMetrics`), so the sheet shows what moved.
   */
  async measure(client: HostClient | null, artifact: Artifact): Promise<ArtifactMetricsReport> {
    if (!client) throw new Error('Connect to this computer to measure the artifact')
    const html = await this.newest(client, artifact)
    const metrics = await window.codync.artifacts.measure(artifact.id, html.bytes)
    return client.artifactMetrics(artifact.botId, artifact.id, metrics)
  }

  /** Compares every artifact of the bot with its baseline (`visualTestAll`), storing the ones that have none. */
  async visualTestAll(client: HostClient | null, botId: string): Promise<ArtifactVisualBatch> {
    if (!client) throw new Error('Connect to this computer to test the visuals')
    return client.visualTestAll(botId)
  }

  /** Reads the artifacts waiting for the user's review, across this computer's bots (`reviewItems`). */
  async loadReview(client: HostClient | null) {
    if (!client) return
    const { items } = await client.reviewItems()
    this.review.splice(0, this.review.length, ...items)
    this.changed()
  }

  /** The artifact's saved versions, newest first. */
  async versions(client: HostClient | null, botId: string, id: string) {
    if (!client) throw new Error('Connect to this computer to see its versions')
    return (await client.artifactVersions(botId, id)).versions
  }

  /** One saved version's HTML, for a diff against another. */
  async versionHTML(client: HostClient | null, botId: string, id: string, at: number): Promise<string> {
    if (!client) throw new Error('Connect to this computer to see its versions')
    const { data } = await client.readArtifactVersion(botId, id, at)
    return new TextDecoder().decode(Uint8Array.from(atob(data), (byte) => byte.charCodeAt(0)))
  }

  /** The chat's artifacts whose title or text holds `query` (`searchArtifacts`). */
  async search(client: HostClient | null, botId: string, query: string): Promise<ArtifactSearchItem[]> {
    if (!client) throw new Error('Connect to this computer to search its library')
    return (await client.searchArtifacts(botId, query)).items
  }

  /** The chat's artifact collections (`collections`). */
  async collections(client: HostClient | null, botId: string): Promise<ArtifactCollection[]> {
    if (!client) throw new Error('Connect to this computer to see its collections')
    return (await client.collections(botId)).collections
  }

  /** Saves a collection (`setCollection`); an empty list of artifacts removes it. */
  async setCollection(client: HostClient | null, botId: string, name: string, artifactIds: string[]): Promise<ArtifactCollection[]> {
    if (!client) throw new Error('Connect to this computer to change its collections')
    return (await client.setCollection(botId, name, artifactIds)).collections
  }

  /** The bot that owns an artifact, whatever chat it is in (`resolveArtifact`), for a link inside one. */
  async resolve(client: HostClient | null, artifactId: string): Promise<Artifact> {
    if (!client) throw new Error('Connect to this computer to open the artifact')
    const { artifact } = await client.resolveArtifact(artifactId)
    this.upsert(artifact)
    return artifact
  }

  /** The artifact's anchored comments, newest first. */
  async comments(client: HostClient | null, botId: string, id: string) {
    if (!client) throw new Error('Connect to this computer to see its comments')
    return (await client.artifactComments(botId, id)).comments
  }

  /** Stores a comment against one node of the artifact and returns it; `shot` is a base64 PNG crop. */
  async addComment(client: HostClient | null, botId: string, id: string, selector: string, text: string, shot?: string) {
    if (!client) throw new Error('Connect to this computer to add a comment')
    return (await client.addArtifactComment(botId, id, selector, text, shot)).comment
  }

  /** Signs the version shown with this computer's identity (`signArtifact`). */
  async sign(client: HostClient | null, botId: string, id: string) {
    if (!client) throw new Error('Connect to this computer to sign the artifact')
    this.upsert((await client.signArtifact(botId, id)).artifact)
  }

  /** Whether the version shown still matches its signature (`verifyArtifact`). */
  async verify(client: HostClient | null, botId: string, id: string) {
    if (!client) throw new Error('Connect to this computer to check the signature')
    const answer = await client.verifyArtifact(botId, id)
    this.upsert(answer.artifact)
    return answer
  }

  /** Makes an earlier version current; it becomes a new version, so this one stays too. */
  async restore(client: HostClient | null, botId: string, id: string, at: number) {
    if (!client) throw new Error('Connect to this computer to restore the version')
    this.upsert((await client.restoreArtifact(botId, id, at)).artifact)
  }

  /** Deletes the artifact and its versions; its cards stay in the chat. */
  async remove(client: HostClient | null, botId: string, id: string) {
    if (!client) throw new Error('Connect to this computer to delete the artifact')
    await client.deleteArtifact(botId, id)
    this.byId.delete(id)
    this.html.delete(id)
    this.failed.delete(id)
    this.changed()
  }

  /** Saves the artifact's newest HTML where the user picks (the native Save dialog). */
  async save(client: HostClient | null, artifact: Artifact) {
    const html = await this.newest(client, artifact)
    const title = this.byId.get(artifact.id)?.title ?? artifact.title
    const name = `${title.replace(/[/\\\x00-\x1f\x7f]/g, '-').slice(0, 190)}.html`
    const handle = await window.codync.files.begin({ id: artifact.id, name, size: html.bytes.length, sha256: html.sha256 })
    if (!handle) return
    try {
      for (let offset = 0; offset < html.bytes.length; offset += FILE_CHUNK_SIZE) {
        await window.codync.files.write(handle, offset, html.bytes.subarray(offset, offset + FILE_CHUNK_SIZE))
      }
      await window.codync.files.finish(handle)
    } finally {
      await window.codync.files.cancel(handle).catch(console.error)
    }
  }

  /** Opens the artifact's newest HTML in this computer's browser. */
  async openInBrowser(client: HostClient | null, artifact: Artifact) {
    const html = await this.newest(client, artifact)
    // The browser file carries the same corner label the viewer shows.
    await window.codync.artifacts.show(artifact.id, html.bytes, artifact.watermark ?? null)
    await window.codync.artifacts.openInBrowser(artifact.id, html.bytes)
  }

  /** Saves the artifact as a PDF or a PNG, rendered here; a shell without its renderer asks the host instead. */
  async exportArtifact(client: HostClient | null, artifact: Artifact, format: ArtifactExport['format']): Promise<string | null> {
    const html = await this.newest(client, artifact)
    // The main process prints the bytes the viewer shows, so it gets them through `show` first.
    const current = this.byId.get(artifact.id) ?? artifact
    await window.codync.artifacts.show(artifact.id, html.bytes, current.watermark ?? null)
    if (!client) throw new Error('Connect to this computer to export the artifact')
    // A shell without the main process's exporter (a web build, or an old desktop) can't print here: the host does.
    if (typeof window.codync.artifacts.exportArtifact !== 'function') return this.exportArtifactFromHost(client, artifact, format)
    // A local print spends the same day's quota as one rendered by the host (`noteExport`).
    await client.noteExport()
    const title = this.byId.get(artifact.id)?.title ?? artifact.title
    try {
      return await window.codync.artifacts.exportArtifact({ id: artifact.id, title, format })
    } catch (error) {
      // This shell's main process has no print or capture API: the host renders and counts that export itself.
      if (!/printToPDF|capturePage/i.test(String(error))) throw error
      return this.exportArtifactFromHost(client, artifact, format)
    }
  }

  /** The host's PDF or PNG for this shell's fallback, saved where the native Save dialog points. */
  private async exportArtifactFromHost(client: HostClient, artifact: Artifact, format: ArtifactExport['format']): Promise<string | null> {
    const answer = await client.exportArtifactFile(artifact.botId, artifact.id, format)
    const bytes = Uint8Array.from(atob(answer.data), (byte) => byte.charCodeAt(0))
    if (bytes.length !== answer.size || (await sha256Hex(bytes)) !== answer.sha256) {
      throw new Error(`"${artifact.title}" failed its integrity check`)
    }
    this.upsert(answer.artifact)
    const title = this.byId.get(artifact.id)?.title ?? answer.artifact.title
    const name = `${title.replace(/[/\\\x00-\x1f\x7f]/g, '-').slice(0, 190)}.${format}`
    const handle = await window.codync.files.begin({ id: artifact.id, name, size: bytes.length, sha256: answer.sha256 })
    if (!handle) return null
    try {
      for (let offset = 0; offset < bytes.length; offset += FILE_CHUNK_SIZE) {
        await window.codync.files.write(handle, offset, bytes.subarray(offset, offset + FILE_CHUNK_SIZE))
      }
      await window.codync.files.finish(handle)
    } finally {
      await window.codync.files.cancel(handle).catch(console.error)
    }
    return name
  }

  /**
   * Every artifact as HTML in one ZIP (`exportArtifact` for each, so each spends one of the day's exports), saved
   * where the user picks. `onProgress` gets the artifact finished and the total, for a bar and a title.
   */
  async exportArchive(client: HostClient | null, artifacts: Artifact[], onProgress?: (done: number, total: number, title: string) => void): Promise<boolean> {
    if (!client) throw new Error('Connect to this computer to export the library')
    const entries: ZipEntry[] = []
    const used = new Set<string>()
    for (const [index, artifact] of artifacts.entries()) {
      onProgress?.(index, artifacts.length, artifact.title)
      const { data, size, sha256 } = await client.exportArtifact(artifact.botId, artifact.id)
      const bytes = Uint8Array.from(atob(data), (byte) => byte.charCodeAt(0))
      if (bytes.length !== size || (await sha256Hex(bytes)) !== sha256) throw new Error(`"${artifact.title}" failed its integrity check`)
      let name = zipName(this.byId.get(artifact.id)?.title ?? artifact.title)
      if (used.has(name)) name = `${name} ${index + 1}`
      used.add(name)
      entries.push({ name: `${name}.html`, bytes })
    }
    onProgress?.(artifacts.length, artifacts.length, '')
    const archive = zipArchive(entries)
    const handle = await window.codync.files.begin({ id: `archive-${Date.now()}`, name: 'Artifacts.zip', size: archive.length, sha256: await sha256Hex(archive) })
    if (!handle) return false
    try {
      for (let offset = 0; offset < archive.length; offset += FILE_CHUNK_SIZE) {
        await window.codync.files.write(handle, offset, archive.subarray(offset, offset + FILE_CHUNK_SIZE))
      }
      await window.codync.files.finish(handle)
      return true
    } finally {
      await window.codync.files.cancel(handle).catch(console.error)
    }
  }

  /** The artifact's newest HTML as text, read when it isn't here yet (a diff of the version shown). */
  async newestHTML(client: HostClient | null, artifact: Artifact): Promise<string> {
    const html = await this.newest(client, artifact)
    return new TextDecoder().decode(html.bytes)
  }

  /** The artifact's newest HTML, read when it isn't here yet. */
  private async newest(client: HostClient | null, artifact: Artifact): Promise<ArtifactHTML> {
    const cached = this.html.get(artifact.id)
    if (cached && this.current(artifact.id)) return cached
    if (!client) throw new Error('Connect to this computer to open the artifact')
    return this.fetch(client, artifact.botId, artifact.id)
  }

  private current(id: string, updatedAt = 0) {
    const newest = Math.max(updatedAt, this.byId.get(id)?.updatedAt ?? 0)
    return (this.html.get(id)?.updatedAt ?? -1) >= newest
  }

  /** One read of an artifact at a time; callers share it. */
  private fetch(client: HostClient, botId: string, id: string): Promise<ArtifactHTML> {
    const running = this.reading.get(id)
    if (running) return running
    const read = this.read(client, botId, id).finally(() => {
      this.reading.delete(id)
      this.changed()
    })
    this.reading.set(id, read)
    return read
  }

  private async read(client: HostClient, botId: string, id: string): Promise<ArtifactHTML> {
    const { artifact, bytes } = await readArtifactHTML((offset) => client.readArtifact(botId, id, offset))
    const read = { updatedAt: artifact.updatedAt, sha256: artifact.sha256, bytes }
    this.html.set(id, read)
    this.upsert(artifact)
    // A newer version published while this one was read is read next.
    if (!this.current(id)) setTimeout(() => this.load(client, botId, id))
    return read
  }
}
