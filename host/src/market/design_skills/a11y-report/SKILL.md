---
name: "Accessibility Report"
description: "Turn an accessibility audit of an artifact into a published report artifact: the host lint's findings plus the audit's, each with severity, location, the WCAG criterion and the exact fix. Use when the user wants the a11y result as something to read, share or work through."
---

# Accessibility Report

An audit in chat scrolls away; a report is a page the user comes back to and works through. This
skill runs the audit, folds in the lint the host already ran, and publishes one self-contained
report artifact. It never edits the audited artifact.

## When to use

- The user asks for an "accessibility report", an "a11y report", or the audit "as a document".
- Before a handoff, an export to code or a public launch, when the findings need owners.
- The findings themselves, without a report: use Design Accessibility Audit.

## Inputs

1. **The artifact.** Its id from the card or `list_artifacts`; if several match, ask which one.
2. **Its HTML.** The file `list_artifacts` gives. Read it, never a remembered version.
3. **The host lint.** A publish answers with `lint.issues`: `error` is a blocker, `warning` at least
   a major. These are the first entries in the report.
4. **The design system**, when the bot follows one, so a fix names the token instead of a color.

## Steps

1. **Audit with the existing skill.** Follow Design Accessibility Audit's steps and criteria:
   keyboard path, focus, names and roles, contrast and target size, forms and errors, images and
   motion, structure and zoom. One finding per line, with the selector or the step where it happens.
2. **Add the host lint.** Every `lint.issues` entry becomes a finding; do not drop a warning because
   the audit didn't mention it. For an artifact published in an earlier turn, the publish answer may
   be gone: read its HTML and check the same rules, and mention that the app's Accessibility Report
   action shows the host's `designLint` list beside this report.
3. **Write the fix, not the rule.** Each finding names the element, what is wrong, and the exact
   replacement: the attribute, the token, the element order. A small code snippet when markup
   changes.
4. **Rank.** `blocker` (unusable with a keyboard or a screen reader), `major` (a WCAG AA failure or
   real friction), `minor` (polish). Blockers first; the summary counts all three.
5. **Publish the report.** One self-contained HTML file: inline CSS, no external assets, light and
   dark through `prefers-color-scheme`, a summary line, then the findings grouped by severity.
   `publish_artifact(path, title: "Accessibility report: <artifact title>")`. Never replace the
   audited artifact with the report.
6. **Say the result.** One short message: the counts, the worst finding, and that the report is on
   its card. Never say the artifact passes; say what was checked and what was found.

## Report shape

```
Header: Accessibility report: <artifact title>
Summary: blockers / major / minor, one-line verdict
Blockers: selector — issue — fix (WCAG criterion)
Major:    selector — issue — fix
Minor:    selector — issue — fix
Checked:  each audit area, marked pass, fail or not tested
Footer:   static review, no browser or screen reader was run
```

## Limits

- Static reading only: no browser, no screen reader, no automated audit tool. The footer says so.
- Cite a WCAG criterion only when sure of it.
- Do not change the artifact, its approval or the design system as part of the report.
