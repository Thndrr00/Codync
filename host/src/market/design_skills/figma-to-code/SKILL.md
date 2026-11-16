---
name: "Figma to Code"
description: "Turn an exported SVG or a Figma export in the workspace into React, Next.js or Vue components: one component per frame, Figma layer names preserved, styles from design tokens only, and a README that maps every frame and lists what the export could not carry. Use when someone asks to migrate a Figma design to code or implement an exported frame."
---

# Figma to Code

The export is the source of truth for structure, names and values. This skill reads what is already
in the workspace and writes a small component set that another engineer can own. It does not call
the Figma API, does not open a plugin, and does not invent content, states or breakpoints the export
does not show.

## When to use

- Someone asks to "turn this Figma into React/Next.js/Vue", "implement this frame", or "migrate the
  Figma file to components".
- A designer handed over a Figma export (an SVG, a folder of per-frame SVGs, or a JSON export) and a
  destination repository or folder.
- Not for an approved Codync artifact: use Export to Code for that. Not for a document an engineer
  reads: use Design Handoff.

## Inputs

1. **The export.** A path in the workspace: one `.svg`, a folder of `.svg` files, or a Figma JSON
   export (`*.json` with `document`/`nodes`) plus its assets. Read every file once before writing.
   A `.fig` file is opaque: ask for an SVG or JSON export instead of guessing its contents.
2. **The framework.** React, Next.js or Vue. If it wasn't named, use React for a component set and
   Next.js only when the destination already uses the App Router.
3. **The destination.** A folder in the workspace, normally `design-exports/<figma-slug>/`. Never
   write into a source folder the user didn't name.
4. **The tokens.** The design system in the profile, or the destination's `tokens.css`, `theme.css`
   or Tailwind config. Read the existing token names first. If the destination has none and the bot
   follows a system, `write_design_tokens` writes `design/tokens.css`; use that instead of copying
   values from the brief. If neither exists, extract the export's values into a new `tokens.css`.

## Steps

1. **Inventory the export.** List the frames (top-level groups in the SVG, top-level nodes in the
   JSON) with their names, sizes and children. Build the map before writing code:
   `frame name → component name → file`, plus a second list for repeated groups and component
   instances. When the export has pages or separate files, one top-level frame is one screen or one
   section, never one whole page made of unrelated frames.
2. **Preserve names.** A Figma layer name is the component's name. Convert it to the language's
   casing only where required (`Button/Primary` → `ButtonPrimary.tsx` or
   `components/Button/Primary.tsx`), and keep the exact original name in the README map and in a
   leading comment. Never rename a frame silently, and never merge two named frames into one
   component. A name the export lost (`Frame 123`, `Group 7`) stays as it is and is listed as a gap.
3. **Write the tokens first.** Collect every fill, stroke, type style, spacing, radius, border and
   shadow in the export. Name each by role (`--color-surface`, `--space-4`, `--radius-card`), not by
   value, deduplicate equal values and map them to the destination's existing tokens when one
   matches. Write one `tokens.css` (or the framework's global stylesheet) with CSS custom
   properties. Every component style references a token: a raw hex, pixel, font name or shadow
   outside that file is a defect.
4. **Map frames to components.** One component per screen or section frame. One reusable component
   per repeated group, card, row or Figma component instance, with typed props for what changes.
   Figma variants become one component with a `variant`/`tone`/`size` prop, not a copy per variant.
   Icons become one component per icon or an SVG file imported as an asset.
5. **Rebuild layout from what the export shows.** Auto-layout gaps, padding, alignment and
   constraints become flex or grid. Absolute positions are acceptable only when the frame is truly
   freeform (a poster, a diagram). Infer a breakpoint only from constraints in the export; do not
   invent responsive behavior beyond that, and list the missing rules under gaps.
6. **Write the components.** Text, links, image sources, lists and numbers are typed props with
   sensible defaults from the frame. Keep real elements (`button`, `a`, `label`, headings in order),
   the export's alt text and `<title>`, focus-visible styles and reduced-motion behavior. No data
   fetching, routing, authentication or global store.
   - **React:** TypeScript function components and an exported props type.
   - **Next.js:** the same components under `components/`, plus one `app/page.tsx` that composes
     them; add `'use client'` only where state or browser APIs need it.
   - **Vue:** single-file components with `<script setup lang="ts">`, typed `defineProps` and scoped
     styles that use the tokens.
7. **Handle assets honestly.** Copy or export images and icons into `assets/`; in the SVG, keep
   `viewBox`, give icons `currentColor` where the design uses one color, and turn `<defs>`
   gradients, masks and clip paths into tokens or local definitions. Never inline base64 images in a
   component. A filter, blend mode or font the export doesn't include is listed, not approximated
   silently.
8. **README with the map and the gaps.** Write `design-exports/<figma-slug>/README.md` with:
   what was exported, how to run it in the destination, the token file it expects, a
   `frame → component → file` table, the exact original Figma names, each component's props, and a
   **Gaps** table: missing assets or fonts, interactions the export can't carry, responsive rules,
   variants not present, states (hover, focus, disabled, empty, error), unknown or lost layer names,
   and content the user must replace.
9. **Check it.** Read every file once for a hardcoded value, an untyped prop, a missing state, a
   broken import or a renamed frame. When the destination already has the toolchain installed, run
   its formatter and type check; report the exact command and result. Never install dependencies or
   scaffold a project silently.

## Output

```
design-exports/<figma-slug>/
  README.md            # frame map, names, props and gaps
  tokens.css
  components/…
  assets/…             # images and icon SVGs
  app/page.tsx         # Next.js only
```

Answer with the folder path, the frame-to-component map and the gaps that need the designer's
input. A component that looks right but drops a name, a state or a token is not finished.

## Limits

- No Figma API, network call, plugin or `.fig` binary parsing: only what the workspace export
  contains.
- No new runtime dependency beyond the framework the user named. No UI kit, CSS-in-JS library or
  icon package unless the destination already has one.
- No pixel-perfect claim where the export lacks the font, effect or asset; say what is missing
  instead of substituting quietly.
- No data fetching, routing, authentication or analytics: those belong to the repository.
- Images stay as the export provides them; a remote URL is recorded in the README rather than
  downloaded.
