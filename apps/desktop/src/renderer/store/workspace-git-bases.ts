/** A git panel as far as a pull request form needs it: its branches and origin's. */
export interface PullRequestPanel {
  branch: string
  branches: { name: string; current: boolean }[]
  remoteBranches?: string[]
  defaultBranch?: string | null
}

/** Branches a pull request can target: the default first, then what origin and the folder have. */
export function pullRequestBases(panel: PullRequestPanel): string[] {
  const names = new Set<string>()
  const remote = new Set(panel.remoteBranches ?? [])
  for (const name of panel.remoteBranches ?? []) names.add(name)
  // The current branch is the head; it can never be its own base.
  for (const branch of panel.branches) if (!branch.current) names.add(branch.name)
  if (panel.defaultBranch && panel.defaultBranch !== panel.branch) names.add(panel.defaultBranch)
  names.delete(panel.branch)
  return [...names].sort((a, b) => Number(remote.has(b)) - Number(remote.has(a))).slice(0, 8)
}

/** The base a fresh pull request form starts with: origin's default, never the head. */
export function panelDefault(panel: PullRequestPanel | null): string | null {
  if (!panel) return null
  if (panel.defaultBranch && panel.defaultBranch !== panel.branch) return panel.defaultBranch
  return panel.branches.find((branch) => !branch.current)?.name ?? null
}
