import CodyncKit
import Foundation

extension BotStore {
    /// The brand kits this computer keeps (`brandKits`); an older host has none, so the read-only
    /// list stays out.
    public func loadBrandKits() async -> [BrandKit] {
        guard let client else { return [] }
        return (try? await client.brandKits()) ?? []
    }
}
