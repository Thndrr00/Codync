# Services

The user's own web services, each in a window of Codync beside n8n's editor: **Penpot** (design),
**Gitea** and **Forgejo** (code), **Karakeep**, **Linkding** and **Linkwarden** (bookmarks and saved
links), **Outline**, **Memos** and **Docmost** (wikis and notes), **Vaultwarden** (passwords),
**Immich** (photos), **Uptime Kuma** (status), **Grafana** (dashboards), **Mealie** (recipes),
**Umami** (analytics), **Paperless-ngx** (documents), **Jellyfin** and **Navidrome** (media),
**Miniflux** (feeds), **Vikunja** (tasks), **Shlink** (short links), **Home Assistant** (home),
**Actual Budget** (finances), **Wallabag** (reading), **Nextcloud** (files), **AdGuard Home**
(DNS), **Syncthing** (file sync), **qBittorrent** (downloads), **TriliumNext** (notes), **Pi-hole**
(DNS) and **OmniRoute** (the gateway's own dashboard). They enter as **Solo URL**: each
needs its own database and stack, so the host doesn't run them. It keeps the address of each, how
its window signs in, and the last update check; a window shows the service. OmniRoute is the
exception with a known address: its dashboard is `http://127.0.0.1:20128/`, so its card in a bot's
Agent settings offers **Dashboard** once Codync confirms it is the gateway. Clearing that address
keeps it cleared, and **Use the default** in Settings puts it back.

## Where it is

| | |
|---|---|
| Rail | One icon per service, after n8n: the icon `apps/desktop/src/shared/services.ts` names for it (a few repeat by kind: link, doc, network, chart.bar). Its tooltip names the address in use or says where to set one, a dot marks a newer release, and a dot of another colour marks a failed check |
| Settings | **Services**: a search over name, id, address and error; the rows most in need first (a newer release, then a failed check, then an address); per service, its address, **Save**, **Open**, **Copy**, **Clear**, **Use the default**, how it signs in, **Check for updates** and whether it checks by itself; the heading counts the ones with an address (`3/31`) and **Check all** asks every configured instance at once |
| Host | `service.<id>.url`, `.cleared`, `.auth`, `.auto`, `.update`, `.version`, `.latest` and `.checked` in `kv` (`.cleared` marks a known default the person removed, so it isn't restored); `servicesStatus`, `setServiceUrl`, `setServiceOption`, `serviceCheck`, `setServiceUpdate` and `serviceUpdate` in `host/src/api/host.rs`, `host/src/services.rs`. `codync-host services` lists the same state in a terminal and `services check all` asks every instance |
| App | `apps/desktop/src/shared/services.ts` (the one list), `main/services.ts` (the windows), `views/settings/ServicesSettings.tsx`, `views/AppRail.tsx`; phones: `apps/ios/Kit/Sources/CodyncUI/Marketplace/ServiceBrowser.swift` and `apps/android/app/src/main/kotlin/com/codync/android/ServiceBrowser.kt` (the in-app page) |

A service's window also opens from a link: `codync://services/<id>` (or `codync-dev://…` in the dev app)
is routed by `main/service-link.ts` before the sign-in flow, and **Copy link** in Settings puts it in the
clipboard.

Each window keeps its size and place (`window-bounds.json`, `main/window-bounds.ts`): a monitor that is
gone keeps the size and drops the place, so a window is never restored off screen.

`hello` carries `services` — one entry per service with `name`, `url`, `defaultUrl` (the address this
computer knows when the person hasn't typed one), `auth`, `autoUpdate`, `version`, `latest`,
`checkedAt`, `error` and `updateAvailable` — so the rail and Settings know them as soon as a window
opens; this computer's own apps also get `update`. Every change answers with the
whole state and sends a `services` event; an empty `url` clears that service.

On iPhone and Android, the computer's **Extensions → Services** lists the ones with an address and
opens one inside Codync, with the session the app already has, or in the phone's browser for the
service's own account; the address itself is still set on the computer. The list is searchable, a
check shows how long ago it ran, and a service the computer knows by default reads **Default** until
it is used. A service on the computer's own loopback (`127.0.0.1`, as OmniRoute's dashboard is) says
**On the computer** there instead: a phone's `127.0.0.1` is the phone, so it opens from Codync on the
computer.

## Sign-in

Each service picks how its window signs in:

- **Its own**: on the desktop, a session of its own in Codync (`persist:service-<id>`), kept for
  that service. What you sign in there never touches the app's session, and it stays signed in
  between runs. On iPhone, a persistent store of its own for that service (iOS 17's per-service
  stores); on Android, the phone's browser, since its web view keeps one session for the app.
- **The app's**: the session the rest of Codync uses, so a service you already signed in elsewhere
  opens signed in here — Codync's automatic sign-in. On the phones it is the web view inside
  Codync.

Both are always available: the desktop picks it in Settings and restarts that window, and the phones'
service sheet switches between **Codync's** and **Its own** (a store kept inside Codync on iPhone,
the phone's browser on Android, whose web view keeps one session for the app). The phone remembers
the last choice for each service, on the device, separately from the computer's setting, and starts
there next time (**Codync's** until you pick otherwise). Nothing is injected and no credentials are
stored: the service's own login runs in the window, as in a browser.

## The CLI

```console
codync-host services                   # each service, its address and its last check
codync-host services check all         # ask every instance with an address
codync-host services check gitea       # ask one
codync-host services set gitea https://git.example.com
codync-host services clear gitea       # forget it and what was known of it
codync-host services update gitea      # run the update line saved for it
codync-host services update all        # every one with a newer release and a line
codync-host services auto gitea off    # stop it checking by itself
codync-host services doctor            # one verdict per service: ok, update, stale or an error
codync-host services list --json       # the host's answer, as it is
```

A check asks the instance its version and the project its latest release, exactly as the app does;
a row that cannot be reached says why instead of hiding it. `doctor` turns that into one verdict per
configured service — `ok`, `update`, `stale` (not checked in a week) or an error — and exits non-zero
when any of them is unreachable, so a cron job can watch the machine.

## Updates

**Check for updates** asks the instance and the project:

- The instance's version, where it says one without signing in: Gitea's and Forgejo's
  `/api/v1/version`, Immich's `/api/server-info/version`, Grafana's `/api/health`, Mealie's
  `/api/app/about`, Paperless-ngx's `/api/status/`, Jellyfin's `/System/Info/Public`, Vikunja's
  `/api/v1/info`, Nextcloud's `/status.php`, Wallabag's `/api/info`, Shlink's `/rest/health`,
  Memos's `/api/instance/profile`, Linkwarden's `/api/v1/config` and Actual Budget's `/info`
  (`build.version`), plus Navidrome's `/api/v1/server`. The others only prove they answer; AdGuard
  Home's version needs a login.
- The project's latest release, from its GitHub releases (`v` and `release-` prefixes stripped),
  or from Codeberg's releases for Forgejo, and whether it is later than the instance's version.

The row shows `1.22.0 · up to date`, `1.22.0 → 1.23.0 · update available`, or the error, with the
time of the last check. **Releases**
opens the project's release page in the browser. With **Check for updates by itself** on, opening
Services checks the ones whose last check is more than a day old, and saving a new address checks
that instance right away. A check that failed doesn't count as done: it is tried again the next time
the page opens. Changing the address forgets what was known of the old one: its version, its latest
release, its last check and its update command, which pointed at the old deployment.

Codync does not replace a server it doesn't run by itself, but it can run the update the person
writes for it.

## Updating from Codync

Each service can carry an **Update command**, a line typed on the computer, such as
`cd /srv/gitea && docker compose pull && docker compose up -d`. When a check finds a newer release,
**Update** asks once and runs that line on the computer, as the user, with the user's files and
network — a shell, as in a terminal, not a sandbox — with a ten-minute limit; its output opens in a
dialog and Codync asks the instance its version again afterwards. **Update all** runs every service
that has a newer release and a command, one after another, and reports each result.

Without a command there is nothing to run: **Releases** opens the project's page and the update
stays with the instance's own admin page, package or container. The phones can check and open a
service, but the command and the update itself stay on the computer: `setServiceUpdate` and
`serviceUpdate` are local-only, and `servicesStatus` and the `services` events leave the command out
for a paired device.

A service that doesn't tell its version without signing in has nothing to compare, so **Update** is
manual: it appears whenever a command is saved, and **Update all** includes it when the latest release
is known. The ten-minute limit ends the line and the processes it starts itself (its process group
on Unix, the whole tree on Windows). A service something else manages, such as a container stack or
a systemd unit, keeps running.

## Adding a service

One shared list, the host's table and the demo's sample state:

1. `host/src/services.rs`: `SERVICES` — the id, the name and the repository of its releases (GitHub,
   or Codeberg for Forgejo); its version endpoint, when it has one without signing in, goes in
   `check`.
2. `apps/desktop/src/shared/services.ts`: the same id, its title, rail icon, placeholder address
   and releases URL. The rail, Settings and the windows in the main process all read this one list.
3. `apps/desktop/src/renderer/demo/fake-host.ts`: one more sample entry for the demo.

## What it isn't

- Not a bundled server: the host never starts any of these services or their databases.
- Not a connector: bots don't get their APIs. A service a bot should use through its API is a
  connector of its own.
