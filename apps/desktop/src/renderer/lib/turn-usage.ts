import type { Entry, EntryData, TurnUsage } from '@shared/models'

/** What the agent reported its turn used, from the turn's final reply. */
export function turnUsage(entries: Entry[]): TurnUsage | undefined {
  for (let i = entries.length - 1; i >= 0; i--) {
    const entry = entries[i]
    if (entry.kind === 'agent' && entry.data.final && entry.data.usage) return entry.data.usage
  }
  return undefined
}

/** "12,340 tokens · $0.03": the counts the agent reported, a cost only when it sent one. */
export function usageLine(usage: TurnUsage | undefined, tr: (text: string) => string): string | undefined {
  if (!usage) return undefined
  const tokens = usage.totalTokens ?? sum(usage)
  const cost = typeof usage.costUsd === 'number' && usage.costUsd > 0 ? usage.costUsd : undefined
  if (!tokens && cost === undefined) return undefined
  const parts: string[] = []
  if (tokens) parts.push(tr('{n} tokens').replace('{n}', new Intl.NumberFormat().format(tokens)))
  if (cost !== undefined) parts.push(`$${cost.toFixed(2)}`)
  return parts.join(' · ')
}

function sum(usage: EntryData['usage']): number {
  if (!usage) return 0
  return (usage.inputTokens ?? 0) + (usage.outputTokens ?? 0) + (usage.cachedWriteTokens ?? 0) + (usage.cachedReadTokens ?? 0)
}
