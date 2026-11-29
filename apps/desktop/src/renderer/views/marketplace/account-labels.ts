/**
 * OpenBot 15340: two isolated accounts with the same email are indistinguishable in the picker.
 * Number every account in list order and say which earlier account a repeated email matches. Pure:
 * only ids/emails are read, never tokens or sign-in values.
 */

export interface AccountEmail {
  email?: string | null
}

export interface AccountLabel {
  label: string
  /** Set only when this account repeats an email already shown. */
  sameEmailAs: number | null
}

export function accountLabels<T extends AccountEmail>(rows: readonly T[], provider: string): AccountLabel[] {
  const first = new Map<string, number>()
  return rows.map((row, index) => {
    const email = row.email?.trim().toLowerCase() ?? ''
    let sameEmailAs: number | null = null
    if (email) {
      const earlier = first.get(email)
      if (earlier === undefined) first.set(email, index + 1)
      else sameEmailAs = earlier
    }
    return { label: `${provider} Account ${index + 1}`, sameEmailAs }
  })
}
