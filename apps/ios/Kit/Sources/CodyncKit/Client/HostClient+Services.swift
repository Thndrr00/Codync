import Foundation

public extension HostClient {
    /// The services' addresses and last update checks.
    func services() async throws -> ServiceCatalog {
        try await call("servicesStatus", timeout: 30)
    }

    /// Asks one instance; the answer carries every service again.
    func checkService(_ id: String) async throws -> ServiceCatalog {
        try await call("serviceCheck", ["service": id], timeout: 60)
    }
}
