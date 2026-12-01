/** What a kept problem report says in the list: the host's state, never the app's optimism. */
export function reportState(report: { state: string; nextAttemptAt?: number | null }): 'sent' | 'retrying' | 'not sent' | 'sending' {
  if (report.state === 'sent') return 'sent'
  if (report.state === 'failed') return report.nextAttemptAt ? 'retrying' : 'not sent'
  return 'sending'
}
