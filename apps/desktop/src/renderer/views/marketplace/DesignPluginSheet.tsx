import { useState } from 'react'
import { Button, CardForm, CardSection, Spinner, ValueRow } from '../../components/Controls'
import { ModalHeader, SheetPage } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { pluginCalls, pluginState, type DesignPlugin, type PluginScaffold } from './design-plugins'
import { ErrorText, Field } from './pieces'
import { errorText } from './market-models'

/** A plugin's page: what its manifest says, whether it is quarantined, and the owner's verdict. */
export function DesignPluginSheet({ plugin, onChanged }: { plugin: DesignPlugin; onChanged: (next: DesignPlugin) => void }) {
  const tr = useTr()
  const store = useStore()
  const [busy, setBusy] = useState<'approve' | 'revoke' | null>(null)
  const [error, setError] = useState<string | null>(null)
  const state = pluginState(plugin)
  const live = plugin.installed && !plugin.revoked

  const decide = async (which: 'approve' | 'revoke') => {
    setBusy(which)
    setError(null)
    try {
      const client = await store.ready()
      onChanged(which === 'approve' ? await pluginCalls.approve(client, plugin) : await pluginCalls.revoke(client, plugin))
    } catch (e) {
      setError(errorText(e))
    }
    setBusy(null)
  }

  const trailing = busy ? <Spinner /> : (
    <HStack as="span" gap={8} align="stretch">
      {plugin.approved && !plugin.revoked ? (
        <Button kind="secondary" onClick={() => void decide('revoke')}>{tr('Revoke')}</Button>
      ) : null}
      {!plugin.revoked && plugin.installed ? (
        <Button onClick={() => void decide('approve')}>{tr('Approve')}</Button>
      ) : null}
    </HStack>
  )

  return (
    <SheetPage>
      <ModalHeader icon="shippingbox" title={plugin.title || plugin.id} subtitle={`${plugin.id} · ${plugin.version}`} trailing={trailing} />
      <CardForm>
        <CardSection title={tr('State')}>
          <Text weight="semibold" tone={plugin.approved && !plugin.revoked ? 'text' : 'secondary'}>{tr(state)}</Text>
          <Text size="subheadline" tone="secondary">
            {tr(plugin.revoked
              ? 'Approval was taken back. This version is never used or installed again; what an earlier approval installed stays.'
              : plugin.approved
                ? 'The owner approved these files. What it carries is installed and in use.'
                : live
                  ? 'Quarantined: the files are here, but nothing runs them and nothing was installed. Approve them to use it.'
                  : 'Nothing is installed from this entry. Install it again to review the files.')}
          </Text>
        </CardSection>
        <CardSection title={tr('Manifest')}>
          <ValueRow label={tr('Kind')}>{tr(plugin.kind)}</ValueRow>
          <ValueRow label={tr('Version')}>{plugin.version}</ValueRow>
          {plugin.specVersion ? <ValueRow label={tr('Spec')}>{plugin.specVersion}</ValueRow> : null}
          {plugin.name ? <ValueRow label={tr('Id')}>{plugin.name}</ValueRow> : null}
          {plugin.mode ? <ValueRow label={tr('Mode')}>{plugin.mode}</ValueRow> : null}
          {plugin.designSystem ? <ValueRow label={tr('Design system')}>{plugin.designSystem}</ValueRow> : null}
          {plugin.path ? <ValueRow label={tr('Folder')}><Text className="settings-mono">{plugin.path}</Text></ValueRow> : null}
        </CardSection>
        {plugin.description ? (
          <CardSection title={tr('About')}>
            <Text tone="secondary" className="selectable">{plugin.description}</Text>
          </CardSection>
        ) : null}
        <CardSection
          title={tr('Capabilities')}
          footer="Only prompt:inject is granted yet; a manifest asking for more is refused when it is read."
        >
          {plugin.capabilities?.length
            ? plugin.capabilities.map((capability) => <Text key={capability} className="settings-mono">{capability}</Text>)
            : <Text tone="secondary">{tr('None listed.')}</Text>}
        </CardSection>
        {plugin.inputs?.length ? (
          <CardSection title={tr('Inputs')} footer="Listed for a client that will render them; nothing answers them yet.">
            {plugin.inputs.map((input) => (
              <ValueRow key={input.id} label={input.label} detail={input.type}>
                {input.required ? tr('Required') : tr('Optional')}
              </ValueRow>
            ))}
          </CardSection>
        ) : null}
        <CardSection title={tr('Integrity')} footer="A digest of the files, not of who made them: it shows the payload didn't change after install.">
          <ValueRow label="SHA-256">{plugin.sha256 ? <Text className="settings-mono">{plugin.sha256}</Text> : <Text tone="secondary">—</Text>}</ValueRow>
          {plugin.signedBy ? <ValueRow label={tr('Signed by')} detail={plugin.signature}>{plugin.signedBy}</ValueRow> : null}
        </CardSection>
        {error ? <CardSection><ErrorText text={error} /></CardSection> : null}
      </CardForm>
    </SheetPage>
  )
}

