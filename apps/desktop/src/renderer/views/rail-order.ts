import type { ServiceState } from '../../shared/models'
import type { Service } from '../../shared/services'

/**
 * The rail's order: the services that open (an address, or one this computer knows) first, so what a
 * person uses is at the top; the rest keep the catalog's order behind them.
 */
export function railServices(
  catalog: readonly Service[],
  services: Record<string, ServiceState | undefined> | null | undefined,
): Service[] {
  if (!services) return [...catalog]
  const opens = (service: Service) => Boolean(services[service.id]?.url ?? services[service.id]?.defaultUrl)
  return [...catalog.filter(opens), ...catalog.filter((service) => !opens(service))]
}