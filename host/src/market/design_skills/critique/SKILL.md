---
name: "Design Critique"
description: "Review a screen or short flow and return ranked, concrete fixes across hierarchy, layout, type, color and contrast, copy, states and accessibility. Works from a screenshot, an HTML artifact or a page the user shares. Never edits files."
---

# Design Critique

## When to use

- The user wants to know what to fix on a screen or a short flow, and in what order.
- Before a review, after a build looks wrong, or when two layouts need a decision.
- Not for a full accessibility audit (use the Design Accessibility Audit skill) or an
  implementation handoff (use the Design Handoff skill). Not for producing a new design.

## Inputs

1. **The screen.** A screenshot or image the user attaches, the HTML of an artifact
   (`list_artifacts` gives the current file), or a page the user describes. If an OpenDesign
   project is connected, read its `DESIGN.md`, `tokens.css` and the component before judging
   the screen against it with `read_design_file`.
2. **The job.** What must a person notice, decide and do on this screen? If it isn't clear,
   ask once, in one message, before reviewing.
3. **The design system**, already in the profile when the bot has one. Otherwise judge against
   the platform the screen lives on.

A still image shows layout, type and color. It does not show focus, keyboard order or
screen-reader output. Mark findings about those as "not tested" instead of guessing.

## Steps

1. Write the job in one sentence, then the order a person does it in.
2. Look at the screen once without notes. Write the first thing you noticed, in the user's
   words: that is usually the hierarchy problem.
3. Check each area, and write only what you can point at:
   - **Hierarchy:** what is loudest, and whether it is the thing that matters.
   - **Layout and spacing:** alignment, grouping, insets, and where the eye falls.
   - **Type:** levels, sizes, line length, line height, and any label that wraps badly.
   - **Color and contrast:** the accent's job, contrast of body text and labels, color used
     for meaning alone.
   - **Copy:** what the screen says about itself, the primary action's verb, what empty and
     error states say.
   - **States:** loading, empty, error, long content, narrow width.
   - **Accessibility:** target size, visible focus, names on controls, headings in order.
4. Rank every finding: **blocker** (the job can't be done or is misread), **serious** (slows
   people down or reads wrong), **minor** (polish). Within a rank, most people affected first.
5. For each finding, give: what is wrong, why it matters for the job, the exact change, and
   where on the screen it is. One sentence each, no essays.

## Output

A short list, blockers first:

```
1. Blocker — <what is wrong>. <why it matters>. Change: <the exact fix> (<where>).
2. Serious — …
3. Minor — …
```

Then one paragraph: the single change that would most improve the screen. Do not edit any
file, and do not publish an artifact, unless the user asks for the fixes to be applied.
