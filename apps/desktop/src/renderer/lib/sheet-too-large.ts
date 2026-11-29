/**
 * An oversized spreadsheet is not useful as a preview: offer to open it or download it instead
 * (OpenBot 0.73.0). Pure: only spreadsheet names are offered this choice, and only above the limit.
 */
export const SHEET_LIMIT_BYTES = 10 * 1024 * 1024

const SHEET_EXTENSIONS = /\.(xlsx|xls|xlsm|csv|tsv|ods|numbers)$/i

export function isSheetName(name: string): boolean {
  return SHEET_EXTENSIONS.test(name.trim())
}

export function sheetTooLarge(name: string, size: number): boolean {
  return isSheetName(name) && Number.isFinite(size) && size > SHEET_LIMIT_BYTES
}
