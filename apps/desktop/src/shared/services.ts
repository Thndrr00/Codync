/**
 * The user's own web services, in one list: the rail's icons, Settings' cards and the windows the
 * main process opens all read it, so an id can't be in one place and missing from another.
 */
export interface Service {
  /** The id the host knows it by. */
  id: string
  title: string
  /** SF Symbol the rail draws (Lucide has a fallback for Linux and Windows). */
  icon: string
  /** An address to show as a hint in Settings. */
  placeholder: string
  /** The project's release page. */
  releases: string
}

export const SERVICES: Service[] = [
  { id: 'penpot', title: 'Penpot', icon: 'square.and.pencil', placeholder: 'https://penpot.example.com', releases: 'https://github.com/penpot/penpot/releases' },
  { id: 'gitea', title: 'Gitea', icon: 'network', placeholder: 'https://git.example.com', releases: 'https://github.com/go-gitea/gitea/releases' },
  { id: 'forgejo', title: 'Forgejo', icon: 'network', placeholder: 'https://forgejo.example.com', releases: 'https://codeberg.org/forgejo/forgejo/releases' },
  { id: 'karakeep', title: 'Karakeep', icon: 'book', placeholder: 'https://keep.example.com', releases: 'https://github.com/karakeep-app/karakeep/releases' },
  { id: 'outline', title: 'Outline', icon: 'doc', placeholder: 'https://docs.example.com', releases: 'https://github.com/outline/outline/releases' },
  { id: 'vaultwarden', title: 'Vaultwarden', icon: 'lock.shield', placeholder: 'https://vault.example.com', releases: 'https://github.com/dani-garcia/vaultwarden/releases' },
  { id: 'immich', title: 'Immich', icon: 'photo', placeholder: 'https://photos.example.com', releases: 'https://github.com/immich-app/immich/releases' },
  { id: 'uptime-kuma', title: 'Uptime Kuma', icon: 'checkmark.seal', placeholder: 'https://status.example.com', releases: 'https://github.com/louislam/uptime-kuma/releases' },
  { id: 'linkding', title: 'Linkding', icon: 'link', placeholder: 'https://links.example.com', releases: 'https://github.com/sissbruecker/linkding/releases' },
  { id: 'grafana', title: 'Grafana', icon: 'chart.bar', placeholder: 'https://grafana.example.com', releases: 'https://github.com/grafana/grafana/releases' },
  { id: 'mealie', title: 'Mealie', icon: 'fork.knife', placeholder: 'https://mealie.example.com', releases: 'https://github.com/mealie-recipes/mealie/releases' },
  { id: 'umami', title: 'Umami', icon: 'chart.line.uptrend.xyaxis', placeholder: 'https://analytics.example.com', releases: 'https://github.com/umami-software/umami/releases' },
  { id: 'paperless', title: 'Paperless-ngx', icon: 'archivebox', placeholder: 'https://paperless.example.com', releases: 'https://github.com/paperless-ngx/paperless-ngx/releases' },
  { id: 'jellyfin', title: 'Jellyfin', icon: 'film', placeholder: 'https://jellyfin.example.com', releases: 'https://github.com/jellyfin/jellyfin/releases' },
  { id: 'linkwarden', title: 'Linkwarden', icon: 'link', placeholder: 'https://linkwarden.example.com', releases: 'https://github.com/linkwarden/linkwarden/releases' },
  { id: 'miniflux', title: 'Miniflux', icon: 'doc', placeholder: 'https://rss.example.com', releases: 'https://github.com/miniflux/v2/releases' },
  { id: 'vikunja', title: 'Vikunja', icon: 'checkmark.seal', placeholder: 'https://tasks.example.com', releases: 'https://github.com/go-vikunja/vikunja/releases' },
  { id: 'shlink', title: 'Shlink', icon: 'link', placeholder: 'https://sh.example.com', releases: 'https://github.com/shlinkio/shlink/releases' },
  { id: 'memos', title: 'Memos', icon: 'square.and.pencil', placeholder: 'https://memos.example.com', releases: 'https://github.com/usememos/memos/releases' },
  { id: 'docmost', title: 'Docmost', icon: 'doc', placeholder: 'https://wiki.example.com', releases: 'https://github.com/docmost/docmost/releases' },
  { id: 'navidrome', title: 'Navidrome', icon: 'film', placeholder: 'https://music.example.com', releases: 'https://github.com/navidrome/navidrome/releases' },
  { id: 'home-assistant', title: 'Home Assistant', icon: 'house.fill', placeholder: 'https://home.example.com', releases: 'https://github.com/home-assistant/core/releases' },
  { id: 'actual', title: 'Actual Budget', icon: 'chart.bar', placeholder: 'https://budget.example.com', releases: 'https://github.com/actualbudget/actual/releases' },
  { id: 'wallabag', title: 'Wallabag', icon: 'book', placeholder: 'https://read.example.com', releases: 'https://github.com/wallabag/wallabag/releases' },
  { id: 'nextcloud', title: 'Nextcloud', icon: 'network', placeholder: 'https://cloud.example.com', releases: 'https://github.com/nextcloud/server/releases' },
  { id: 'adguard-home', title: 'AdGuard Home', icon: 'lock.shield', placeholder: 'https://dns.example.com', releases: 'https://github.com/AdguardTeam/AdGuardHome/releases' },
  { id: 'syncthing', title: 'Syncthing', icon: 'arrow.triangle.2.circlepath', placeholder: 'http://127.0.0.1:8384', releases: 'https://github.com/syncthing/syncthing/releases' },
  { id: 'qbittorrent', title: 'qBittorrent', icon: 'arrow.down.circle', placeholder: 'http://127.0.0.1:8080', releases: 'https://github.com/qbittorrent/qBittorrent/releases' },
  { id: 'trilium', title: 'TriliumNext', icon: 'book', placeholder: 'https://notes.example.com', releases: 'https://github.com/TriliumNext/Trilium/releases' },
  { id: 'pihole', title: 'Pi-hole', icon: 'lock.shield', placeholder: 'http://127.0.0.1/admin', releases: 'https://github.com/pi-hole/pi-hole/releases' },
  { id: 'omniroute', title: 'OmniRoute', icon: 'arrow.triangle.2.circlepath', placeholder: 'http://127.0.0.1:20128', releases: 'https://github.com/diegosouzapw/OmniRoute/releases' },
]
