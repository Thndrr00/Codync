import Foundation

public extension HostClient {
    /// The computer's open catalog; the first call looks for every program once, as the desktop
    /// page does, so a fresh host doesn't read as "nothing installed".
    func toolCatalog(scan: Bool = false) async throws -> ToolCatalog {
        let first: ToolCatalog = try await call(scan ? "toolboxScan" : "toolboxList", timeout: 120)
        guard !scan, !first.probed else { return first }
        let scanned: ToolCatalog = try await call("toolboxScan", timeout: 120)
        return scanned
    }
}
