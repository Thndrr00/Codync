---
name: "Refresh a Codebase"
description: "Bring an existing repository in line with its DESIGN.md: inventory the components, map every hardcoded value to a token, refactor in small commits that change no behavior, run the checks after each commit and open a PR with the mapping and evidence. Use when the user asks to refresh, migrate or align a codebase to a design system."
---

# Refresh a Codebase

The repository is the source of truth for behavior; `DESIGN.md` and its tokens are the source of
truth for the look. This skill makes the second match the first: small, reviewable commits that
replace ad-hoc values with the design system, without changing what the product does.

## When to use

- The user names a repository and a `DESIGN.md` (or a workspace `tokens.css`) and asks to align it.
- A design system changed and existing screens have to catch up.
- Not for a single artifact (use Export to Code) and not for a design review (use Design Critique).

## Inputs

1. **The repository.** Path and branch. Read its contribution guide, package scripts and current
   `git status` before touching anything; uncommitted work stays untouched.
2. **The design contract.** `DESIGN.md`, `tokens.css`, the design system's brief, or a plugin's
   `open-design.json` when it names one. Read all of it; a token that isn't there is a token the
   change must not invent.
3. **The scope.** A folder, a screen or "the whole app". When it isn't said, start with the shared
   components and the primary screens, and say what you left out.

## Steps

1. **Inventory.** List the components, screens and styles: their files, their current spacing,
   type, color and radius values, and which values repeat. Record the command you used (a search
   or a file list), so the inventory can be repeated.
2. **Map tokens.** Build a table: observed value → token name → where it appears. Group duplicates
   and flag values with no token. Choose the closest token only when the difference is invisible;
   otherwise add a token to the design contract in the same PR and say why in one line.
3. **Plan the commits.** One commit per component group or per token family, each with a message
   that names the scope (`refactor(ui): use spacing tokens in the settings screen`). No commit
   mixes a token migration with a copy, layout or behavior change. Put a mechanical change (a
   rename, a formatting pass) in its own commit.
4. **Refactor.** Replace hardcoded colors, font stacks, sizes, spacing, radii and shadows with the
   tokens. Reuse an existing component before creating a variant. Delete the styles that become
   dead. Keep every state, label, alt text, focus style and responsive rule as it was.
5. **Check after each commit.** Run the repository's formatter, lint, type check and tests that
   the change can affect. A failing check stops the sequence: fix it in the same commit, never in
   a "later" commit. When a check cannot run, record the command and why in the PR body.
6. **Review the diff yourself.** Read it once for behavior changes, unrelated reformatting,
   duplicated tokens and values that slipped past the mapping. Undo anything that isn't part of
   the stated scope.
7. **Open the PR.** Push the branch and create the PR with `gh pr create` when the remote and the
   user's permission allow it. Otherwise leave the branch ready and give the title and body. Never
   force-push a branch you didn't create.

## PR body

- **What changed**, in two or three sentences, grouped by component area.
- **Token mapping table**: observed value, token, files affected.
- **Behavior**: "No behavior change intended", plus anything a reviewer should look at twice.
- **Checks**: each command run and its result; each check skipped and why.
- **Follow-ups**: values with no token, components left for a later PR, visual checks still needed.

## Limits

- One repository per run; don't touch sibling packages unless they share the components in scope.
- No new dependency, no build-system change, no framework upgrade.
- No copy edits, layout redesigns or animation changes: propose them as follow-ups instead.
- Don't rewrite generated files, vendored code or lockfiles.
- Keep the diff proportional: if the mapping needs more than a few new tokens, stop and ask before
  changing the contract.
