/** Host-owned memory tools, shared by every client. Forms carry strings; the host validates them. */
export interface MemoryChoice { id: string; label: string }
export interface MemoryField { key: string; label: string; value: string; multiline: boolean; options: MemoryChoice[] }
export interface MemoryAction { id: string; label: string; args: Record<string, string>; fields: MemoryField[]; confirmation: string }
export interface MemoryNode { id: string; title: string; detail: string; text: string; links: MemoryChoice[]; actions: MemoryAction[] }
export interface MemorySection { id: string; title: string; detail: string; items: MemoryNode[]; actions: MemoryAction[] }
export interface MemoryWorkbench { sections: MemorySection[] }

export function memoryArguments(action: MemoryAction): Record<string, string> {
  return { ...action.args, ...Object.fromEntries(action.fields.map((field) => [field.key, field.value])) }
}
