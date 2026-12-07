import { useEffect, useMemo, useState } from 'react'
import { Button, SegmentedChoice } from '../../../components/Controls'
import { HStack, VStack } from '../../../components/Stack'
import { Text } from '../../../components/Text'
import { Field, ErrorText } from '../../marketplace/pieces'
import { useModel } from '../../../lib/observable'
import { useTr } from '../../../lib/use-language'
import type { BotStore } from '../../../store/bot-store'
import { WorkspaceGitStore } from '../../../store/workspace-git-store'
import { panelDefault, pullRequestBases } from '../../../store/workspace-git-bases'
import { ApprovalDialog } from './ApprovalDialog'
import './workspace-tools.css'

const when = (at: number) => new Date(at * 1000).toLocaleString()

/** The bot workspace's git panel: status and diff, then an approved commit, branch, push or PR. */
export function WorkspaceGitPanel({ botId, store }: { botId: string; store: BotStore }) {
  const tr = useTr()
  const model = useModel(useMemo(() => new WorkspaceGitStore(botId, () => store.ready()), [botId, store]))
  const [tab, setTab] = useState<'changes' | 'branches' | 'history'>('changes')
  const [message, setMessage] = useState('')
  const [all, setAll] = useState(true)
  const [chosen, setChosen] = useState<Set<string>>(new Set())
  const [branchName, setBranchName] = useState('')
  const [pr, setPr] = useState(false)
  const [prTitle, setPrTitle] = useState('')
  const [prBody, setPrBody] = useState('')
  const [base, setBase] = useState('')
  useEffect(() => {
    void model.load()
  }, [model])
  useEffect(() => {
    if (!base && panelDefault(model.panel)) {
      setBase(panelDefault(model.panel)!)
    }
  }, [model.panel, base])
  const panel = model.panel
  const diff = model.diff
  const toggle = (path: string) => {
    const next = new Set(chosen)
    if (next.has(path)) next.delete(path)
    else next.add(path)
    setChosen(next)
  }
  if (!panel) return <VStack gap={8} className="workspace-panel">
    <Button kind="secondary" disabled={model.loading} onClick={() => void model.load()}>{tr('Refresh')}</Button>
    {model.loading ? <Text tone="secondary">{tr('Reading git…')}</Text> : null}
    {model.error ? <ErrorText text={model.error} /> : null}
  </VStack>
  if (!panel.available || !panel.repository) return <VStack gap={8} className="workspace-panel">
    <Text tone="secondary">{panel.message ?? tr('This folder is not a git repository.')}</Text>
    <Button kind="secondary" disabled={model.loading} onClick={() => void model.load()}>{tr('Check again')}</Button>
  </VStack>
  return <VStack gap={12} className="workspace-panel">
    <HStack gap={8} wrap>
      <Text weight="semibold">{panel.branch}</Text>
      {panel.remote ? <Text size="caption" tone="secondary" truncate>{panel.repositoryName ?? panel.remote}</Text> : <Text size="caption" tone="tertiary">{tr('No origin remote')}</Text>}
      {panel.ahead !== null && panel.behind !== null ? <Text size="caption" tone="tertiary">{panel.ahead} ahead · {panel.behind} behind</Text> : null}
      <Button kind="secondary" disabled={model.loading} onClick={() => void model.load()}>{tr('Refresh')}</Button>
      <Button kind="secondary" disabled={model.busy || panel.clean} onClick={() => void model.push()}>{tr('Push')}</Button>
      <Button kind="secondary" disabled={model.busy || !panel.remote} onClick={() => setPr(!pr)}>{tr('Pull request')}</Button>
    </HStack>
    <SegmentedChoice selection={tab} options={[{ id: 'changes', label: 'Changes' }, { id: 'branches', label: 'Branches' }, { id: 'history', label: 'History' }]} onChange={setTab} />
    {tab === 'changes' ? <>
      <div className="workspace-git-status">
        {panel.status.map((row) => <label key={row.path} className="workspace-diff-row">
          <input type="checkbox" checked={all || chosen.has(row.path)} disabled={all} onChange={() => toggle(row.path)} />
          <button className="workspace-file-name" onClick={() => void model.showDiff(row.path)}>
            <Text as="span" size="caption" tone="text" truncate>{row.originalPath ? `${row.originalPath} → ${row.path}` : row.path}</Text>
          </button>
          <Text size="caption2" tone="tertiary">{row.status}</Text>
        </label>)}
      </div>
      {panel.clean ? <Text size="caption" tone="tertiary">{tr('Everything is committed.')}</Text> : null}
      <HStack gap={8} wrap>
        <label className="workspace-check"><input type="checkbox" checked={all} onChange={() => setAll(!all)} /> {tr('Stage every change')}</label>
        <Text size="caption" tone="secondary">{panel.lastCommit ? `${panel.lastCommit.short} · ${panel.lastCommit.subject}` : ''}</Text>
      </HStack>
      <Field label={tr('Commit message')} value={message} onChange={setMessage} placeholder={tr('Describe this change')} lines={[2, 5]} />
      <HStack gap={8}>
        <Button disabled={model.busy || !message.trim() || (!all && !chosen.size)} onClick={() => { void model.commit(message, all, all ? [] : [...chosen]); setMessage('') }}>{tr('Commit')}</Button>
        <Button kind="secondary" disabled={!panel.status.length} onClick={() => void model.showDiff(null)}>{tr('Show all changes')}</Button>
      </HStack>
      {diff ? <VStack gap={4}>
        <HStack gap={6}><Text weight="semibold" grow>{diff.path ?? tr('All changes')}{diff.staged ? ` · ${tr('staged')}` : ''}</Text>
          <Text size="caption" tone="tertiary">{diff.truncated ? tr('cut at 1 MiB') : ''}</Text></HStack>
        <pre className="workspace-text workspace-diff-text">{diff.text || tr('No changes here.')}</pre>
      </VStack> : null}
    </> : null}
    {tab === 'branches' ? <>
      <HStack gap={8}>
        <div className="workspace-grow"><Field label={tr('New branch')} value={branchName} onChange={setBranchName} placeholder="feature/name" /></div>
        <Button disabled={model.busy || !branchName.trim()} onClick={() => { const name = branchName.trim(); setBranchName(''); void model.createBranch(name) }}>{tr('Create and switch')}</Button>
      </HStack>
      {panel.branches.map((branch) => <HStack key={branch.name} gap={8} className="workspace-branch-row">
        <Text size="callout" weight={branch.current ? 'semibold' : undefined} grow>{branch.name}{branch.current ? ` · ${tr('current')}` : ''}</Text>
        {!branch.current ? <Button kind="secondary" disabled={model.busy} onClick={() => void model.checkout(branch.name)}>{tr('Switch')}</Button> : null}
      </HStack>)}
    </> : null}
    {tab === 'history' ? <>
      {!model.log?.length ? <Text size="caption" tone="tertiary">{tr('No commits yet.')}</Text> : null}
      {model.log?.map((commit) => <HStack key={commit.hash} gap={8} className="workspace-commit-row">
        <Text size="caption" weight="semibold" className="workspace-hash">{commit.short}</Text>
        <Text size="caption" grow truncate>{commit.subject}</Text>
        <Text size="caption2" tone="tertiary">{commit.author} · {when(commit.at)}</Text>
      </HStack>)}
    </> : null}
    {pr ? <VStack gap={8} className="workspace-pr">
      <Field label={tr('Pull request title')} value={prTitle} onChange={setPrTitle} placeholder={tr('What this branch changes')} />
      <Field label={tr('Description')} value={prBody} onChange={setPrBody} lines={[3, 8]} />
      <HStack gap={6} wrap>
        <Text size="caption" tone="secondary">{tr('Base branch')}</Text>
        {pullRequestBases(panel).map((name) => <Button key={name} kind="secondary" onClick={() => setBase(name)} title={name}>{name === base ? `✓ ${name}` : name}</Button>)}
      </HStack>
      {!panel.githubConfigured ? <Text size="caption" tone="danger">{tr('Connect GitHub in Settings → GitHub on this computer first.')}</Text> : null}
      {model.needsPush ? <Text size="caption" tone="danger">{tr('This branch is not on origin yet: push it first, then open the pull request.')}</Text> : null}
      <HStack gap={8}>
        <Button disabled={model.busy || !prTitle.trim() || !base} onClick={() => { void model.pullRequest(prTitle, prBody, base); setPr(false) }}>{tr('Open pull request')}</Button>
        <Button kind="secondary" onClick={() => setPr(false)}>{tr('Cancel')}</Button>
      </HStack>
    </VStack> : null}
    {model.error ? <ErrorText text={model.error} /> : null}
    {model.notice ? <Text role="status" size="caption" tone="secondary">{model.notice}</Text> : null}
    <ApprovalDialog pending={model.pending} busy={model.busy} onApprove={() => void model.resolve(true)} onCancel={() => model.cancelApproval()} />
  </VStack>
}
