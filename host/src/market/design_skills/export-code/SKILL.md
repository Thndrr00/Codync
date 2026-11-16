---
name: "Export to Code"
description: "Turn an approved artifact into React, Next.js or Vue components in the bot's workspace: one component per section, typed props for content, design-system tokens instead of hardcoded CSS, and a short README. Use when the user asks for the design as code, not for a handoff document."
---

# Export to Code

The artifact is the source of truth: same sections, same copy, same numbers, same states. This
skill turns what the user already approved into a small, readable component set in the bot's
workspace. It never redesigns the artifact and never invents a feature the artifact doesn't show.

## When to use

- The user asks for the design "as React", "as Next.js", "as Vue", "as components" or "as code".
- An artifact was approved and its code has to land in a repository or a starting folder.
- Not for a document an engineer reads: use Design Handoff for that.

## Inputs

1. **The artifact.** Its id from the card or `list_artifacts`; read its current HTML and manifest.
   If several match, ask which one.
2. **The framework.** React, Next.js or Vue. If the user didn't say, use React for a plain
   component set and Next.js only when the repository already uses the App Router.
3. **The destination.** A folder in the workspace, normally
   `design-exports/<artifact-slug>/`. Never write into a source folder the user didn't name.
4. **The design system.** The one in the profile, or the artifact's own `DESIGN.md` and
   `tokens.css` when it came from an OpenDesign project. Read the token names before writing CSS.
   If the workspace has no tokens yet and the bot follows a system, `write_design_tokens` writes
   them under `design/tokens.css`; use that file instead of copying values from the brief.

## Steps

1. **Read before writing.** List the artifact's sections and, for each, its content, states
   (hover, focus, disabled, empty, error) and its responsive behavior. Read the existing code in
   the destination when there is any; reuse its folder names, formatter and component style.
2. **Write the tokens first.** Put the artifact's tokens in one `tokens.css` (or the framework's
   usual global stylesheet) as CSS custom properties. Every color, size, space, radius and shadow
   the components use must come from a token. If the design system already supplies the token,
   reference it; don't duplicate its value.
3. **Split by section, not by tag.** One component per section the artifact shows, plus one small
   component per repeated item (a card, a row, a step). Name files after the component
   (`Hero.tsx`, `PricingCard.tsx`, `Hero.vue`); use the project's existing naming when it has one.
4. **Props carry content.** Text, links, image sources, lists and numbers are typed props with
   sensible defaults taken from the artifact. Layout stays inside the component; a parent composes
   it. Don't read from a global store, fetch data or invent an API.
5. **No inline styles except tokens.** Style through a stylesheet, CSS modules, Tailwind classes
   that map to the tokens, or a `style` object whose values are `var(--token)` references. A raw
   hex, pixel value or font name outside the tokens file is a defect: replace it or add a token.
6. **Preserve behavior and accessibility.** Keep real elements (`button`, `a`, `label`, headings in
   order), the artifact's alt text, focus-visible styles and reduced-motion behavior. A component
   that only looks right is not finished.
7. **Framework shape.**
   - **React:** TypeScript function components with an exported props type. No class components.
   - **Next.js:** the same components under `components/`, plus one `app/page.tsx` that composes
     them. Add `'use client'` only to a component that needs state or browser APIs.
   - **Vue:** single-file components with `<script setup lang="ts">`, `defineProps` with types and
     scoped styles that use the tokens.
8. **README.** Write `README.md` in the export folder with: what it exports, how to run it in the
   destination project, the token file it expects, a table of each component and its props, and
   what is still static (images, links, copy the user must replace).
9. **Check it.** Read every file once for a missed hardcoded value, an untyped prop, a missing
   state or a broken import. When the destination has the toolchain already installed, run its
   formatter and type check; report the exact command and its result. Never install dependencies
   or scaffold a project silently.

## Output

```
design-exports/<artifact-slug>/
  README.md
  tokens.css
  components/…
  app/page.tsx        # Next.js only
```

Answer with the folder path, the component list and any token you had to add. Keep the artifact
as it is: this skill copies it into code, it doesn't revise it.

## Limits

- No new runtime dependency beyond the framework the user named. No UI kit, CSS-in-JS library or
  icon package unless the destination already has one.
- No data fetching, routing, authentication or analytics: those belong to the repository.
- Images stay as the artifact has them; a remote URL or data URL is kept and noted in the README
  rather than downloaded.
- If the artifact is a deck, export the slide shell and one component per slide layout, not one
  component per individual slide.
