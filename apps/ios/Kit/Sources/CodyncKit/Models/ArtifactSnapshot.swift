import Foundation

/// One artifact as the widgets and deep links see it: no HTML, only what a card shows. The app writes these into the
/// shared App Group so the widgets list the newest artifacts of the selected computer without a connection.
public struct ArtifactSnapshot: Codable, Hashable, Sendable, Identifiable {
    public var computerId: ComputerID
    public var id: String
    public var botId: String
    public var title: String
    public var updatedAt: Int64
    public var approval: ArtifactApproval

    public init(computerId: ComputerID, id: String, botId: String, title: String, updatedAt: Int64,
                approval: ArtifactApproval = .approved) {
        self.computerId = computerId
        self.id = id
        self.botId = botId
        self.title = title
        self.updatedAt = updatedAt
        self.approval = approval
    }

    public var date: Date { Date(milliseconds: updatedAt) }

    /// Whether it is waiting for the user's look (a draft or in review).
    public var needsReview: Bool { approval != .approved }
}

/// Where a `codync://artifact/<id>` link points: the artifact and the computer its widget or notification came from.
public struct ArtifactLink: Hashable, Sendable {
    public var id: String
    public var computerId: ComputerID

    public init(id: String, computerId: ComputerID) {
        self.id = id
        self.computerId = computerId
    }
}

/// An artifact a deep link asks the app to open, once its owner is known (`resolveArtifact`).
public struct ArtifactOpen: Identifiable, Hashable, Sendable {
    public var botId: String
    public var id: String
    public var title: String

    public init(botId: String, id: String, title: String) {
        self.botId = botId
        self.id = id
        self.title = title
    }
}
