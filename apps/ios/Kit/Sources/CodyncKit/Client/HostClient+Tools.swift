import Foundation

public extension HostClient {
    /// The computer's open catalog; `scan` looks for every program again, which takes longer.
    func toolCatalog(scan: Bool = false) async throws -> ToolCatalog {
        try await call(scan ? "toolboxScan" : "toolboxList", timeout: 120)
    }
}
