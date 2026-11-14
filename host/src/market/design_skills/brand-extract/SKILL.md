---
name: "Brand Extract"
description: "Read a brand from a site, screenshots or a DESIGN.md and write it down: palette with hex values, type roles, spacing, radius and shadow scales, voice, and the one signature element. Produces tokens and rules another bot can follow."
---

# Brand Extract

## When to use

- A user wants their existing brand usable by bots: a design system, tokens, or an OpenDesign
  project.
- Before making anything for a brand, when the design system in the profile is not theirs.
- Not for inventing a new identity (say so and ask for a direction instead) and not for
  reviewing a screen (use Design Critique).

## Inputs

1. **The source.** A site address, screenshots, a deck, or files. If an OpenDesign project is
   already connected, read it first with `list_design_projects` and `read_design_file`; this
   skill fills what it lacks instead of starting over.
2. **What is in scope.** One product, a whole company, or one campaign. Ask once if the answer
   changes the palette.
3. **Permission.** Only extract from what the user owns or pointed at.

## Steps

1. **Palette.** Write every recurring color as hex, with the job it does: background, surface,
   text, secondary text, border, accent, on-accent, and any status colors. Drop one-off colors
   unless they carry meaning. Name each one the way the source names it, or by job.
2. **Type.** For headings and body, separately: the family or closest safe fallback, the sizes
   that actually repeat, weight, line height, letter spacing and the measure. Note where the
   brand uses a serif or a display face and where it must not.
3. **Space and shape.** The spacing base and the steps in use, radii, border rules, and the
   shadow scale. Say whether surfaces are filled or outlined; never both.
4. **Voice.** From the source's own copy: the person it speaks as, the words it repeats, what
   it never says. Use three real examples.
5. **Signature.** The one element that makes the brand recognizable, described so it can be
   reproduced: a rule, a crop, a number style, a color pairing.
6. **Gaps.** List what the source never showed, such as focus states, dark mode or charts.
   Propose a value for each and mark it as new, not extracted.

## Output

`tokens.css`-shaped custom properties for colors, type, space, radius and shadow, then short
rules for layout, voice and motion. Publish it as an artifact with `publish_artifact` when the
user wants to keep or share it; otherwise write it where they ask.

Every value must come from the source or be marked new. Never present a guess as the brand.
