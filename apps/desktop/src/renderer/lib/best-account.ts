/**
 * An account's used share of its plan. What is left is `100 - percent`, so the smallest used share
 * is the one with the most limit left.
 */
export interface UsageAccount {
  percent: number
}

/**
 * The account to show when a provider has several accounts but the rail has room for only one ring.
 * Choose the one with the most limit left, not the one closest to running out; a full account must
 * not stand in for the ones still usable. Ties keep the first account, and no account has no ring.
 */
export function best_account<T extends UsageAccount>(accounts: readonly T[]): T | null {
  let best: T | null = null
  for (const account of accounts) {
    if (!Number.isFinite(account.percent)) continue
    if (!best || account.percent < best.percent) best = account
  }
  return best
}

/**
 * One account per provider, for a rail that has room for only one of a provider's accounts. The
 * chosen one is the account with the most limit left (OpenBot 0.81.1); provider order is kept.
 */
export function best_accounts_by_provider<T extends { key: string; percent: number }>(accounts: readonly T[]): T[] {
  const groups = new Map<string, T[]>()
  for (const account of accounts) {
    const group = groups.get(account.key) ?? []
    group.push(account)
    groups.set(account.key, group)
  }
  return [...groups.values()].flatMap((group) => {
    const chosen = best_account(group)
    return chosen ? [chosen] : []
  })
}
