import { test } from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

/**
 * The report, subscription, brand kits and team controls name their action for a screen reader:
 * `hint`/`ariaLabel` on the desktop, `accessibilityHint`/`accessibilityLabel` on Apple, a
 * `clickLabel` on Android. A rename or a refactor that drops one takes the action's description
 * away silently, so each screen keeps the few that carry a non-obvious action.
 */
const read = (path: string) => readFileSync(new URL(`../../../../../${path}`, import.meta.url), 'utf8')

const SCREENS: { file: string; markers: string[] }[] = [
  {
    file: 'apps/desktop/src/renderer/views/settings/ReportProblemSection.tsx',
    markers: [
      'hint="Shows exactly what will be sent before you confirm."',
      'hint="Sends the report you previewed."',
      'hint="Tries to send this report again."',
    ],
  },
  {
    file: 'apps/desktop/src/renderer/views/settings/SubscriptionSection.tsx',
    markers: [
      'hint="Opens the plan page in your browser."',
      'hint="Opens billing in your browser."',
      'hint="Asks Codync to set up or check the cloud computer."',
    ],
  },
  {
    file: 'apps/desktop/src/renderer/views/settings/ExtensionsHealthView.tsx',
    markers: [
      'ariaLabel={`Test ${connector.name}`}',
      'ariaLabel={`Reinstall ${connector.name}`}',
      'ariaLabel={`Rotate ${item.label}`}',
      'hint="Installs the files and permissions shown above."',
    ],
  },
  {
    file: 'apps/desktop/src/renderer/views/team/TeamRoom.tsx',
    markers: ['ariaLabel={`Ask ${node.name} for a summary`}', `title={tr('Pause {name}').replace('{name}', node.name)}`],
  },
  {
    file: 'apps/desktop/src/renderer/views/team/TeamTasks.tsx',
    markers: [`title={tr('Add evidence to {name}').replace('{name}', task.title)}`, 'hint="Adds the card to the board."'],
  },
  {
    file: 'apps/ios/Views/ReportProblemView.swift',
    markers: [
      '.accessibilityHint(L10n.tr("Adds the latest errors, never your messages."))',
      '.accessibilityHint(L10n.tr("Adds the end of the host log, with secrets removed."))',
      '.accessibilityHint(L10n.tr("Shows exactly what will be sent before you confirm."))',
      '.accessibilityHint(L10n.tr("Sends the report you previewed."))',
    ],
  },
  {
    file: 'apps/ios/Kit/Sources/CodyncUI/Computer/SubscriptionView.swift',
    markers: [
      '.accessibilityHint(L10n.tr("Opens the plan page in your browser."))',
      '.accessibilityHint(L10n.tr("Asks Codync to set up or check the cloud computer."))',
    ],
  },
  {
    file: 'apps/ios/Kit/Sources/CodyncUI/Team/TeamView.swift',
    markers: [
      '.accessibilityLabel(L10n.tr("Ask \\(node.name) for a summary"))',
      '.accessibilityLabel(L10n.tr("Pause \\(node.name)"))',
    ],
  },
  {
    file: 'apps/android/app/src/main/kotlin/com/codync/android/ReportProblemSheet.kt',
    markers: [
      'clickLabel = tr("Adds the latest errors, never your messages.")',
      'clickLabel = tr("Sends the report you previewed.")',
    ],
  },
  {
    file: 'apps/android/app/src/main/kotlin/com/codync/android/SubscriptionSheet.kt',
    markers: ['clickLabel = tr("Opens the plan page in your browser.")'],
  },
  {
    file: 'apps/android/app/src/main/kotlin/com/codync/android/TeamView.kt',
    markers: [
      'IconButton(tr("Pause ${node.name}"), "pause.fill"',
      'label = tr("Role of ${actor.name} on ${bot.name}")',
    ],
  },
]

test('the new screens keep an action description on their controls', () => {
  for (const { file, markers } of SCREENS) {
    const text = read(file)
    for (const marker of markers) {
      assert.ok(text.includes(marker), `${file} lost ${JSON.stringify(marker)}`)
    }
  }
})
