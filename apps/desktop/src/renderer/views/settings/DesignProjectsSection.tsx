import { useCallback, useEffect, useState } from 'react'
import { isGroup } from '@shared/models'
import {
  sharedDesignProjectArtifacts,
  sharedDesignProjectMembers,
  sharedDesignProjectsOf,
  type SharedDesignProject,
} from '@shared/design'
import { Button, CardSection, Switch, ValueRow } from '../../components/Controls'
import { FolderPicker } from '../../components/FolderPicker'
import { Sheet } from '../../components/Overlay'
import { HStack, VStack } from '../../components/Stack'
import { Text } from '../../components/Text'
import { lastPathComponent } from '../../lib/path'
import { useTr } from '../../lib/use-language'
import { useStore } from '../../store/context'
import { ErrorText, Field } from '../marketplace/pieces'
import { errorText } from './parts'

/**
 * The workspace folders shared with this computer's team (`designProjectsShared`, `shareDesignProject`): a
 * folder, the artifacts its bots published and the design system they follow, which each member bot reads as
 * a reference. Local to this computer: nothing here syncs to another computer or the cloud.
 */
export function DesignProjectsSection() {
  const store = useStore()
  const tr = useTr()
  const [projects, setProjects] = useState<SharedDesignProject[] | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [sharing, setSharing] = useState(false)
  const [picking, setPicking] = useState(false)
  const [path, setPath] = useState('')
  const [name, setName] = useState('')
  const [memberIds, setMemberIds] = useState<string[]>([])
  const [busy, setBusy] = useState(false)
  // A group chat publishes nothing of its own, so only bots can read a folder.
  const bots = store.roster.filter((bot) => !isGroup(bot))

  const load = useCallback(async () => {
    try {
      const answer = await (await store.ready()).call<unknown>('designProjectsShared', {})
      setProjects(sharedDesignProjectsOf(answer))
    } catch {
      // An older host has no shared projects: the section lists none and sharing stays out.
      setProjects([])
    }
  }, [store])

  useEffect(() => {
    void load()
  }, [load])

  const pick = (folder: string) => {
    setPicking(false)
    setPath(folder)
    if (!name.trim()) setName(lastPathComponent(folder))
    // A folder that is already a bot's workspace starts shared with that bot.
    setMemberIds(bots.filter((bot) => bot.cwd === folder).map((bot) => bot.id))
  }

  const share = async () => {
    if (!path || !name.trim()) return
    setBusy(true)
    setError(null)
    try {
      // The same folder and name is the same project: its readers change by what was added or taken out here.
      const existing = projects?.find((project) => project.path === path && project.name === name.trim())
      const before = new Set((existing?.members ?? []).map((member) => member.id))
      const addBotIds = memberIds.filter((id) => !before.has(id))
      const removeBotIds = [...before].filter((id) => !memberIds.includes(id))
      await (await store.ready()).call('shareDesignProject', { path, name: name.trim(), addBotIds, removeBotIds })
      setSharing(false)
      setPath('')
      setName('')
      setMemberIds([])
      await load()
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  const toggle = (id: string, on: boolean) =>
    setMemberIds((current) => (on ? [...current, id] : current.filter((member) => member !== id)))

  return (
    <CardSection
      title="Design projects"
      footer="A workspace folder, the artifacts its bots published and their design system, shared with the bots here that read it as a reference. Local to this computer: nothing syncs to your other computers or the cloud."
    >
      {projects === null ? (
        <Text tone="secondary">{tr('Checking…')}</Text>
      ) : projects.length === 0 ? (
        <Text tone="secondary">{tr('No folder is shared yet.')}</Text>
      ) : (
        projects.map((project) => (
          <ValueRow
            key={project.id}
            label={project.name}
            detail={`${project.path} · ${sharedDesignProjectArtifacts(project)} · ${sharedDesignProjectMembers(project)}`}
          />
        ))
      )}
      {sharing ? (
        <VStack gap={6} className="settings-stack">
          <ValueRow label="Folder" detail={path ? lastPathComponent(path) : tr('No folder chosen')}>
            <Button kind="secondary" disabled={busy} onClick={() => setPicking(true)}>
              {tr('Choose…')}
            </Button>
          </ValueRow>
          <Field label="Project name" value={name} onChange={setName} placeholder="e.g. Acme site" />
          {bots.length ? <Text size="caption" tone="secondary">{tr('Bots that read it')}</Text> : null}
          {bots.map((bot) => (
            <Switch key={bot.id} on={memberIds.includes(bot.id)} onChange={(on) => toggle(bot.id, on)} disabled={busy}>
              {bot.name}
            </Switch>
          ))}
          <HStack gap={8}>
            <Button disabled={busy || !path || !name.trim()} onClick={() => void share()}>
              {busy ? tr('Sharing…') : tr('Share')}
            </Button>
            <Button kind="secondary" disabled={busy} onClick={() => setSharing(false)}>
              {tr('Cancel')}
            </Button>
          </HStack>
          {error ? <ErrorText text={error} /> : null}
        </VStack>
      ) : (
        <ValueRow label="Share a workspace folder" detail="Its bots read the folder's DESIGN.md, tokens.css and artifacts as a reference.">
          <Button kind="secondary" onClick={() => setSharing(true)}>
            {tr('Share…')}
          </Button>
        </ValueRow>
      )}
      <Sheet open={picking} onClose={() => setPicking(false)} width={460} height={520}>
        <FolderPicker start={store.hello?.home ?? null} onPick={pick} />
      </Sheet>
    </CardSection>
  )
}
