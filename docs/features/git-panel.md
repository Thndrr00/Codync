# Git panel

The bot's folder can be a git repository. The panel reads and writes it on the computer; no phone
runs git itself.

## Reading

`gitPanel {botId}` reports whether git is available and whether the folder is a repository, then
the current branch, local branches, status rows (`path`, optional `originalPath`, index and worktree
codes, and a word such as `modified`, `untracked`, `renamed` or `conflict`), the last commit,
`origin`, the GitHub `owner/repo` when the remote is GitHub, whether the computer has a GitHub
connection, and ahead/behind counts. It also returns `remoteBranches` (what `origin` already has) and
`defaultBranch` (origin's `HEAD`, else `main`/`master` when one exists), which are the bases a pull
request can target. `gitDiff {path?, staged?}` returns one bounded patch (1 MiB); `gitLog {limit?}`
returns up to 100 commits.

Git commands run without a shell, in the workspace, with a 30-second deadline and bounded output.
They need the bot's **Shell commands** capability.

## Writing

Every mutation is a reviewed plan:

| Plan | Fields | Executes |
| --- | --- | --- |
| `git.commit` | `message`, `all` or `paths` | `git add -A` or `git add -- <paths>`, then `git commit -m` |
| `git.branch` | `name` | `git checkout -b <name>` |
| `git.checkout` | `name` | `git checkout <name>` |
| `git.push` | none | `git push -u origin <current branch>` |
| `git.pullRequest` | `title`, `body`, `base` | GitHub's pull request API for the current branch |

`prepareComputerAction` validates the message, branch names, paths and remote, and returns a
summary. `resolveComputerAction {approvalId, approve}` executes or cancels it. A branch that changed
between review and execution refuses the push or pull request. The GitHub token stays in the host's
vault; a missing connection is an explicit error, not a fallback.

Pull requests are created through the fine-grained token configured in **Settings → GitHub** on the
computer. The host does not push before opening one; push is a separate approved action, in the
order a person expects. The review says whether the branch is already on `origin` (`pushed`): when it
isn't, the summary says to push it first and approval refuses until `origin/<branch>` exists, so no
request is opened against commits GitHub cannot see.

## Clients

Desktop has the full **Git** tab. iPhone and Android have **Computer → Git** with status, diff,
commit, branch create/switch, push, history and a pull request form whose base list starts at
origin's default branch and only offers branches; the terminal UI has the same status, diff, commit,
branch create (`b`) and switch (`s`), push and pull request, and shows the branches already on
origin plus the default branch. All four use the same approval step.
