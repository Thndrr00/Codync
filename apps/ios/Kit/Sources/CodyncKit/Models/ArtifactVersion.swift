import Foundation

/// One saved version of an artifact's HTML (`artifactVersions`): the HTML a publish replaced, kept so the user can go
/// back to it (`host/src/chat/artifact_versions.rs`).
public struct ArtifactVersion: Codable, Hashable, Sendable, Identifiable {
    /// When it was published, which also names its file.
    public var at: Int64
    public var size: Int64
    public var sha256: String
    /// The title it had then.
    public var title: String
    /// The bot turn that published it; nil from an older host.
    public var turn: Int64?

    public var id: Int64 { at }
    public var date: Date { Date(milliseconds: at) }
}
