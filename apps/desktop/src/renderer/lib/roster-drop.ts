/**
 * A roster drag that ends on the row it started from (OpenBot 0.81.3, `triage-18703`). A click with
 * a little pointer movement must not reorder the person's agents, so a drag that never passed over
 * another row is not a move, and a drop whose order did not change sends no reorder to the host.
 */
export function roster_drop_target(draggedId: string, underId: string | null | undefined): string | null {
  return underId && underId !== draggedId ? underId : null
}

/** Whether `order` differs from the order the roster had before the drag. */
export function roster_order_changed(order: readonly string[], before: readonly string[]): boolean {
  return order.length !== before.length || order.some((id, index) => id !== before[index])
}
