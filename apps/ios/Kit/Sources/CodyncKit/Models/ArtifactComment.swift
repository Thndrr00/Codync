import Foundation

/// An anchored comment on an artifact (`artifactComments`): what to change at one node, named by a CSS selector.
public struct ArtifactComment: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var selector: String
    public var text: String
    /// A cropped PNG of the node is stored beside the artifact's HTML (`readArtifactCommentShot`).
    public var shot: Bool?
    /// When it was written (epoch ms).
    public var at: Int64

    public init(id: String, selector: String, text: String, shot: Bool? = nil, at: Int64) {
        self.id = id
        self.selector = selector
        self.text = text
        self.shot = shot
        self.at = at
    }

    public var date: Date { Date(milliseconds: at) }
}
