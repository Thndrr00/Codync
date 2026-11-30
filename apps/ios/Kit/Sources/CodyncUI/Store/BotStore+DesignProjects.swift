import CodyncKit
import Foundation

extension BotStore {
    /// The OpenDesign projects this computer's design source lists; no source (or an older host) has none, so the picker is left out.
    public func loadDesignProjects() async -> [DesignProject] {
        guard let client else { return [] }
        return (try? await client.designProjects()) ?? []
    }

    /// The design projects shared with this computer's team (`designProjectsShared`); an older host has none, so the
    /// read-only list stays out.
    public func loadSharedDesignProjects() async -> [SharedDesignProject] {
        guard let client else { return [] }
        return (try? await client.designProjectsShared()) ?? []
    }

    /// The computer's OpenDesign studio as every client can read it (`studioOverview`). Nil when it
    /// can't be reached or the host predates the method.
    public func loadStudioOverview() async -> StudioOverview? {
        guard let client else { return nil }
        do {
            return try await client.studioOverview()
        } catch {
            return nil
        }
    }

    /// The services this computer runs (`servicesOverview`); nil from an older host.
    public func loadServicesOverview() async -> ServicesOverview? {
        guard let client else { return nil }
        do {
            return try await client.servicesOverview()
        } catch {
            return nil
        }
    }
}
