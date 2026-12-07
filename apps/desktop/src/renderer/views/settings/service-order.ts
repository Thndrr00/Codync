import type { ServiceState } from '../../../shared/models'
import type { Service } from '../../../shared/services'

/** A service's row in Settings, and how far down the page it goes. */
export interface ServiceRow extends Service {
  /** 0: a newer release; 1: a failed check; 2: an address; 3: nothing yet. */
  weight: number
}

/** Lower is more urgent: a newer release, then a failed check, then a configured service. */
export function serviceWeight(live: ServiceState | undefined): number {
  if (live?.updateAvailable) return 0
  if (live?.error) return 1
  // Not checked in a week is nearly as worth a hand as a check that failed.
  if (live?.url && (!live.checkedAt || Date.now() - live.checkedAt > STALE_AFTER)) return 2
  if (live?.url) return 3
  return 4
}

/** Whether the address in use is only the one this computer knows, not one the person typed. */
export function isDefaultAddress(live: ServiceState | undefined): boolean {
  return Boolean(live?.url && live.defaultUrl && live.url === live.defaultUrl)
}

/** A week without a check: long enough that "up to date" may no longer be true. */
export const STALE_AFTER = 7 * 24 * 60 * 60 * 1000

/** Whether a configured service hasn't been checked in a week, or never was. */
export function isStale(live: ServiceState | undefined, now: number = Date.now()): boolean {
  if (!live?.url || live.error) return false
  return !live.checkedAt || now - live.checkedAt > STALE_AFTER
}

/**
 * The rows the page shows, most urgent first, narrowed by `query`. A search matches the name, the
 * id, either address, the check's error and the placeholder shown in the field.
 */
export function serviceRows(
  catalog: readonly Service[],
  services: Record<string, ServiceState | undefined>,
  query: string,
): ServiceRow[] {
  const needle = query.trim().toLowerCase()
  return catalog
    .filter((service) => {
      if (needle === '') return true
      const live = services[service.id]
      return [service.title, service.id, live?.url, live?.defaultUrl, live?.error, service.placeholder]
        .filter((text): text is string => Boolean(text))
        .some((text) => text.toLowerCase().includes(needle))
    })
    .map((service) => ({ ...service, weight: serviceWeight(services[service.id]) }))
    // sort is stable, so the catalog's own order survives within one weight.
    .sort((a, b) => a.weight - b.weight)
}
