/**
 * A rename opens the name dialog with the current name already in the field, selected so typing
 * replaces it; a new name starts empty (OpenBot 0.73.0's rename field). Pure: the dialog only renders
 * the decision, it never guesses which name to show.
 */
export interface RenameField {
  value: string
  selectAll: boolean
}

export function renameField(current: string | null | undefined): RenameField {
  const value = typeof current === 'string' ? current : ''
  return { value, selectAll: value.length > 0 }
}
