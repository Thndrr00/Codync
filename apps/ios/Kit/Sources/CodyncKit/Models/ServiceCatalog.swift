import Foundation

/// The computer's own web services, as `servicesStatus` answers them (Android `ServiceEntry`):
/// the address each keeps, the last update check and whether a newer release is out.
public struct ServiceCatalog: Decodable, Sendable, Equatable {
    public struct Service: Sendable, Equatable, Identifiable {
        public let id: String
        public let name: String
        public let url: String?
        /// The address this computer knows for the service when it has none of its own.
        public let defaultUrl: String?
        public let auth: String
        public let autoUpdate: Bool
        public let version: String?
        public let latest: String?
        public let checkedAt: Int64?
        public let error: String?
        public let updateAvailable: Bool
    }

    public let services: [Service]

    private struct Wire: Decodable { let services: [String: Entry] }

    private struct Entry: Decodable {
        let name: String?
        let url: String?
        let defaultUrl: String?
        let auth: String?
        let autoUpdate: Bool?
        let version: String?
        let latest: String?
        let checkedAt: Int64?
        let error: String?
        let updateAvailable: Bool?
    }

    public init(from decoder: Decoder) throws {
        let wire = try Wire(from: decoder)
        services = wire.services.map { id, entry in
            Service(
                id: id,
                name: entry.name ?? id,
                url: entry.url,
                defaultUrl: entry.defaultUrl,
                auth: entry.auth ?? "own",
                autoUpdate: entry.autoUpdate ?? true,
                version: entry.version,
                latest: entry.latest,
                checkedAt: entry.checkedAt,
                error: entry.error,
                updateAvailable: entry.updateAvailable ?? false,
            )
        }.sorted { $0.name.localizedCaseInsensitiveCompare($1.name) == .orderedAscending }
    }
}
