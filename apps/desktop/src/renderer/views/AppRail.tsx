import type { ReactNode } from 'react'
import type { N8nState, ServiceState } from '@shared/models'
import { Icon } from '../components/Icon'
import { useTr } from '../lib/use-language'
import appIcon from '../../../resources/icon.png'
import './app-rail.css'

/** Where the rail's icons point. The panel shows the list of the one that is current. */
export type AppRailPage = 'bots' | 'canvas' | 'usage' | 'marketplace' | 'settings'

/** One icon in the rail: a square button with a tooltip and a selected state. */
function RailButton({ label, icon, current, onClick, children, status }: {
  label: string
  icon?: string
  current?: boolean
  onClick: () => void
  children?: ReactNode
  /** A dot under the icon: `running`, `starting`, `error` or `off`. */
  status?: string
}) {
  return (
    <button
      type="button"
      className="app-rail-button"
      data-current={current ? 'true' : undefined}
      aria-label={label}
      aria-current={current ? 'page' : undefined}
      title={label}
      onClick={onClick}
    >
      {children ?? <Icon name={icon ?? 'circle'} size={19} />}
      {status ? <span className={`app-rail-dot ${status}`} aria-hidden /> : null}
    </button>
  )
}

/** The services with a window, in the rail's order, with their icons. */
const SERVICES = [
  { id: 'penpot', title: 'Penpot', icon: 'square.and.pencil' },
  { id: 'gitea', title: 'Gitea', icon: 'network' },
  { id: 'forgejo', title: 'Forgejo', icon: 'network' },
  { id: 'karakeep', title: 'Karakeep', icon: 'book' },
  { id: 'outline', title: 'Outline', icon: 'doc' },
  { id: 'vaultwarden', title: 'Vaultwarden', icon: 'lock.shield' },
  { id: 'immich', title: 'Immich', icon: 'photo' },
  { id: 'uptime-kuma', title: 'Uptime Kuma', icon: 'checkmark.seal' },
  { id: 'linkding', title: 'Linkding', icon: 'link' },
  { id: 'grafana', title: 'Grafana', icon: 'chart.bar' },
  { id: 'mealie', title: 'Mealie', icon: 'fork.knife' },
  { id: 'umami', title: 'Umami', icon: 'chart.line.uptrend.xyaxis' },
  { id: 'paperless', title: 'Paperless-ngx', icon: 'archivebox' },
  { id: 'jellyfin', title: 'Jellyfin', icon: 'film' },
]

function n8nStatus(n8n: N8nState | null | undefined): string {
  if (n8n?.state === 'running') return 'running'
  if (n8n?.state === 'starting') return 'starting'
  if (n8n?.state === 'error') return 'error'
  return 'off'
}

/**
 * The window's icon rail, in the shape of OpenBot's: the app at the top, the
 * pages in the middle, and the account and settings at the bottom. The list
 * panel beside it changes with the page.
 */
export function AppRail({ active, onBots, onCanvas, onUsage, onN8n, onService, onBrowser, onExtensions, onSettings, onAccount, accountOpen, update, account, n8n, services }: {
  active: AppRailPage
  onBots: () => void
  onCanvas: () => void
  onUsage: () => void
  onN8n: () => void
  onService: (id: string) => void
  onBrowser: () => void
  onExtensions: () => void
  onSettings: () => void
  onAccount: () => void
  accountOpen: boolean
  update?: ReactNode
  account?: ReactNode
  n8n?: N8nState | null
  /** Each service's state: one with an update available shows a dot. */
  services?: Record<string, ServiceState> | null
}) {
  const tr = useTr()
  return (
    <nav className="app-rail" aria-label={tr('Codync')}>
      <div className="app-rail-logo-wrap">
        <img className="app-rail-logo" src={appIcon} alt={tr('Codync')} draggable={false} />
      </div>
      <div className="app-rail-group">
        <RailButton label={tr('Bots')} icon="bubble.left.and.bubble.right" current={active === 'bots'} onClick={onBots} />
        <RailButton label={tr('Bot canvas')} icon="arrow.triangle.branch" current={active === 'canvas'} onClick={onCanvas} />
        <RailButton label={tr('Usage')} icon="gauge.with.dots.needle.33percent" current={active === 'usage'} onClick={onUsage} />
        <RailButton
          label={tr('n8n: the workflow editor, run by this computer')}
          icon="point.3.connected.trianglepath.dotted"
          onClick={onN8n}
          status={n8nStatus(n8n)}
        />
        {SERVICES.map((service) => (
          <RailButton
            key={service.id}
            label={tr(`${service.title}: your own instance`)}
            icon={service.icon}
            onClick={() => onService(service.id)}
            status={services?.[service.id]?.updateAvailable ? 'update' : undefined}
          />
        ))}
        <RailButton label={tr('Browser')} icon="globe" onClick={onBrowser} />
        <RailButton label={tr('Extensions')} icon="square.grid.2x2" current={active === 'marketplace'} onClick={onExtensions} />
      </div>
      <div className="app-rail-group app-rail-bottom">
        {update}
        <RailButton label={tr('Settings')} icon="gearshape" current={active === 'settings'} onClick={onSettings} />
        <button
          type="button"
          className={`app-rail-account ${accountOpen ? 'open' : ''}`}
          aria-label={tr('Open account menu for Account')}
          aria-expanded={accountOpen}
          title={tr('Account menu')}
          onClick={onAccount}
        >
          {account}
        </button>
      </div>
    </nav>
  )
}
