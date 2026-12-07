/**
 * Runs a task over every item with a limit of at once, in order of starting. Used where a batch
 * would otherwise open every connection the host has, or finish only after the slowest one.
 */
export async function mapLimit<T, R>(
  items: readonly T[],
  limit: number,
  task: (item: T, index: number) => Promise<R>,
): Promise<R[]> {
  const results = new Array<R>(items.length)
  const at = Math.max(1, Math.floor(limit))
  let next = 0

  /** One worker takes the next free index until there is nothing left. */
  const worker = async () => {
    for (;;) {
      const index = next++
      if (index >= items.length) return
      results[index] = await task(items[index], index)
    }
  }

  await Promise.all(Array.from({ length: Math.min(at, items.length) }, worker))
  return results
}
