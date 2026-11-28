import { best_account } from '../../lib/best-account'
import { usagePercent } from '../../lib/usage-dots'
import { usedText } from '../../lib/usage-presentation'
import { useTr } from '../../lib/use-language'
import './usage.css'

/** One signed-in account of a provider, as far as the rail's ring is concerned. */
export interface UsageRingAccount {
  id: string
  name: string
  percent: number
}

/**
 * The one ring a provider gets when the rail is short on room. A provider with several accounts
 * shows the one with the most limit left, not the one closest to running out.
 */
export function UsageRing({ accounts, tint = 'var(--accent)', size = 16 }: {
  accounts: readonly UsageRingAccount[]
  tint?: string
  size?: number
}) {
  const tr = useTr()
  const account = best_account(accounts)
  if (!account) return null
  const used = usagePercent(account.percent)
  const radius = (size - 3) / 2
  const circumference = 2 * Math.PI * radius
  return (
    <span className="usage-ring" role="img" aria-label={`${account.name} · ${usedText(used, tr)}`}>
      <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`} aria-hidden="true">
        <circle className="usage-ring-track" cx={size / 2} cy={size / 2} r={radius} fill="none" strokeWidth={2} />
        <circle
          className="usage-ring-value"
          cx={size / 2}
          cy={size / 2}
          r={radius}
          fill="none"
          stroke={tint}
          strokeWidth={2}
          strokeLinecap="round"
          strokeDasharray={circumference}
          strokeDashoffset={circumference * (1 - used / 100)}
          transform={`rotate(-90 ${size / 2} ${size / 2})`}
        />
      </svg>
    </span>
  )
}
