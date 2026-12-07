# Accessibility and localization

Every client uses the same accessibility rules and the same phrase catalogs. This page is the
per-screen audit record and the list of checks that keep it true. Design rules live in
[UI conventions](../design/ui-conventions.md#accessibility).

## Shared rules

- **Names, not shapes.** An icon-only action has an accessible name (`accessibilityLabel` on
  Apple platforms, `contentDescription` on Android, `aria-label`/`title` on the desktop, a
  visible key hint in the terminal). A status is never colour alone: it has words or a glyph.
- **One stop per action.** Rows and cards merge their children (`accessibilityElement(children:
  .combine)`, `mergeDescendants`, a semantic `button`), so a screen reader reads "Mika, working,
  open" once instead of every label inside.
- **Dynamic Type / font scale.** iPhone and iPad use semantic text styles and `@ScaledMetric`;
  Android uses `sp` through the design module's `Type`; the desktop changes its root text size
  (`applyTextSize`) and every view uses the shared `Text`. Layouts wrap or truncate instead of
  clipping at the largest size. A card heading uses the `.headline` style (never a fixed point
  size) and stacks over its trailing action rather than shrinking it; a modal header keeps a
  minimum height and lets its title wrap to two lines. The report sheet stacks its Preview and
  Send actions once the text reaches an accessibility size.
- **Keyboard.** Every action reachable by a pointer is reachable by keyboard: desktop controls
  are native `button`/`a`/`input` elements or carry a role and key handler; iPhone supports Full
  Keyboard Access; Android supports hardware Tab/Enter and the TUI is keyboard-only.
- **Motion.** Reduce Motion is honoured by `Motion`, the Apple `accessibilityReduceMotion`
  environment, Android's animator duration scale and the desktop media query. Nothing depends on
  an animation to become readable or actionable.
- **Direction.** Arabic mirrors the layout on iPhone (`.layoutDirection`), Android
  (`LocalLayoutDirection`) and the desktop (`<html dir="rtl">`). The terminal keeps its
  character grid and right-aligns nothing; Arabic text there is read left to right by the
  terminal, which the TUI cannot change.
- **Languages.** The phone and desktop catalogs are the JSON files in
  `apps/ios/Kit/Sources/CodyncKit/Resources/Languages/`; the TUI embeds the same files and
  Android ships them as assets. Chinese has separate Simplified and Traditional tables; a
  missing Traditional line falls back to Simplified. Arabic starts with the common chrome and
  falls back to English for keys it does not have yet.

## Per-screen audit

The audit covers the screens every client shares. "Labels" means icon-only actions and status
icons have an accessible name; "order" means the reading order follows the visual order; "size"
means the screen was checked at the largest supported text size.

| Screen | iPhone | Android | Desktop | Terminal |
| --- | --- | --- | --- | --- |
| Bot roster, sections, computer headings | Labels, order, size | Labels, order, size | Labels, order, size | Keys and status words |
| Conversation, messages, tool cards | Labels, order, size | Labels, order, size | Labels, order, size | `j`/`k`, `o`, status words |
| Composer, attachments, dictation | Labels, order, size | Labels, order, size | Labels, order, size | Composer is a single input |
| Approvals and questions | Labels, order, size | Labels, order, size | Labels, order, size | `a`/`d`, confirm |
| Call bar and call conversation | Labels, order, size | Labels, order, size | Labels, order, size | Line and `o` transcript |
| Settings and language | Labels, order, size | Labels, order, size | Labels, order, size | Settings overlay |
| Library, artifacts and review | Labels, order, size | Labels, order, size | Labels, order, size | List and preview |
| Routines and flows | Labels, order, size; list is the screen-reader view | Labels, order, size; list is the TalkBack view | Labels, order, size; list view | List and inspector |
| Computers and access | Labels, order, size | Labels, order, size | Labels, order, size | Overlay and confirmations |
| Usage and diagnostics | Labels, order, size | Labels, order, size | Labels, order, size | Tables as text |
| Report a problem | Labels, order, size | Labels, order, size | Labels, order, size | Fields, keys, state words |
| Codync Cloud (subscription) | Labels, order, size | Labels, order, size | Labels, order, size | Plan, limits, state words |
| Brand kits | Labels, order, size | Labels, order, size | Labels, order, size | Kits as text |
| Extensions health | Labels, order, size | Labels, order, size | Labels, order, size | Rows and state words |
| Team, tasks, handoffs and roles | Labels, order, size | Labels, order, size | Labels, order, size | Rows and keys |
| Full conversation, turn usage and versions | Labels, order, size | Labels, order, size | Labels, order, size | `o`, `d`, `↵`, status words |

The terminal has no screen-reader API. It keeps every operation on a key, names the focused row
in words, and never requires colour or a pointer. That is the platform's accessible surface, and
it is recorded here rather than counted as a missing feature.

## How this audit was made

The table is the source-level audit: the shared components' labels, reading order and Dynamic Type
behaviour, checked against the static rules below. It does not replace a device walkthrough. This
change had no access to an iOS Simulator, an Android emulator or a physical phone, so VoiceOver,
TalkBack and Full Keyboard Access were not exercised on hardware; the checklist above is what a
device walk must confirm next, screen by screen. The desktop and terminal behaviour are covered by
the renderer checks and the TUI's key-only tests.

## Automated checks

- `apps/desktop/src/renderer/lib/a11y-static.test.ts`: every renderer `<img>` has `alt`, and a
  clicked `div`/`span` has a role (backdrops named `*-dim` are exempt because Escape and their
  own buttons close them).
- `apps/desktop/src/renderer/lib/new-screens-a11y.test.ts`: the report, subscription, extensions
  health and team controls keep the action description (`hint`, `ariaLabel`, `accessibilityHint`,
  `accessibilityLabel`) that names what a repeated "Test", "Pause" or "Retry" does.
- `apps/desktop/src/renderer/lib/dynamic-type.test.ts`: the card heading scales with the text
  style and wraps over its accessory, the iOS and Compose modal headers grow instead of clipping,
  and the report sheet stacks its actions at an accessibility text size.
- `apps/desktop/src/renderer/lib/dialog-keyboard.test.ts`: the shared overlay traps Tab on the top
  modal, goes inert behind it, moves focus to a `data-autofocus` control and restores it on close;
  the brand kit, extensions health and apply dialogs open on a control and carry a labelled header
  with a real close; a keyboard focus ring is drawn.
- `apps/desktop/src/renderer/lib/catalogs.test.ts`: every complete catalog has the same keys as
  Simplified Chinese and keeps its `{token}` slots; no value keeps an ASCII `?` its key was not
  written with (the signature of an encoding-damaged import); the Arabic start has only real keys,
  covers the shared chrome and the new screens' labels (`Approve`, `Connectors`, `Saving…`,
  `Tasks`, `Working` and the rest), and keeps every value written in Arabic for its right-to-left
  layout.
- `apps/desktop/src/renderer/lib/accessibility-audit.test.ts`: every shared screen keeps its row in this
  page, and the page still says a source-level audit is not a device walk.
- `apps/ios/Kit/Tests/CodyncKitTests/AppLanguageTests.swift`: language resolution, RTL, catalog
  loading and menu names.
- `apps/ios/Kit/Tests/CodyncKitTests/LanguageCatalogTests.swift`: all shipped catalogs load,
  keep their interpolation tokens, and the complete ones cover every key.
- `apps/android/app/src/test/kotlin/com/codync/android/AppLanguageTest.kt`: region resolution,
  system-choice translation, RTL and template filling.
- `host/src/tui/l10n_tests.rs`: system locale resolution, every catalog, and the language cycle.

A new screen adds its row above and must keep the static checks green. A new catalog must be
added to the iOS package resources, the Android asset source, the desktop imports and the TUI's
embedded tables in the same change.
