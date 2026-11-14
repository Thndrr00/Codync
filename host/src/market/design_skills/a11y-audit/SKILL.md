---
name: "Design Accessibility Audit"
description: "Audit a page, artifact or screen for keyboard path, focus, names and roles, contrast, headings, forms and errors, images, target size and motion. Each finding carries a severity, a WCAG 2.2 success criterion and the evidence behind it. Not a legal conformance statement."
---

# Design Accessibility Audit

## When to use

- Before a release, after a redesign, or when someone reports a barrier.
- Not a statement of legal conformance, and not a design critique: accessibility findings take
  the whole screen, not only the visuals.

## Inputs

1. **The page or artifact.** A page the user shares, the HTML of an artifact (`list_artifacts`
   gives the file), or screenshots. If an OpenDesign project is connected, read its tokens
   with `read_design_file` so contrast is judged on the real palette.
2. **The main task** on the screen, such as "sign up" or "pay an invoice". If it isn't clear,
   ask once, in one message.

Screenshots cannot show keyboard order, focus or screen-reader output; mark those "not tested"
instead of guessing.

## Steps

1. **Keyboard path.** Walk the main task with the keyboard only: every control reachable, no
   trap, a visible focus ring, and Enter or Space doing what the label says. Record the order.
2. **Focus.** On load and after every dialog, menu or step change, focus lands somewhere
   sensible and is never lost. Escape closes what it opened.
3. **Names and roles.** Every control, image and landmark has a name a screen reader says
   aloud. Icon-only buttons have labels. Headings run in order with one `h1`.
4. **Contrast and size.** Body text at 4.5:1 or better, large text at 3:1, interface parts at
   3:1. Touch targets at least 24 by 24 CSS pixels, with room between them.
5. **Forms and errors.** Every input has a visible, programmatic label; errors say what to fix,
   name the field and reach the field; nothing relies on color alone.
6. **Images and motion.** Every meaningful image has alt text, decorative images are empty and
   marked so. Animation can be stopped, and `prefers-reduced-motion` is respected.
7. **Structure.** Reading order matches the visual order, zoom to 200% doesn't clip content,
   and the page doesn't scroll sideways at 320px.

## Output

Findings ranked **blocker** (a task is impossible with assistive technology), **serious**
(hard or confusing), then **minor** (friction). One line each:

```
Blocker — <what happens> — <who it affects> — WCAG 2.2 <criterion> — <evidence, where> — Change: <exact fix>
```

After the list: what you tested on, what you could not test, and the two fixes with the widest
effect. Do not edit files or publish anything unless asked.
