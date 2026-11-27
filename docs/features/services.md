# Services

The user's own web services, each in a window of Codync beside n8n's editor: **Penpot** (design),
**Gitea** (code), **Karakeep** and **Linkding** (bookmarks), **Outline** (wiki), **Vaultwarden**
(passwords), **Immich** (photos) and **Uptime Kuma** (status). They enter as **Solo URL**: each
needs its own database and stack, so the host doesn't run them. It keeps the address of each, and a
window shows it.

Penpot came first, as the Figma-like tool the catalog lists; the other three follow the same shape.

## Where it is

| | |
|---|---|
| Rail | One icon per service, after n8n: `square.and.pencil`, `network`, `book`, `doc`, `lock.shield`, `photo`, `checkmark.seal`, `link`. With no address yet it opens Settings instead |
| Settings | **Services**: a row per service with its address, **Save** and **Open** |
| Host | `service.<id>.url` in `kv`; `servicesStatus` and `setServiceUrl` in `host/src/api/host.rs`, `host/src/services.rs` |
| App | `apps/desktop/src/main/services.ts` (the windows), `views/settings/ServicesSettings.tsx`, `views/AppRail.tsx` |

`hello` carries `services` — one entry per service, each an address or `null` — so
the rail and Settings know them as soon as a window opens. `setServiceUrl` takes `service` and `url`,
validates `http`/`https`, saves, answers with the whole state and sends a `services` event; an empty
`url` clears that service.

## The windows

- One `BrowserWindow` per service, 1280×820, titled with its name, with the app's preload, `sandbox`
  and no Node in the page — like n8n's editor.
- It loads the saved address. Navigation and redirects stay inside that address's origin; a link
  anywhere else opens in the system browser.
- No cookies are injected and no credentials are kept: each service's own login runs inside its
  window, in the app's session, as it would in a browser.
- Closing a window forgets it; opening again loads the address afresh.

## Adding a service

Three short lists, no other code:

1. `host/src/services.rs`: `SERVICES` — the id and the name.
2. `apps/desktop/src/main/services.ts`: `SERVICES` — the id and the window title.
3. `apps/desktop/src/renderer/views/AppRail.tsx` and `views/settings/ServicesSettings.tsx`: the id,
   the title, the rail icon and a placeholder address.

## What it isn't

- Not a bundled server: the host never starts any of these services or their databases.
- Not a connector: bots don't get their APIs. A service a bot should use through its API is a
  connector of its own.
