import ActivityKit
import Foundation

/// A running export or render, as its Live Activity shows it. Local only: the host reports no progress for these yet,
/// so the app updates the activity itself and ends it when the work finishes.
public struct ArtifactActivityAttributes: ActivityAttributes {
    public enum Kind: String, Codable, Hashable, Sendable {
        case export
        case render
    }

    public struct ContentState: Codable, Hashable, Sendable {
        /// "Reading the HTML", "Rendering frames"…
        public var phase: String
        /// 0…1 when the app can say; nil while the work is underway with no measurable progress.
        public var progress: Double?
        public var startedAt: Date?
        /// The work is over: the card can say so as it goes away.
        public var finished: Bool

        public init(phase: String, progress: Double? = nil, startedAt: Date? = nil, finished: Bool = false) {
            self.phase = phase
            self.progress = progress
            self.startedAt = startedAt
            self.finished = finished
        }
    }

    public var kind: Kind
    /// What is being made: the artifact's title, or "Rendering a video".
    public var title: String
    public var botId: String
    public var computerId: ComputerID
    /// Where the activity opens when tapped.
    public var link: URL?

    public init(kind: Kind, title: String, botId: String, computerId: ComputerID, link: URL?) {
        self.kind = kind
        self.title = title
        self.botId = botId
        self.computerId = computerId
        self.link = link
    }
}
