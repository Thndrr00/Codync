import CodyncKit
import Foundation

public extension BotStore {
    /// The services' addresses and last update checks.
    func services() async throws -> ServiceCatalog {
        try await ready().services()
    }

    /// Asks one instance; the answer carries every service again.
    func checkService(_ id: String) async throws -> ServiceCatalog {
        try await ready().checkService(id)
    }
}
