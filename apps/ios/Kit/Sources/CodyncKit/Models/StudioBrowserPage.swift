import Foundation

/// A safe, read-only studio navigation page. Requests contain opaque handles, never local paths.
public struct StudioBrowserPage: Decodable, Sendable {
    public struct Item: Decodable, Identifiable, Sendable {
        public var id: String
        public var label: String
        public var detail: String
        public var request: [String: String]
    }
    public var title: String
    public var items: [Item]
    public var content: String?
}

public extension HostClient {
    func studioBrowse(_ request: [String: String]) async throws -> StudioBrowserPage {
        try await call("studioBrowse", request, timeout: 30)
    }
}
