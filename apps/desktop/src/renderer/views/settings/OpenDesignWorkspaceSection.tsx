import { useEffect, useState } from 'react'
import type { OpenDesignSource, OpenDesignSources, StudioProject, StudioRenders } from '@shared/design'
import { Button, CardSection, DropdownMenu, Spinner, ValueRow } from '../../components/Controls'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'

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
  const [renders, setRenders] = useState<StudioRenders | null>(null)
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    let alive = true
    setLoading(true)
    void (async () => {
      try {
        const client = await store.ready()
        const [list, projectList, queue] = await Promise.all([
          client.call<OpenDesignSources>('openDesignSources', {}),
          client.call<{ projects?: StudioProject[] }>('studioProjects', {}).catch(() => ({ projects: [] })),
          client.call<StudioRenders>('studioRenders', {}).catch(() => null),
        ])
        if (!alive) return
        setSources(list.sources ?? [])
        setProjects(projectList.projects ?? [])
        setRenders(queue)
      } catch {
        // The section keeps its last answer; the service card above explains a host that isn't there.
      } finally {
        if (alive) setLoading(false)
      }
    })()
    return () => {
      alive = false
    }
  }, [store, running])

  const activeName = sources.find((source) => source.active)?.name ?? tr('None connected')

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
                <Button kind="secondary" disabled={!source.url} onClick={() => void window.codync.opendesign.open()}>
                  {tr('Open')}
                </Button>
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
                <Button kind="secondary" onClick={() => void window.codync.opendesign.openStudioProject(project.id)}>
                  {tr('Open')}
                </Button>
              </ValueRow>
            ))
          ) : (
            <Text tone="secondary">{tr('No project folders yet; make one in OpenDesign.')}</Text>
          )}
        </CardSection>
      ) : null}
      <CardSection title="Render queue" footer={renders?.message ?? undefined}>
        {renders && renders.renders.length ? (
          <Text>
            {renders.renders.length === 1
              ? tr('1 render in the queue')
              : tr('{count} renders in the queue').replace('{count}', String(renders.renders.length))}
          </Text>
        ) : (
          <Text tone="secondary">{renders?.message ?? tr('No renders are queued.')}</Text>
        )}
      </CardSection>
    </>
  )
}
