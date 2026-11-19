---
name: "Design Storybook"
description: "Turn the components a handoff exported into a static Storybook in the bot's workspace: one page per component in design-handoff/, an index, and the states worth showing. Use when the user asks for a Storybook, a component catalog or a page per component."
---

# Design Storybook

A handoff leaves components; a Storybook makes them reviewable. This skill builds static pages,
not a second design system: it reads what `design-handoff/` already holds and never redesigns it.

## When to use

- The user asks for a Storybook, a component gallery, a catalog or "a page per component".
- A handoff or an export landed in the workspace and someone has to review it before a pull request.
- Not for exporting the design as code (use Export to Code) and not for the implementation handoff
  document (use Design Handoff).

## Inputs

1. **The bot's workspace.** The components live in `design-handoff/`, one file per component: an
   HTML page is framed live; a React, Vue or Svelte source is shown as code.
2. **The design system.** The one in the bot's profile, or the project's `DESIGN.md` and
   `tokens.css`. The Storybook's chrome uses the same tokens as the components.
3. **The states worth showing** for each component: default, hover, focus, disabled, loading,
   empty and error, plus the longest content it must survive. If a state is missing, say so; do
   not invent it in the page.

## Steps

1. **Check the handoff.** List `design-handoff/` and read every component. If the folder is empty
   or holds only documents, say what is missing and stop.
2. **Build the pages.** Call the host's `storybook {botId}`. It writes `storybook/index.html` and
   one `storybook/<component>.html` per file, and answers with the folder and component list. Use
   that folder; never hand-build a second copy beside it.
3. **Fill the gaps the host can't see.** For a source component that needs props, add the props the
   artifact shows as defaults; for an HTML page, keep it exactly as exported. A Storybook page that
   shows a different design is worse than no page.
4. **Check it.** Open the index and each page in the app's viewer or a browser. Every link works,
   every frame loads, and the code pages are readable at 320px and at a wide window.
5. **Report.** Give the `storybook/` path, the component list, and the states that are still
   missing. If a component has no page because its file type isn't supported, name it.

## Output

```
storybook/
  index.html
  <component>.html
```

The Storybook is static HTML with inline CSS: no server, no package install and no network request.
Keep it inside the bot's workspace so the next handoff can update it.