/** Installing a plugin: a folder on this computer, an https archive, or an id the registry has. */
export function InstallPluginSheet({ onInstalled }: { onInstalled: (plugin: DesignPlugin) => void }) {
  const tr = useTr()
  const store = useStore()
  const [source, setSource] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const install = async () => {
    if (!source.trim()) return
    setBusy(true)
    setError(null)
    try {
      onInstalled(await pluginCalls.install(await store.ready(), source.trim()))
    } catch (e) {
      setError(errorText(e))
    }
    setBusy(false)
  }

  return (
    <SheetPage>
      <ModalHeader icon="shippingbox" title={tr('Install a plugin')} />
      <CardForm>
        <CardSection
          title={tr('Source')}
          footer="A new payload always waits unapproved, even at a version that was approved before: an approval is about the files."
        >
          <VStack gap={8}>
            <Field
              label="Folder or URL"
              value={source}
              onChange={setSource}
              placeholder="~/plugins/my-plugin or https://example.com/plugin.zip"
              mono
            />
            <Text size="caption" tone="tertiary">
              {tr('A folder on this computer, an https .zip or .tar.gz, or an id this computer already knows.')}
            </Text>
          </VStack>
        </CardSection>
        <CardSection>
          <HStack gap={10}>
            <Button disabled={busy || !source.trim()} onClick={() => void install()}>{busy ? tr('Installing…') : tr('Install')}</Button>
            <Text size="caption" tone="tertiary">{tr('Nothing is installed until you approve it.')}</Text>
          </HStack>
          {error ? <ErrorText text={error} /> : null}
        </CardSection>
      </CardForm>
    </SheetPage>
  )
}

/** Scaffolding a plugin: an id and a title write a minimal skill plugin to edit. */
export function ScaffoldPluginSheet() {
  const tr = useTr()
  const store = useStore()
  const [id, setId] = useState('')
  const [title, setTitle] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [done, setDone] = useState<PluginScaffold | null>(null)

  const scaffold = async () => {
    if (!id.trim()) return
    setBusy(true)
    setError(null)
    try {
      setDone(await pluginCalls.scaffold(await store.ready(), id.trim(), title.trim() || id.trim()))
    } catch (e) {
      setError(errorText(e))
    }
    setBusy(false)
  }

  return (
    <SheetPage>
      <ModalHeader icon="square.and.pencil" title={tr('Create a plugin')} />
      <CardForm>
        <CardSection
          title={tr('New plugin')}
          footer="A minimal skill plugin (open-design.json, skill/SKILL.md, README.md). A folder that isn't empty is never overwritten."
        >
          <VStack gap={8}>
            <Field label="Id" value={id} onChange={setId} placeholder="od-logo" mono />
            <Field label="Title" value={title} onChange={setTitle} placeholder="Logo system" />
          </VStack>
        </CardSection>
        <CardSection>
          <HStack gap={10}>
            <Button disabled={busy || !id.trim()} onClick={() => void scaffold()}>{busy ? tr('Writing…') : tr('Create')}</Button>
          </HStack>
          {done ? (
            <VStack gap={4}>
              <Text size="subheadline" tone="text" className="selectable">{done.path}</Text>
              {done.files?.length ? <Text size="caption" tone="secondary">{done.files.join(', ')}</Text> : null}
              {done.ok === false ? <Text size="caption" tone="danger">{tr('The manifest still has issues.')}</Text> : null}
            </VStack>
          ) : null}
          {error ? <ErrorText text={error} /> : null}
        </CardSection>
      </CardForm>
    </SheetPage>
  )
}
