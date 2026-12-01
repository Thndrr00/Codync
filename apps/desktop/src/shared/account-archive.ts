/** `previewAccountImport` and `importAccount` answers (host src/account_archive). */

export interface AccountPreviewItem {
  title: string
  status: 'new' | 'same' | 'conflict' | 'unavailable'
  detail: string
}

export interface AccountPreviewSection {
  section: 'bots' | 'routines' | 'memory' | 'artifacts' | 'settings'
  new: number
  same: number
  conflicts: number
  unavailable: number
  imported: number
  items: AccountPreviewItem[]
}

export interface AccountImportPreview {
  exportedAt: number
  sections: AccountPreviewSection[]
  notice: string
}

export interface AccountImportReport {
  sections: { section: AccountPreviewSection['section']; imported: number; skipped: number }[]
  failed: { section: AccountPreviewSection['section']; title: string; error: string }[]
}
