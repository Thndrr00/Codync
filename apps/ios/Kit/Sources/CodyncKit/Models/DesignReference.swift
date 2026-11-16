import Foundation

/// A file the user marked as a bot's design reference (`designReferences`): the look its visual
/// work follows. Its bytes stay on the computer, read with `readUpload` like any attachment.
public struct DesignReference: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var name: String

    public init(id: String, name: String) {
        self.id = id
        self.name = name
    }
}
