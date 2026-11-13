import CodyncKit
import Foundation

extension BotStore {
    /// The design systems this computer offers; an older host has none, so the picker is left out.
    public func loadDesignSystems() async -> [DesignSystem] {
        guard let client else { return [] }
        return (try? await client.designSystems()) ?? []
    }
}
