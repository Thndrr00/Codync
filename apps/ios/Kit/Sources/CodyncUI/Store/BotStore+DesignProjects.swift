import CodyncKit
import Foundation

extension BotStore {
    /// The OpenDesign projects this computer's design source lists; no source (or an older host) has none, so the picker is left out.
    public func loadDesignProjects() async -> [DesignProject] {
        guard let client else { return [] }
        return (try? await client.designProjects()) ?? []
    }
}
