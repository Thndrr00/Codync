import { useEffect, useState } from 'react'
import { Button, CardForm, CardSection, SearchField, Spinner, ValueRow } from '../../components/Controls'
import { HStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { StoreContext, useApp, useStore } from '../../store/context'
import { errorText, thisMac } from './parts'

/** One tool of the open catalog, as `toolboxList` answers it. */
interface CatalogTool {
  id: string
  name: string
  license: string
  mode: string
  stance: string
  note: string
  runnable: boolean
  rank: number | null
  installed: boolean | null
  path: string | null
  version: string | null
  /** Engines only: whether it is up, and the dashboard's address on this computer. */
  running?: boolean
  starting?: boolean
  url?: string | null
}

interface CatalogArea {
  id: string
  number: number
  title: string
  note: string
  tools: CatalogTool[]
}

interface Catalog {
  areas: CatalogArea[]
  installed: number
  runnable: number
  probed: boolean
  versions: boolean
}

/** The open catalog: what this computer has, area by area. Bots run and start them; this reads. */
export function ToolsSettings() {
  const app = useApp()
  const store = app.local
  const tr = useTr()
  if (!store) {
    return (
      <CardForm>
        <Text tone="secondary">{tr(`Tools are kept by ${thisMac}'s host, which isn't running.`)}</Text>
      </CardForm>
    )
  }
  return (
    <StoreContext.Provider value={store}>
      <ToolsSettingsBody />
    </StoreContext.Provider>
  )
}

function ToolsSettingsBody() {
  const store = useStore()
  const tr = useTr()
  const [catalog, setCatalog] = useState<Catalog | null>(null)
  const [busy, setBusy] = useState(false)
  const [all, setAll] = useState(false)
  const [query, setQuery] = useState('')
  const [error, setError] = useState<string | null>(null)

  const load = (scan: boolean) => {
    void store.ready().then(async (client) => {
      setBusy(true)
      setError(null)
      try {
        const answer = await client.call<Catalog>(scan ? 'toolboxScan' : 'toolboxList', {}, 120_000)
        setCatalog(answer)
        // The first visit looks for every program once: a listing is a snapshot until the host has.
        if (!scan && !answer.probed) setCatalog(await client.call<Catalog>('toolboxScan', {}, 120_000))
      } catch (e) {
        setError(errorText(e))
      } finally {
        setBusy(false)
      }
    })
  }

  useEffect(() => {
    load(false)
  }, [])

  const needle = query.trim().toLowerCase()
  /** The engines that are up, wherever they sit in the catalog. */
  const running = (catalog?.areas ?? [])
    .flatMap((area) => area.tools)
    .filter((tool) => tool.running === true)
  const areas = (catalog?.areas ?? [])
    .map((area) => ({
      ...area,
      shown: area.tools.filter(
        (tool) =>
          (all || tool.installed === true) &&
          (needle === '' ||
            area.title.toLowerCase().includes(needle) ||
            area.note.toLowerCase().includes(needle) ||
            tool.name.toLowerCase().includes(needle) ||
            tool.id.includes(needle) ||
            tool.note.toLowerCase().includes(needle) ||
            tool.mode.toLowerCase().includes(needle) ||
            tool.license.toLowerCase().includes(needle) ||
            tool.stance.toLowerCase().includes(needle)),
      ),
    }))
    .filter((area) => area.shown.length > 0)

  return (
    <CardForm>
      <CardSection
        title="Tools"
        footer="Programs from Codync's open catalog. A bot lists them with its own tools, runs one with arguments, and starts the engines that name a port. An installed program runs as you, with your files and network; installing one is up to you."
      >
        <div className="settings-row">
          <HStack gap={8} grow>
            {busy ? <Spinner size={14} /> : null}
            <Text tone="secondary">
              {catalog ? tr(`${catalog.installed} installed of ${catalog.runnable} programs the host can run`) : tr('Looking for the catalog…')}
            </Text>
          </HStack>
          <HStack gap={6}>
            <Button kind="secondary" disabled={busy} onClick={() => load(true)}>
              {tr('Look again')}
            </Button>
            <Button kind="secondary" disabled={busy} onClick={() => setAll((value) => !value)}>
              {all ? tr('Only installed') : tr('Show all')}
            </Button>
          </HStack>
        </div>
        {error ? <Text size="footnote" tone="danger" className="fade-in">{error}</Text> : null}
      </CardSection>
      {/* The engines that are up: their dashboards are one click away, without searching the catalog. */}
      {running.length > 0 ? (
        <CardSection title={tr('Running engines')} footer={tr('Each answers on this computer; Open shows its dashboard in a window of Codync.')}>
          {running.map((tool) => (
            <ValueRow key={tool.id} label={tool.name} detail={tool.url ?? undefined}>
              <HStack gap={8} align="center">
                {tool.url ? (
                  <Button kind="secondary" onClick={() => void window.codync.app.openDashboard(tool.url!, tool.name)}>
                    {tr('Open')}
                  </Button>
                ) : null}
                <Text size="caption" tone="tertiary" title={tool.url ?? undefined}>
                  {tool.starting ? tr('Starting') : tr('Running')}
                </Text>
              </HStack>
            </ValueRow>
          ))}
        </CardSection>
      ) : null}
      <CardSection>
        <SearchField value={query} onChange={setQuery} prompt="Search the catalog" />
      </CardSection>
      {areas.map((area) => {
        const installed = area.tools.filter((tool) => tool.installed === true).length
        return (
          <CardSection
            key={area.id}
            title={area.title}
            footer={area.note}
            accessory={
              <Text size="caption" tone="tertiary">
                {installed}/{area.tools.length}
              </Text>
            }
          >
            {area.shown.map((tool) => (
              <ValueRow
                key={tool.id}
                label={tool.name}
                detail={[tool.mode, tool.license, tool.stance].filter(Boolean).join(' · ')}
              >
                <HStack gap={8} align="center">
                  <Text
                    size="caption"
                    tone={tool.installed === true ? 'secondary' : 'tertiary'}
                    title={tool.path ?? undefined}
                  >
                    {tool.installed === true ? (tool.version ? tool.version : tr('Installed')) : tr('Not installed')}
                  </Text>
                  {tool.url ? (
                    <Button
                      kind="secondary"
                      title={tool.url}
                      onClick={() =>
                        void window.codync.app.openDashboard(tool.url!, tool.name).catch((reason: unknown) =>
                          setError(reason instanceof Error ? reason.message : String(reason)),
                        )
                      }
                    >
                      {tr('Open')}
                    </Button>
                  ) : null}
                </HStack>
              </ValueRow>
            ))}
          </CardSection>
        )
      })}
      {catalog && areas.length === 0 ? (
        <CardSection>
          <Text tone="secondary">
            {needle
              ? tr(`Nothing matches “${query.trim()}” in the catalog.`)
              : tr('Nothing from the catalog is installed on this computer yet.')}
          </Text>
        </CardSection>
      ) : null}
    </CardForm>
  )
}
