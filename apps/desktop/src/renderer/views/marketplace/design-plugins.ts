import { isBelow } from '@shared/compat'
import type { HostClient } from '../../client/host-client'

// OpenDesign plugins (host/src/market/plugins): an `open-design.json` package installed from a
// folder, an https archive or this computer's registry. A new payload always waits in quarantine
// until the owner approves it, and only approval installs what it carries.

/** One entry of this computer's plugin registry (`plugins`). */
export interface DesignPlugin {
  id: string
  version: string
  title: string
  /** `skill`, `scenario`, `bundle` or `atom`. */
  kind: string
  installed: boolean
  approved: boolean
  revoked: boolean
  sha256?: string
  signature?: string
  signedBy?: string
  path?: string
  /** The quarantined manifest, while its folder is still there. */
  specVersion?: string
  name?: string
  description?: string
  mode?: string
  capabilities?: string[]
  inputs?: DesignPluginInput[]
  designSystem?: string
}

/** One value a manifest says a client may ask for. Listed; nothing answers it yet. */
export interface DesignPluginInput {
  id: string
  label: string
  type: string
  required?: boolean
}

export interface DesignPluginList {
  items: DesignPlugin[]
  registry?: string
  folder?: string
}

/** What a plugin writes when it is scaffolded (`pluginScaffold`). */
export interface PluginScaffold {
  path: string
  files?: string[]
  ok?: boolean
  issues?: { path: string; message: string }[]
}

/** The first host with the plugin methods; an older one has none, so Extensions leaves Plugins out. */
export const PLUGINS_HOST = '2.39.0'

/** Whether this computer can list and install plugins. */
export const hasPlugins = (hostVersion: string | undefined) => !!hostVersion && !isBelow(hostVersion, PLUGINS_HOST)

/** The registry, or none from a host that doesn't answer. */
export async function designPlugins(client: HostClient): Promise<DesignPluginList> {
  const answer = await client.call<DesignPluginList>('plugins', {})
  return { items: answer.items ?? [], registry: answer.registry, folder: answer.folder }
}

/** Where a plugin stands: it is usable only once the owner approved the files that are there now. */
export function pluginState(plugin: DesignPlugin): string {
  if (plugin.revoked) return 'Revoked'
  if (plugin.approved) return 'Approved'
  if (plugin.installed) return 'Quarantined'
  return 'Not installed'
}

export const pluginCalls = {
  /** A local folder, an https archive or an id this registry already has; it lands unapproved. */
  install: async (client: HostClient, source: string) =>
    (await client.call<{ plugin: DesignPlugin; requiresApproval: boolean }>('installPlugin', { source }, 120_000)).plugin,
  approve: async (client: HostClient, plugin: DesignPlugin) =>
    (await client.call<{ plugin: DesignPlugin }>('approvePlugin', { id: plugin.id, version: plugin.version }, 120_000)).plugin,
  revoke: async (client: HostClient, plugin: DesignPlugin) =>
    (await client.call<{ plugin: DesignPlugin }>('revokePlugin', { id: plugin.id, version: plugin.version }, 60_000)).plugin,
  /** A minimal `skill` plugin under `~/.codync/plugins/scaffold/<id>`. */
  scaffold: (client: HostClient, id: string, title: string) =>
    client.call<PluginScaffold>('pluginScaffold', { id, title }, 60_000),
}
