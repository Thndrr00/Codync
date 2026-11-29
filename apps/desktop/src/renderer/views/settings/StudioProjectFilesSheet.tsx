import { useCallback, useEffect, useState } from 'react'
import type { StudioProject } from '@shared/design'
import { bytesText } from '@shared/health'
import { isGroup } from '@shared/models'
import { Button, DropdownMenu, Spinner, ValueRow } from '../../components/Controls'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { exportStudioFile, type StudioExportFormat } from '../../lib/studio-export'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { StudioCommentsSheet } from './StudioCommentsSheet'

/** One file in a studio project (`designProjectFiles`). */
interface StudioFile {
  name?: string
  path?: string
  kind?: string
  size?: number
  mime?: string
}

/** One saved version of an HTML file (`designFileVersions`). */
interface StudioVersion {
  id?: string
  versionId?: string
  version?: number
  label?: string
  source?: string
  current?: boolean
  createdAt?: number
}

/**
 * Settings → OpenDesign → Projects → Files: the files the connected studio lists for one project,
 * and the read-only history of an HTML file. A version's content is shown from
 * `designFileVersion`; restoring stays in the studio.
 */
export function StudioProjectFilesSheet({ project, onClose }: { project: StudioProject; onClose: () => void }) {
  const store = useStore()
  const tr = useTr()
  const [files, setFiles] = useState<StudioFile[] | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [file, setFile] = useState<StudioFile | null>(null)
  const [versions, setVersions] = useState<StudioVersion[] | null>(null)
  const [preview, setPreview] = useState<string | null>(null)
  const [filePreview, setFilePreview] = useState<{ kind: 'text' | 'image'; value: string } | null>(null)
  const [busy, setBusy] = useState(false)
  const [exporting, setExporting] = useState<string | null>(null)
  const [comments, setComments] = useState(false)
  const [notice, setNotice] = useState<string | null>(null)
  const [query, setQuery] = useState('')
  const bots = store.roster.filter((bot) => !isGroup(bot))

  const loadFiles = useCallback(async () => {
    setError(null)
    try {
      const client = await store.ready()
      const answer = await client.call<{ files?: StudioFile[] }>('designProjectFiles', { projectId: project.id })
      setFiles(Array.isArray(answer.files) ? answer.files : [])
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    }
  }, [project.id, store])

  useEffect(() => {
    void loadFiles()
  }, [loadFiles])

  const openVersions = async (next: StudioFile) => {
    const path = next.name ?? next.path
    if (!path) return
    setFile(next)
    setVersions(null)
    setPreview(null)
    setFilePreview(null)
    setError(null)
    setBusy(true)
    try {
      const client = await store.ready()
      const answer = await client.call<{ versions?: StudioVersion[] }>('designFileVersions', {
        projectId: project.id,
        path,
      })
      setVersions(Array.isArray(answer.versions) ? answer.versions : [])
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  const openVersion = async (version: StudioVersion) => {
    const path = file?.name ?? file?.path
    const versionId = version.id ?? version.versionId
    if (!path || !versionId) return
    setBusy(true)
    setError(null)
    try {
      const client = await store.ready()
      const answer = await client.call<{ content?: string }>('designFileVersion', {
        projectId: project.id,
        path,
        versionId,
      })
      setPreview(typeof answer.content === 'string' ? answer.content : '')
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  const previewFile = async (entry: StudioFile) => {
    const path = entry.name ?? entry.path
    if (!path) return
    setBusy(true)
    setError(null)
    setPreview(null)
    setFilePreview(null)
    try {
      const client = await store.ready()
      const answer = await client.call<{ data?: string }>('readDesignFile', { projectId: project.id, path })
      const encoded = answer.data ?? ''
      if (!encoded) throw new Error(tr('The studio returned an empty file.'))
      if (entry.mime?.startsWith('image/')) {
        setFilePreview({ kind: 'image', value: `data:${entry.mime};base64,${encoded}` })
      } else {
        const bytes = Uint8Array.from(atob(encoded), (byte) => byte.charCodeAt(0))
        const text = new TextDecoder().decode(bytes)
        setFilePreview({ kind: 'text', value: text.length > 20_000 ? `${text.slice(0, 20_000)}…` : text })
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setBusy(false)
    }
  }

  const exportFile = async (entry: StudioFile, format: StudioExportFormat) => {
    const path = entry.name ?? entry.path
    if (!path) return
    setExporting(path)
    setError(null)
    try {
      await exportStudioFile(store, project.id, project.name, path, format)
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setExporting(null)
    }
  }

  const importPage = async (entry: StudioFile, botId: string, botName: string) => {
    const path = entry.name ?? entry.path
    if (!path) return
    setExporting(path)
    setError(null)
    setNotice(null)
    try {
      const client = await store.ready()
      const answer = await client.call<{ title?: string }>(
        'importFromStudio',
        { botId, projectId: project.id, path },
        120_000,
      )
      setNotice(
        tr('Imported “{title}” to {bot}.').replace('{title}', answer.title ?? path).replace('{bot}', botName),
      )
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e))
    } finally {
      setExporting(null)
    }
  }

  const title = file ? (file.name ?? file.path ?? project.name) : project.name
  const shown = (files ?? [])
    .filter((entry) => (entry.name ?? entry.path ?? '').toLowerCase().includes(query.trim().toLowerCase()))
    .sort((a, b) => (a.name ?? a.path ?? '').localeCompare(b.name ?? b.path ?? ''))

  return (
    <Sheet open onClose={onClose} width={620} height={620}>
      <SheetPage>
        <ModalHeader icon={file ? 'clock.arrow.circlepath' : 'doc.text.magnifyingglass'} title={title} />
        <VStack gap={6} className="settings-stack">
          <HStack gap={6}>
            <Button kind="secondary" onClick={() => window.codync.app.copy(project.id)}>
              {tr('Copy project ID')}
            </Button>
            {project.path ? (
              <Button kind="secondary" onClick={() => window.codync.app.copy(project.path ?? '')}>
                {tr('Copy folder')}
              </Button>
            ) : null}
            <Button kind="secondary" onClick={() => setComments(true)}>
              {tr('Comments…')}
            </Button>
            <Button kind="secondary" onClick={() => void window.codync.opendesign.openStudioProject(project.id)}>
              {tr('Open')}
            </Button>
          </HStack>
          {!file ? (
            <HStack gap={6}>
              <input
                className="field-box settings-filter"
                aria-label={tr('Filter files')}
                placeholder={tr('Filter files')}
                value={query}
                onChange={(event) => setQuery(event.target.value)}
              />
              <Button
                kind="secondary"
                disabled={!shown.length}
                onClick={() =>
                  window.codync.app.copy(
                    shown
                      .map((entry) => entry.name ?? entry.path ?? '')
                      .filter(Boolean)
                      .join('\n'),
                  )
                }
              >
                {tr('Copy paths')}
              </Button>
              <Button kind="secondary" onClick={() => void loadFiles()}>
                {tr('Refresh')}
              </Button>
            </HStack>
          ) : null}
          {file ? (
            <Button
              kind="secondary"
              onClick={() => {
                setFile(null)
                setVersions(null)
                setPreview(null)
                setFilePreview(null)
              }}
            >
              {tr('← Files')}
            </Button>
          ) : null}
          {error ? <Text size="caption" tone="danger" className="selectable">{error}</Text> : null}
          {notice ? <Text size="caption" tone="secondary">{notice}</Text> : null}
          {busy ? (
            <HStack gap={8}>
              <Spinner size={12} />
              <Text tone="secondary">{tr('Checking…')}</Text>
            </HStack>
          ) : null}
          {file ? (
            versions ? (
              versions.length ? (
                versions.map((version) => (
                  <ValueRow
                    key={version.id ?? version.versionId ?? `${version.version}`}
                    label={`v${version.version ?? '?'}${version.current ? ` · ${tr('Current')}` : ''}`}
                    detail={[
                      version.label || version.source || null,
                      typeof version.createdAt === 'number' ? new Date(version.createdAt).toLocaleString() : null,
                    ]
                      .filter(Boolean)
                      .join(' · ')}
                  >
                    <Button
                      kind="secondary"
                      disabled={busy || !(version.id ?? version.versionId)}
                      onClick={() => void openVersion(version)}
                    >
                      {tr('View')}
                    </Button>
                  </ValueRow>
                ))
              ) : (
                <Text tone="secondary">{tr('This file has no saved versions.')}</Text>
              )
            ) : null
          ) : files ? (
            shown.length ? (
              shown.map((entry, index) => {
                const path = entry.name ?? entry.path ?? ''
                const html = /\.html?$/i.test(path)
                return (
                  <ValueRow
                    key={path || index}
                    label={path || tr('Unnamed file')}
                    detail={[entry.kind, entry.mime, typeof entry.size === 'number' ? bytesText(entry.size) : null]
                      .filter(Boolean)
                      .join(' · ')}
                  >
                    <HStack gap={6}>
                      <Button kind="secondary" disabled={!path || busy} onClick={() => void previewFile(entry)}>
                        {tr('Preview')}
                      </Button>
                      {html ? (
                        <DropdownMenu
                          title={tr('Page actions')}
                          items={() => [
                            { title: tr('Copy path'), action: () => window.codync.app.copy(path) },
                            { title: tr('Versions…'), action: () => void openVersions(entry) },
                            { title: tr('Export PDF · one page per slide'), action: () => void exportFile(entry, 'pdf') },
                            { title: tr('Export PowerPoint · .pptx'), action: () => void exportFile(entry, 'pptx') },
                            { title: tr('Export PNG · first screen'), action: () => void exportFile(entry, 'png') },
                            ...bots.map((bot) => ({
                              title: tr('Import to {bot}').replace('{bot}', bot.name),
                              action: () => void importPage(entry, bot.id, bot.name),
                            })),
                          ]}
                        >
                          <Button kind="secondary" disabled={!path || exporting === path}>
                            {exporting === path ? tr('Working…') : tr('Page…')}
                          </Button>
                        </DropdownMenu>
                      ) : (
                        <Button kind="secondary" disabled={!path} onClick={() => window.codync.app.copy(path)}>
                          {tr('Copy path')}
                        </Button>
                      )}
                    </HStack>
                  </ValueRow>
                )
              })
            ) : (
              <Text tone="secondary">
                {query.trim() ? tr('No file matches that filter.') : tr('This project has no files.')}
              </Text>
            )
          ) : files === null && !error ? (
            <HStack gap={8}>
              <Spinner size={12} />
              <Text tone="secondary">{tr('Checking…')}</Text>
            </HStack>
          ) : null}
          {filePreview ? (
            filePreview.kind === 'image' ? (
              <img src={filePreview.value} alt={title} className="settings-preview" />
            ) : (
              <pre className="settings-code settings-output">{filePreview.value}</pre>
            )
          ) : null}
          {preview !== null ? (
            <pre className="settings-code settings-output">{preview.length > 20_000 ? `${preview.slice(0, 20_000)}…` : preview}</pre>
          ) : null}
        </VStack>
      </SheetPage>
      {comments ? <StudioCommentsSheet project={project} onClose={() => setComments(false)} /> : null}
    </Sheet>
  )
}
