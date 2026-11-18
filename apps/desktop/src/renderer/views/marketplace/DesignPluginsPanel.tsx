import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import type { DesignPlugin } from './design-plugins'
import { pluginState } from './design-plugins'
import { ItemGrid, ItemRow, MarketRow, MarketSection, SkeletonGrid, TileIcon } from './pieces'

/**
 * Plugins on this computer: an `open-design.json` package that waits in quarantine until its
 * files are approved. A row opens its manifest; installing and scaffolding are the rows above.
 */
export function DesignPluginsPanel({ plugins, loading, query, onInstall, onScaffold, onOpen }: {
  plugins: DesignPlugin[]
  loading: boolean
  query: string
  onInstall: () => void
  onScaffold: () => void
  onOpen: (plugin: DesignPlugin) => void
}) {
  const tr = useTr()
  const shown = query
    ? plugins.filter((p) => `${p.title} ${p.id} ${p.kind} ${pluginState(p)}`.toLowerCase().includes(query.toLowerCase()))
    : plugins
  return (
    <div className="market-panel-scroll fade-in">
      <ItemGrid>
        <MarketRow
          title={tr('Install a plugin')}
          subtitle={tr('A folder, an https archive, or an id this computer has')}
          added={false}
          addLabel="Install"
          icon={<TileIcon name="shippingbox" />}
          onAdd={onInstall}
        />
        <MarketRow
          title={tr('Create a plugin')}
          subtitle={tr('Writes a minimal skill plugin you can edit')}
          added={false}
          addLabel="New"
          icon={<TileIcon name="square.and.pencil" />}
          onAdd={onScaffold}
        />
      </ItemGrid>
      {loading ? <SkeletonGrid /> : null}
      {!loading && shown.length ? (
        <MarketSection title={tr('On this computer')}>
          <ItemGrid>
            {shown.map((plugin) => (
              <ItemRow
                key={`${plugin.id}@${plugin.version}`}
                title={plugin.title || plugin.id}
                subtitle={`${plugin.id} · ${plugin.version} · ${plugin.kind} · ${tr(pluginState(plugin))}`}
                icon={<TileIcon name={plugin.approved && !plugin.revoked ? 'checkmark.seal' : 'shippingbox'} />}
                onOpen={() => onOpen(plugin)}
                trailing={(
                  <Text size="caption" tone={plugin.approved && !plugin.revoked ? 'secondary' : 'tertiary'}>
                    {tr(pluginState(plugin))}
                  </Text>
                )}
              />
            ))}
          </ItemGrid>
        </MarketSection>
      ) : null}
      {!loading && !shown.length ? (
        <Text tone="secondary">
          {query
            ? tr('No plugins match “{query}”.').replaceAll('{query}', query)
            : tr('No plugins yet. Install one, or create one to write.')}
        </Text>
      ) : null}
    </div>
  )
}
