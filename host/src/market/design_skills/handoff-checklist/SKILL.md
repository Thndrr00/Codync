---
name: "Handoff Checklist"
description: "Check an approved artifact before its handoff ships: tokens synced, states covered, accessibility checked, tests written and a pull request open. Use when the user asks whether a handoff is ready, what is left before the PR, or for a handoff checklist."
---

# Handoff Checklist

Five items stand between an approved design and a shipped handoff. This skill reports what is done,
what is missing and the exact next action; it does not tick an item the workspace doesn't prove.

## When to use

- The user asks "is this ready to hand off?", "what's left before the PR?" or for a checklist.
- Right before `open_handoff_pr`, and again after the export or Storybook changes.
- Not a replacement for the accessibility audit's detail (use Design Accessibility Audit) or for
  the handoff document itself (use Design Handoff).

## Inputs

1. **The artifact.** Its id from the card or `list_artifacts`; it must be published.
2. **The bot's workspace.** The components, `tokens.css`, tests and git remote the checklist reads.
3. **The design system.** The one the bot follows, or the design project's `tokens.css`.

## Steps

1. **Ask the host.** Call `handoffChecklist {botId, artifactId}`. It answers
   `{artifactId, ready, items}` with five items in order: `tokens`, `states`, `a11y`, `tests`, `pr`.
   Each item has `label`, `ready` and one sentence of `detail`.
2. **Tokens synced.** The item is ready when the bot follows a design system or project, or its
   workspace has `design/tokens.css` or `tokens.css`. If not, write the tokens with
   `write_design_tokens` and run the check again.
3. **States covered.** The item looks for hover, focus, disabled and reduced motion on the pages
   that have controls. Add the missing states in the components, not only in the checklist.
4. **Accessibility checked.** The item runs the host's lint and fails on errors; warnings are advice
   to read and fix. Use Design Accessibility Audit for the keyboard and screen-reader walk that a
   static lint cannot do.
5. **Tests written.** The item is ready when the workspace has a test file or folder. Add one that
   renders each exported component and checks its content and states; run it and report the command.
6. **Pull request open.** The item is ready when the workspace has a git `origin`. If it isn't, add
   the remote or use `open_handoff_pr`, which writes a patch when there is nowhere to push.
7. **Answer with the gaps.** List every item that isn't ready with its detail, then the one next
   action. Never call a handoff complete while an item is false.

## Output

A short checklist in the chat, one line per item, or the host's answer as a table. When all five are
ready, say so and give the pull request's URL. When one isn't, name it first and stop there.
