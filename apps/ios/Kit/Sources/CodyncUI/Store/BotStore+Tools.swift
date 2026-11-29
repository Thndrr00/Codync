import CodyncKit
import Foundation

public extension BotStore {
    /// The computer's open catalog; `scan` looks for every program again.
    func toolCatalog(scan: Bool = false) async throws -> ToolCatalog {
        try await ready().toolCatalog(scan: scan)
    }
}
