import CodyncKit
import Foundation

extension BotStore {
    /// The brand kits this computer keeps (`brandKits`); nil when the computer can't be reached or
    /// its host predates the method, so the page can say so instead of showing an empty list.
    public func loadBrandKits() async -> [BrandKit]? {
        guard let client else { return nil }
        return try? await client.brandKits()
    }
}
