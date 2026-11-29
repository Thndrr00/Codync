import { useEffect, useState } from 'react'
import type { StudioProject } from '@shared/design'
import { bytesText } from '@shared/health'
import { Button, Spinner, ValueRow } from '../../components/Controls'
import { ModalHeader, Sheet, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'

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
  const [query, setQuery] = useState('')

  useEffect(() => {
    let alive = true
    void (async () => {
      try {
        const client = await store.ready()
        const answer = await client.call<{ files?: StudioFile[] }>('designProjectFiles', { projectId: project.id })
        if (alive) setFiles(Array.isArray(answer.files) ? answer.files : [])
      } catch (e) {
        if (alive) setError(e instanceof Error ? e.message : String(e))
      }
    })()
    return () => {
      alive = false
    }
  }, [project.id, store])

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
    if (!path || !version.id) return
    setBusy(true)
    setError(null)
    try {
      const client = await store.ready()
      const answer = await client.call<{ content?: string }>('designFileVersion', {
        projectId: project.id,
        path,
        versionId: version.id,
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
          </HStack>
          {!file ? (
            <input
              className="port-field"
              aria-label={tr('Filter files')}
              placeholder={tr('Filter files')}
              value={query}
              onChange={(event) => setQuery(event.target.value)}
            />
          ) : null}
          {file ? (
            <Button kind="secondary" onClick={() => { setFile(null); setVersions(null); setPreview(null) }}>
              {tr('← Files')}
            </Button>
          ) : null}
          {error ? <Text size="caption" tone="danger" className="selectable">{error}</Text> : null}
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
                    key={version.id ?? `${version.version}`}
                    label={`v${version.version ?? '?'}${version.current ? ` · ${tr('Current')}` : ''}`}
                    detail={[
                      version.label || version.source || null,
                      typeof version.createdAt === 'number' ? new Date(version.createdAt).toLocaleString() : null,
                    ]
                      .filter(Boolean)
                      .join(' · ')}
                  >
                    <Button kind="secondary" disabled={busy || !version.id} onClick={() => void openVersion(version)}>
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
                      <Button kind="secondary" disabled={!path} onClick={() => window.codync.app.copy(path)}>
                        {tr('Copy path')}
                      </Button>
                      {html ? (
                        <Button kind="secondary" disabled={!path} onClick={() => void openVersions(entry)}>
                          {tr('Versions…')}
                        </Button>
                      ) : null}
                    </HStack>
                  </ValueRow>
                )
              })
            ) : (
              <Text tone="secondary">
                {query.trim() ? tr('No file matches that filter.') : tr('This project has no files.')}
              </Text>
            )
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
    </Sheet>
  )
}
