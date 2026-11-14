import Foundation

/// A self-contained HTML document a bot published for the user (`host/src/chat/artifacts.rs`). Its HTML comes from
/// `readArtifact`; publishing again under the same id replaces it and moves `updatedAt`.
public struct Artifact: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var botId: String
    public var title: String
    public var size: Int64
    public var sha256: String
    public var createdAt: Int64
    public var updatedAt: Int64
    /// Its newest card in the bot's chat: what a message about the artifact replies to. None when the artifact was
    /// published from a routine run or another bot's request.
    public var entryId: String?
    /// The user pinned it to the top of the Library. False from an older host.
    public var pinned: Bool = false
    /// A page the viewer scrolls, or a deck it pages through. `.page` from an older host.
    public var kind: ArtifactKind = .page
    /// A deck's slides in order; empty for a page.
    public var slides: [ArtifactSlide] = []

    public var date: Date { Date(milliseconds: updatedAt) }

    /// A deck's slides; a page (or an artifact from an older host) has none.
    public var deckSlides: [ArtifactSlide] { kind == .deck ? slides : [] }

    /// The first host with artifacts and the Library.
    public static let firstHost = "2.25.0"

    /// How a message about the artifact quotes its card until the computer's own quote arrives.
    public var replyQuote: ReplyQuote? {
        entryId.map { ReplyQuote(id: $0, author: botId, text: "Artifact: \(title)", artifact: id) }
    }
}

extension Artifact {
    /// Lenient: an older host leaves `pinned` out (and a newer one may add fields this app doesn't know).
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        botId = try c.decode(String.self, forKey: .botId)
        title = try c.decode(String.self, forKey: .title)
        size = try c.decode(Int64.self, forKey: .size)
        sha256 = try c.decodeIfPresent(String.self, forKey: .sha256) ?? ""
        createdAt = try c.decodeIfPresent(Int64.self, forKey: .createdAt) ?? 0
        updatedAt = try c.decodeIfPresent(Int64.self, forKey: .updatedAt) ?? 0
        entryId = try c.decodeIfPresent(String.self, forKey: .entryId)
        pinned = try c.decodeIfPresent(Bool.self, forKey: .pinned) ?? false
        kind = try c.decodeIfPresent(ArtifactKind.self, forKey: .kind) ?? .page
        slides = try c.decodeIfPresent([ArtifactSlide].self, forKey: .slides) ?? []
    }
}

/// What an artifact is: one page its viewer scrolls, or a deck it pages through slide by slide.
public enum ArtifactKind: String, Codable, Hashable, Sendable {
    case page
    case deck
}

/// One slide of a deck: the title its viewers list, and the speaker notes shown under it.
public struct ArtifactSlide: Codable, Hashable, Sendable {
    public var title: String
    public var notes: String?

    public init(title: String, notes: String? = nil) {
        self.title = title
        self.notes = notes
    }

    /// Lenient: a slide may come from a newer host with fields this app doesn't know.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        title = try c.decodeIfPresent(String.self, forKey: .title) ?? ""
        notes = try c.decodeIfPresent(String.self, forKey: .notes)
    }
}

/// What an artifact card in the chat carries (`data.artifact`): the artifact and the version it announced.
public struct ArtifactRef: Codable, Hashable, Sendable {
    public var id: String
    public var title: String
    public var updatedAt: Int64
    /// A deck's kind and slides, so its card counts them before the details arrive.
    public var kind: ArtifactKind?
    public var slides: [ArtifactSlide]?

    public init(id: String, title: String, updatedAt: Int64, kind: ArtifactKind? = nil, slides: [ArtifactSlide]? = nil) {
        self.id = id
        self.title = title
        self.updatedAt = updatedAt
        self.kind = kind
        self.slides = slides
    }
}
