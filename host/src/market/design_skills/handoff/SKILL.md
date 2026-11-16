---
name: "Design Handoff"
description: "Turn a design or an approved artifact into an implementation handoff: tokens, components, states, spacing, motion and acceptance checks an engineer can build from without asking questions. Reads the design and the code, writes the handoff as an artifact, never changes the design."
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
2. **The bot's own tokens**, when it follows a design system: `write_design_tokens` writes that
   system's `tokens.css` (the same CSS the app's tokens view returns from `designTokens`) and
   answers with its path; when the workspace already has it, read that file instead. Every token
   you name in the handoff must be one of its names, not a value you invented.
3. **Where it will be built.** The repository and the screen or component it lands in. Read
   the code that exists before writing anything: reuse its tokens and components.
4. **The design system**, already in the profile when the bot has one. A value that isn't in
   the system is called out as new, with a reason.

## Steps

1. List the surfaces to build and the order they ship in.
2. **Tokens.** Every color, type size and weight, spacing step, radius, shadow and duration
   the design uses, with the design system's name for each (`--color-accent`, `--space-inset`,
   `--radius-md`), never a bare hex or number. Mark anything new.
3. **Components.** Each element, its variants, and its measurements at the widest and narrowest
   breakpoint: padding, gap, radius, border, type size and line height. Read the design's own
   CSS (`read_design_file` for a project, the artifact's HTML for a page) instead of guessing.
   State which existing component it maps to, or that it is new.
4. **States.** For every interactive element: default, hover, focus, active, disabled,
   loading, empty, error, and the longest content it must survive, with the token each state
   changes.
5. **Layout rules.** Grid, insets, gaps, max width, and what happens between breakpoints.
6. **Motion.** What animates, what triggers it, its duration and easing, and what it looks
   like when motion is reduced. Say nothing if nothing animates.
7. **Copy.** Every string, including labels, empty states and errors, exactly as written.
8. **Acceptance checks.** Short, testable statements an engineer or reviewer can tick off:
   "Body text is 15px and 1.55 line height at every width", not "looks right".

## Output

One Markdown document with sections in the order above, then **publish it as an artifact** when
the user wants something to open and share: `publish_artifact` with a title like "<Design>
handoff". The artifact is the deliverable, and it must be complete on its own:

- a token table: name, value and where it is used;
- one table per component: variants, measurements per breakpoint, states, and the token names
  each value comes from;
- the layout rules and motion notes;
- the copy;
- the acceptance checks.

Write it as self-contained HTML (inline CSS, no external requests) that uses the design
system's own tokens, so the handoff looks like what it describes. When there is no artifact to
publish, write the document in the chat or to the file the user names.

Flag the gaps you had to fill: a missing state, a color that exists nowhere, a breakpoint the
design never showed. Never invent a decision and hide it. Do not change the design itself.
