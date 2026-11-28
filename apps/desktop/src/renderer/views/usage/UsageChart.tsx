import { useState } from 'react'
import { Text } from '../../components/Text'
import { usage_hover_day } from '../../lib/usage-hover-day'
import { usagePercent } from '../../lib/usage-dots'
import { usedText } from '../../lib/usage-presentation'
import { useTr } from '../../lib/use-language'
import { UsageRing, type UsageRingAccount } from './UsageRing'
import './usage.css'

/** One day's plan usage, as a share of its limit. */
export interface UsageDay {
  label: string
  percent: number
}

/**
 * The desktop's daily Usage chart. The tooltip names the day under the pointer, not the day where
 * the pointer entered, and arrow keys walk the days once the chart has focus.
 */
export function UsageChart({ days, accounts = [], tint = 'var(--accent)', barWidth = 14 }: {
  days: readonly UsageDay[]
  accounts?: readonly UsageRingAccount[]
  tint?: string
  barWidth?: number
}) {
  const tr = useTr()
  const [active, setActive] = useState<number | null>(null)
  const day = active === null ? null : days[active] ?? null
  return (
    <div className="usage-chart">
      {accounts.length ? (
        <div className="usage-chart-head">
          <UsageRing accounts={accounts} tint={tint} />
          <Text size="caption" tone="secondary">{tr('Usage')}</Text>
        </div>
      ) : null}
      <div
        className="usage-chart-bars"
        tabIndex={0}
        role="img"
        aria-label={tr('Daily usage')}
        aria-keyshortcuts="ArrowLeft ArrowRight"
        onPointerMove={(event) => {
          const left = event.currentTarget.getBoundingClientRect().left
          // Recomputed on every move: the tooltip follows the pointer across the days.
          setActive(usage_hover_day(event.clientX - left, days, 0, barWidth))
        }}
        onPointerLeave={() => setActive(null)}
        onFocus={() => setActive((value) => value ?? (days.length ? 0 : null))}
        onBlur={() => setActive(null)}
        onKeyDown={(event) => {
          if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return
          event.preventDefault()
          if (!days.length) return
          const step = event.key === 'ArrowRight' ? 1 : -1
          setActive((value) => Math.min(days.length - 1, Math.max(0, (value ?? 0) + step)))
        }}
      >
        {days.map((entry, index) => (
          <span
            key={`${entry.label}-${index}`}
            className="usage-chart-bar"
            data-active={active === index}
            style={{ width: Math.max(1, barWidth - 2), height: `${Math.max(2, Math.min(100, usagePercent(entry.percent)))}%` }}
          />
        ))}
      </div>
      <div className="usage-chart-tooltip" role="status" aria-live="polite">
        {day ? <Text size="caption" tone="secondary">{day.label} · {usedText(day.percent, tr)}</Text> : null}
      </div>
    </div>
  )
}
