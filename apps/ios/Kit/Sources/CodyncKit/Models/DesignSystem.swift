import Foundation

// A design system as codync-host sends it (`designSystems`): the look a bot's visual work follows.

public struct DesignSystem: Decodable, Sendable, Identifiable {
    public var id: String
    public var name: String
    public var description: String
    /// The colors the picker shows.
    public var swatch: Swatch

    /// The colors a client shows for this system.
    public struct Swatch: Decodable, Sendable {
        public var background: String
        public var surface: String
        public var text: String
        public var accent: String
    }
}
