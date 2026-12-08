import { useState } from 'react'
import { Button, Spinner } from '../../components/Controls'
import { Icon } from '../../components/Icon'
import { Dialog, SheetPage } from '../../components/Overlay'
import { VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { useStore } from '../../store/context'
import { useTr } from '../../lib/use-language'
import { errorText, keyOnlyFailure, needsSignIn, type InstalledConnector } from './market-models'
import {
  connectorStatus,
  SIGN_IN_APP_NEEDED,
  SIGN_IN_FIELDS_NOTE,
  SIGN_IN_NEEDED,
  signInAppRefused,
  signInFieldsOnFailure,
  verifyOutcome,
} from './connector-status'
import { customServerOff, DISABLED_LABEL, isCustomServer, OFF_TAG } from './custom-server-status'
import { AppLogo, Field, FormSheet, ItemGrid, ItemRow, MarketSection, ScreenHeader, ServiceLogo, SkillGlyph } from './pieces'
import { SkillSheet, type SkillRef } from './SkillSheet'
import { McpToolsSheet } from './McpToolsSheet'
import { SignInAddressDialog } from './ConnectorSheets'
import { usePlugins } from './plugins'
import { mcpFailureLines } from './mcp-failure-lines'

export function InstalledView({ back, connectorId }: { back: () => void; connectorId?: string }) {
  const store = useStore()
  const tr = useTr()
  const plugins = usePlugins(store)
  const [removing, setRemoving] = useState<{ id: string; name: string; isSkill: boolean } | null>(null)
  const [signingIn, setSigningIn] = useState<string | null>(null)
  const [testing, setTesting] = useState<string | null>(null)
  const [testResult, setTestResult] = useState<{ id: string; text: string; signInApp: boolean } | null>(null)
  const [fieldValues, setFieldValues] = useState<Record<string, string>>({})
  const [valuesFor, setValuesFor] = useState<string | null>(null)
  const [turnedOn, setTurnedOn] = useState<string[]>([])
  const [turningOn, setTurningOn] = useState<string | null>(null)
  const [tools, setTools] = useState<{ id: string; name: string } | null>(null)
  const [viewingSkill, setViewingSkill] = useState<SkillRef | null>(null)
  const targeted = plugins.installedConnectors.find((connector) => connector.id === connectorId)
  const connectors = targeted ? [targeted, ...plugins.installedConnectors.filter((connector) => connector.id !== connectorId)] : plugins.installedConnectors
  const empty = plugins.installedConnectors.length === 0 && plugins.installedSkills.length === 0
  // A group has no connectors of its own; only agent bots turn a custom server on.
  const bots = [...store.bots.values()].filter((bot) => bot.kind !== 'group')

  const signIn = async (id: string) => {
    setSigningIn(id)
    try {
      await plugins.signIn(id)
    } catch (e) {
      const message = errorText(e)
      if (signInAppRefused(message)) {
        // The sign-in server refused Codync, so open the existing key form instead of a dead end.
        setTestResult({ id, text: SIGN_IN_APP_NEEDED, signInApp: true })
      } else {
        store.setError(message)
      }
    }
    setSigningIn(null)
  }

  const test = async (c: InstalledConnector) => {
    setTesting(c.id)
    setTestResult(null)
    let ok = false
    let failure: string | null = null
    try {
      if (connectorStatus(c).needsSignIn && c.auth === 'signedOut') {
        // OpenBot 17363: ask the sign-in server whether it can register Codync. No browser opens.
        await plugins.probeSignIn(c.id)
      } else {
        // A saved sign-in is not a working one: ask for sign-in instead of a misleading check.
        ok = (await plugins.verify(c.id)) === 'ready'
      }
    } catch (e) {
      failure = errorText(e)
    }
    const signInApp = signInAppRefused(failure)
    setTestResult({
      id: c.id,
      text: failure && !signInApp ? failure : verifyOutcome(c, ok, failure),
      signInApp,
    })
    setTesting(null)
  }

  /** Installed connectors were turned on for every bot; this is that same choice after a transfer. */
  const turnOn = async (c: InstalledConnector) => {
    setTurningOn(c.id)
    try {
      const client = await store.ready()
      await Promise.all(bots
        .filter((bot) => !bot.connectors.includes(c.id))
        .map((bot) => client.call('updateBot', { id: bot.id, connectors: [...bot.connectors, c.id] })))
      setTurnedOn((list) => [...list, c.id])
    } catch (e) {
      store.setError(errorText(e))
    }
    setTurningOn(null)
  }

  const saveFields = async (c: InstalledConnector) => {
    try {
      const fields = Object.fromEntries(Object.entries(fieldValues).filter(([, value]) => value.trim()))
      await plugins.saveFields(c.id, fields)
      setFieldValues({})
    } catch (e) {
      store.setError(errorText(e))
    }
  }

  const remove = async (r: { id: string; isSkill: boolean }) => {
    try {
      if (r.isSkill) await plugins.removeSkill(r.id)
      else await plugins.removeConnector(r.id)
    } catch (e) {
      store.setError(errorText(e))
    }
  }

  return (
    <SheetPage>
      <ScreenHeader title="Connectors & skills" onBack={back} />
      <div className="market-installed-body">
        <div className="market-scroll">
          <div className="market-page-content">
            {connectorId && !targeted && plugins.installedConnectors.length > 0 ? <Text tone="secondary">{tr('The requested connector is no longer installed.')}</Text> : null}
            {empty ? <EmptyState icon="shippingbox" title="Nothing installed" detail="Connectors and skills you add show up here." /> : null}
            {plugins.installedConnectors.length ? (
              <MarketSection title="Connectors">
                <ItemGrid>
                  {connectors.map((c) => {
                    const status = connectorStatus(c)
                    const result = testResult?.id === c.id ? testResult : null
                    // A refusal remembered from an earlier sign-in also opens the form.
                    const signInApp = result?.signInApp === true || signInAppRefused(c.lastFailure?.message)
                    const note = result?.text ?? null
                    const fields = signInFieldsOnFailure(c, signInApp)
                    const custom = isCustomServer(c)
                    const off = customServerOff(c, bots) && !turnedOn.includes(c.id)
                    const lines: string[] = []
                    if (off) {
                      lines.push(tr(DISABLED_LABEL))
                      if (status.label && !status.needsSignIn) lines.push(status.label)
                    }
                    if (status.needsSignIn) lines.push(signInApp ? SIGN_IN_APP_NEEDED : SIGN_IN_NEEDED)
                    if (c.lastFailure) lines.push(...mcpFailureLines(c.lastFailure))
                    if (note) lines.push(note)
                    if (!lines.length) lines.push(status.label)
                    const toggleValues = () => {
                      setFieldValues({})
                      setValuesFor(valuesFor === c.id ? null : c.id)
                    }
                    return (
                      <VStack key={c.id} gap={6}>
                        <ItemRow
                          title={c.name}
                          tag={off ? tr(OFF_TAG) : undefined}
                          subtitle={lines}
                          icon={c.kind === 'composio' ? <AppLogo url={c.logo} name={c.name} /> : <ServiceLogo name={c.name} registryName={c.registryName} />}
                          trailing={(
                            <>
                              {custom ? (
                                <span className="market-connector-state" title={tr(off ? DISABLED_LABEL : 'On')} aria-label={tr(off ? DISABLED_LABEL : 'On')}>
                                  <Icon name={off ? 'circle' : 'checkmark.circle.fill'} size={12} color={off ? 'var(--tertiary)' : 'var(--added)'} />
                                </span>
                              ) : null}
                              {off ? <Button kind="secondary" disabled={turningOn === c.id || bots.length === 0} onClick={() => void turnOn(c)}>{turningOn === c.id ? tr('Turning on…') : tr('Turn on')}</Button> : null}
                              {custom ? <Button kind="secondary" onClick={toggleValues}>{tr(valuesFor === c.id ? 'Hide values' : 'Values')}</Button> : null}
                              {signingIn === c.id ? <Spinner /> : !keyOnlyFailure(c) && (needsSignIn(c) || c.lastFailure?.kind === 'auth') ? <Button onClick={() => void signIn(c.id)}>{c.lastFailure?.kind === 'auth' ? 'Re-authenticate' : 'Sign in'}</Button> : null}
                              {testing === c.id ? <Spinner /> : <Button kind="secondary" onClick={() => void test(c)}>Test connection</Button>}
                              <Button kind="secondary" onClick={() => setTools(c)}>Tools &amp; requests</Button>
                              <RemoveButton title={c.name} onClick={() => setRemoving({ id: c.id, name: c.name, isSkill: false })} />
                            </>
                          )}
                        />
                        {note && fields.length && valuesFor !== c.id ? (
                          <div className="market-signin-fields">
                            <Text size="caption" tone="secondary">{SIGN_IN_FIELDS_NOTE}</Text>
                            {fields.map((name) => (
                              <Field key={name} label={name} secret value={fieldValues[name] ?? ''}
                                onChange={(value) => setFieldValues((old) => ({ ...old, [name]: value }))} />
                            ))}
                            <Button kind="secondary" disabled={!Object.values(fieldValues).some((value) => value.trim())}
                              onClick={() => void saveFields(c)}>Save sign-in fields</Button>
                          </div>
                        ) : null}
                        {custom && valuesFor === c.id ? (
                          <div className="market-signin-fields">
                            <Text size="caption" tone="secondary">{tr('Saved values are never shown. Type a new value to replace one.')}</Text>
                            {c.keys.length ? c.keys.map((name) => (
                              <Field key={name} label={name} secret value={fieldValues[name] ?? ''}
                                onChange={(value) => setFieldValues((old) => ({ ...old, [name]: value }))} />
                            )) : <Text size="caption" tone="secondary">{tr('This server has no saved values.')}</Text>}
                            {c.keys.length ? (
                              <Button kind="secondary" disabled={!Object.values(fieldValues).some((value) => value.trim())}
                                onClick={() => void saveFields(c)}>{tr('Save values')}</Button>
                            ) : null}
                            {off ? (
                              <Button kind="secondary" disabled={turningOn === c.id || bots.length === 0} onClick={() => void turnOn(c)}>
                                {turningOn === c.id ? tr('Turning on…') : tr('Turn on for every bot')}
                              </Button>
                            ) : <Text size="caption" tone="secondary">{tr('On for every bot.')}</Text>}
                            {off && bots.length === 0 ? <Text size="caption" tone="secondary">{tr('Add a bot first.')}</Text> : null}
                          </div>
                        ) : null}
                      </VStack>
                    )
                  })}
                </ItemGrid>
              </MarketSection>
            ) : null}
            {plugins.installedSkills.length ? (
              <MarketSection title="Skills">
                <ItemGrid>
                  {plugins.installedSkills.map((s) => (
                    <ItemRow
                      key={s.id}
                      title={s.name}
                      subtitle={s.description}
                      icon={<SkillGlyph />}
                      onOpen={() => setViewingSkill({ id: s.id, name: s.name, description: s.description })}
                      trailing={<RemoveButton title={s.name} onClick={() => setRemoving({ id: s.id, name: s.name, isSkill: true })} />}
                    />
                  ))}
                </ItemGrid>
              </MarketSection>
            ) : null}
          </div>
        </div>
      </div>
      <Dialog
        open={removing !== null}
        title={tr('Remove {name}?').replaceAll('{name}', removing?.name ?? '')}
        message={removing ? tr(removing.isSkill ? 'Bots stop using this skill.' : 'Bots lose this connector, and the keys saved for it are deleted.') : null}
        actions={removing ? [{ title: 'Remove', destructive: true, action: () => void remove(removing) }] : []}
        onClose={() => setRemoving(null)}
      />
      <FormSheet open={viewingSkill !== null} onClose={() => setViewingSkill(null)}>
        {viewingSkill ? <SkillSheet key={viewingSkill.name} skill={viewingSkill} /> : null}
      </FormSheet>
      <FormSheet open={tools !== null} onClose={() => setTools(null)}>
        {tools && <McpToolsSheet key={`${store.contextId}:${store.computer.id}:${tools.id}`} connector={tools} />}
      </FormSheet>
      <SignInAddressDialog />
    </SheetPage>
  )
}

/** A quiet "nothing here" message (replaces `ContentUnavailableView`). */
function EmptyState({ icon, title, detail }: { icon: string; title: string; detail: string }) {
  const tr = useTr()
  return (
    <VStack align="center" gap={8} className="market-empty">
      <Icon name={icon} size={28} color="var(--tertiary)" />
      <Text size="compactBody" weight="semibold" tone="text">{tr(title)}</Text>
      <Text size="compactSecondary" tone="secondary">{tr(detail)}</Text>
    </VStack>
  )
}

function RemoveButton({ title, onClick }: { title: string; onClick: () => void }) {
  return (
    <button
      title="Remove"
      aria-label={`Remove ${title}`}
      className="market-remove"
      onClick={(e) => {
        e.stopPropagation()
        onClick()
      }}
    >
      <Icon name="trash" size={13} />
    </button>
  )
}
