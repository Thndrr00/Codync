---
name: "Design Handoff"
description: "Turn a design or an approved artifact into an implementation handoff: tokens, components, states, spacing, motion and acceptance checks an engineer can build from without asking questions. Reads the design and the code, writes the handoff, never changes the design."
---

# Design Handoff

## When to use

- A design is approved and someone has to build it, in this repo or another one.
- An existing screen must be matched exactly, and the engineer needs the numbers.
- Not for reviewing the design (use Design Critique) and not for extracting a brand from a
  site (use Brand Extract).

## Inputs

1. **The design.** An artifact (`list_artifacts` gives its current HTML), a screenshot or image
   the user attaches, or an OpenDesign project: `list_design_projects`, then `read_design_file`
   for its `DESIGN.md`, `tokens.css` and the component.
2. **Where it will be built.** The repository and the screen or component it lands in. Read
   the code that exists before writing anything: reuse its tokens and components.
3. **The design system**, already in the profile when the bot has one. A value that isn't in
   the system is called out as new, with a reason.

## Steps

1. List the surfaces to build and the order they ship in.
2. **Tokens.** Every color, type size and weight, spacing step, radius, shadow and duration
   the design uses, with the design system's name for each. Mark anything new.
3. **Components.** Each element, its variants, and its size at the widest and narrowest
   breakpoint. State which existing component it maps to, or that it is new.
4. **States.** For every interactive element: default, hover, focus, active, disabled,
   loading, empty, error, and the longest content it must survive.
5. **Layout rules.** Grid, insets, gaps, max width, and what happens between breakpoints.
6. **Motion.** What animates, what triggers it, its duration and easing, and what it looks
   like when motion is reduced. Say nothing if nothing animates.
7. **Copy.** Every string, including labels, empty states and errors, exactly as written.
8. **Acceptance checks.** Short, testable statements an engineer or reviewer can tick off:
   "Body text is 15px and 1.55 line height at every width", not "looks right".

## Output

One Markdown document with sections in the order above. Publish it as an HTML artifact with
`publish_artifact` when the user wants something to open and share; otherwise write it in the
chat or to the file the user names.

Flag the gaps you had to fill: a missing state, a color that exists nowhere, a breakpoint the
design never showed. Never invent a decision and hide it. Do not change the design itself.
