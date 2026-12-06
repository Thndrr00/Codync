import { SERVICES } from '../../../shared/services.ts'
import type { ServiceState } from '../../../shared/models'

/** A service's row in Settings, and how far down the page it goes. */
export interface ServiceRow {
  id: string
  title: string
  placeholder: string
  releases: string
  /** 0: a newer release; 1: a failed check; 2: an address; 3: nothing yet. */
  weight: number
}

/** Lower is more urgent: a newer release, then a failed check, then a configured service. */
export function serviceWeight(live: ServiceState | undefined): number {
  if (live?.updateAvailable) return 0
  if (live?.error) return 1
  if (live?.url) return 2
  return 3
}

/** Whether the address in use is only the one this computer knows, not one the person typed. */
export function isDefaultAddress(live: ServiceState | undefined): boolean {
  return Boolean(live?.url && live.defaultUrl && live.url === live.defaultUrl)
}

/**
 * The rows the page shows, most urgent first, narrowed by `query`. A search matches the name, the
 * id, either address, the check's error and the placeholder shown in the field.
 */
export function serviceRows(
  services: Record<string, ServiceState | undefined>,
  query: string,
): ServiceRow[] {
  const needle = query.trim().toLowerCase()
  return SERVICES.filter((service) => {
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
