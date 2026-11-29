import { useEffect, useState } from 'react'
import type { OpenDesignSource, OpenDesignSources, StudioCatalog, StudioProject, StudioRenders } from '@shared/design'
import { Button, CardSection, DropdownMenu, Spinner, ValueRow } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { exportName, saveHostExport } from '../../lib/save-export'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { sha256Hex } from '../../../shared/files.ts'
import { StudioProjectFilesSheet } from './StudioProjectFilesSheet'

/** What the host answers for a studio project export. */
interface StudioExport {
  data: string
  size: number
  sha256: string
  format: string
}

type ExportFormat = 'pptx' | 'pdf' | 'png'

/**
 * Settings → OpenDesign: the daemons this computer can open, the managed studio's own project
 * folders (`studioProjects`) and the render queue the studio writes (`studioRenders`). The picker
 * lists what the host reports; opening a project uses the window's own deep link.
 */
export function OpenDesignWorkspaceSection({ running }: { running: boolean }) {
  const store = useStore()
  const tr = useTr()
  const [sources, setSources] = useState<OpenDesignSource[]>([])
  const [projects, setProjects] = useState<StudioProject[]>([])
  const [firstPages, setFirstPages] = useState<Record<string, string | null>>({})
  const [catalog, setCatalog] = useState<StudioCatalog | null>(null)
  const [renders, setRenders] = useState<StudioRenders | null>(null)
  const [loading, setLoading] = useState(true)
  const [exporting, setExporting] = useState<string | null>(null)
  const [exportError, setExportError] = useState<string | null>(null)
  const [filesFor, setFilesFor] = useState<StudioProject | null>(null)
  const [reload, setReload] = useState(0)

  useEffect(() => {
    let alive = true
    setLoading(true)
    void (async () => {
      try {
        const client = await store.ready()
        const [list, projectList, queue, counts] = await Promise.all([
          client.call<OpenDesignSources>('openDesignSources', {}),
          client.call<{ projects?: StudioProject[] }>('studioProjects', {}).catch(() => ({ projects: [] })),
          client.call<StudioRenders>('studioRenders', {}).catch(() => null),
          client.call<StudioCatalog>('studioCatalog', {}).catch(() => null),
        ])
        if (!alive) return
        const studioProjects = projectList.projects ?? []
        setSources(list.sources ?? [])
        setProjects(studioProjects)
        setRenders(queue)
        setCatalog(counts)
        // The export route needs the project's entry file; the studio's file list names it.
        const pages = await Promise.all(
          studioProjects.map(async (project) => {
            try {
              const answer = await client.call<{ files?: { name?: string }[] }>('designProjectFiles', {
                projectId: project.id,
              })
              const file = answer.files?.find((entry) => entry.name && /\.html?$/i.test(entry.name))?.name ?? null
              return [project.id, file] as const
            } catch {
              return [project.id, null] as const
            }
          }),
        )
        if (alive) setFirstPages(Object.fromEntries(pages))
      } catch {
        // The section keeps its last answer; the service card above explains a host that isn't there.
      } finally {
        if (alive) setLoading(false)
      }
    })()
    return () => {
      alive = false
    }
  }, [store, running, reload])

  const exportProject = async (project: StudioProject, format: ExportFormat) => {
    const fileName = firstPages[project.id]
    if (!fileName) return
    setExporting(project.id)
    setExportError(null)
    try {
      const client = await store.ready()
      const answer = await client.call<StudioExport>(
        'exportStudioProject',
        { projectId: project.id, fileName, format },
        120_000,
      )
      const bytes = Uint8Array.from(atob(answer.data), (byte) => byte.charCodeAt(0))
      if (bytes.length !== answer.size || (await sha256Hex(bytes)) !== answer.sha256) {
        throw new Error(`"${project.name}" failed its integrity check`)
      }
      await saveHostExport(`studio-${project.id}`, exportName(project.name, format), bytes, answer.sha256)
    } catch (error) {
      setExportError(error instanceof Error ? error.message : String(error))
    } finally {
      setExporting(null)
    }
  }

  const activeName = sources.find((source) => source.active)?.name ?? tr('None connected')
  const countText = (value: number | null | undefined) =>
    value === null || value === undefined ? tr('Not reported') : String(value)

  return (
    <>
      <CardSection
        title="Design sources"
        footer="The OpenDesign Codync runs and the one you connected yourself. The one in use is the source a bot's visual work reads."
      >
        <VStack gap={6}>
          {loading ? (
            <HStack gap={8}>
              <Spinner size={12} />
              <Text tone="secondary">{tr('Checking…')}</Text>
            </HStack>
          ) : sources.length ? (
            sources.map((source) => (
              <HStack key={source.id} gap={8}>
                <span className={`n8n-dot ${source.healthy ? 'running' : 'off'}`} />
                <VStack grow>
                  <Text truncate>{source.name}</Text>
                  <Text size="caption" tone="secondary">
                    {source.kind === 'managed' ? tr("Codync's studio") : tr('Your own connection')} ·{' '}
                    {source.active ? tr('In use') : source.healthy ? tr('Ready') : tr('Not answering')}
                  </Text>
                </VStack>
                <HStack gap={6}>
                  {source.url ? (
                    <Button kind="secondary" onClick={() => window.codync.app.copy(source.url ?? '')}>
                      {tr('Copy address')}
                    </Button>
                  ) : null}
                  <Button kind="secondary" disabled={!source.url} onClick={() => void window.codync.opendesign.open()}>
                    {tr('Open')}
                  </Button>
                </HStack>
              </HStack>
            ))
          ) : (
            <Text tone="secondary">{tr('No OpenDesign is connected yet.')}</Text>
          )}
        </VStack>
        <ValueRow label="Design source" detail={activeName}>
          <DropdownMenu
            title={tr('Choose the OpenDesign this computer opens')}
            items={() =>
              sources.map((source) => ({
                title: source.active ? tr(`${source.name} (in use)`) : source.name,
                action: () => void window.codync.opendesign.open(),
              }))
            }
          >
            <Button kind="secondary" disabled={!sources.length}>
              {tr('Choose…')}
            </Button>
          </DropdownMenu>
        </ValueRow>
      </CardSection>
      {running ? (
        <CardSection
          title="Projects"
          footer="The studio's own project folders, in the data folder Codync owns. Open one in the studio window."
        >
          {projects.length ? (
            projects.map((project) => (
              <ValueRow key={project.id} label={project.name}>
                <HStack gap={6}>
                  <Button kind="secondary" onClick={() => void window.codync.opendesign.openStudioProject(project.id)}>
                    {tr('Open')}
                  </Button>
                  <Button kind="secondary" onClick={() => setFilesFor(project)}>
                    {tr('Files…')}
                  </Button>
                  {firstPages[project.id] ? (
                    <DropdownMenu
                      title={tr('Export this studio project')}
                      items={() => [
                        {
                          title: tr('PDF · one page per slide'),
                          action: () => void exportProject(project, 'pdf'),
                        },
                        {
                          title: tr('PowerPoint · .pptx'),
                          action: () => void exportProject(project, 'pptx'),
                        },
                        {
                          title: tr('PNG · first screen'),
                          action: () => void exportProject(project, 'png'),
                        },
                      ]}
                    >
                      <Button kind="secondary" disabled={exporting === project.id}>
                        {exporting === project.id ? tr('Exporting…') : tr('Export…')}
                      </Button>
                    </DropdownMenu>
                  ) : null}
                </HStack>
              </ValueRow>
            ))
          ) : (
            <Text tone="secondary">{tr('No project folders yet; make one in OpenDesign.')}</Text>
          )}
          {exportError ? (
            <Text size="caption" tone="danger" className="selectable">
              {exportError}
            </Text>
          ) : null}
          <HStack gap={6}>
            <Button kind="secondary" disabled={loading} onClick={() => setReload((value) => value + 1)}>
              {tr('Refresh')}
            </Button>
          </HStack>
        </CardSection>
      ) : null}
      {filesFor ? <StudioProjectFilesSheet project={filesFor} onClose={() => setFilesFor(null)} /> : null}
      <CardSection
        title="Studio catalog"
        footer="What the connected studio reports. Codync reads the counts; the studio window is where they are edited."
      >
        <ValueRow label="Skills" detail={countText(catalog?.skills)} />
        <ValueRow label="Templates" detail={countText(catalog?.templates)} />
        <ValueRow label="Plugins" detail={countText(catalog?.plugins)} />
        <ValueRow label="Image models" detail={countText(catalog?.media?.images)} />
        <ValueRow label="Video models" detail={countText(catalog?.media?.videos)} />
      </CardSection>
      <CardSection title="Render queue" footer={renders?.message ?? undefined}>
        {renders && renders.renders.length ? (
          <>
            {renders.renders.map((render, index) => {
              const item = render as Record<string, unknown>
              const state = typeof item.state === 'string' ? item.state : null
              const kind = typeof item.kind === 'string' ? item.kind : null
              const project = typeof item.projectName === 'string' ? item.projectName : null
              const progress =
                typeof item.progress === 'number' ? `${Math.round(item.progress * 100)}%` : null
              const id = typeof item.id === 'string' || typeof item.id === 'number' ? String(item.id) : String(index)
              return (
                <ValueRow
                  key={id}
                  label={project ?? tr('Render {number}').replace('{number}', String(index + 1))}
                  detail={[kind, state, progress].filter(Boolean).join(' · ')}
                />
              )
            })}
            <HStack gap={6}>
              <Button kind="secondary" disabled={loading} onClick={() => setReload((value) => value + 1)}>
                {tr('Refresh')}
              </Button>
            </HStack>
          </>
        ) : (
          <HStack gap={6}>
            <Text tone="secondary">{renders?.message ?? tr('No renders are queued.')}</Text>
            <Button kind="secondary" disabled={loading} onClick={() => setReload((value) => value + 1)}>
              {tr('Refresh')}
            </Button>
          </HStack>
        )}
      </CardSection>
    </>
  )
}
