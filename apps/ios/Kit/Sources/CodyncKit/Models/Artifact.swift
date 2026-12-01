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
    /// The bot turn that published the version shown; nil from an older host.
    public var turn: Int64?
    /// The user pinned it to the top of the Library. False from an older host.
    public var pinned: Bool = false
    /// A page the viewer scrolls, or a deck it pages through. `.page` from an older host.
    public var kind: ArtifactKind = .page
    /// A deck's slides in order; empty for a page.
    public var slides: [ArtifactSlide] = []
    /// A deck's review, slide by slide (`setSlideApproval`), by position in `slides` (0-based). The artifact is
    /// approved only when every slide is; empty from an older host.
    public var slideApproval: [ArtifactSlideApproval] = []
    /// Where it is in the user's review. `.approved` from an older host.
    public var approval: ArtifactApproval = .approved
    /// Where the computer keeps its HTML; nil from an older host. Its bot reads it to implement the design.
    public var path: String?
    /// What it follows; nil from an older host or a bot with no design system, project or template.
    public var provenance: ArtifactProvenance?
    /// This computer's signature over the version shown (`signArtifact`); nil from an older host or an unsigned one.
    public var signature: ArtifactSignature?
    /// A corner label the viewer and PDF or PNG exports carry (`watermarkArtifact`); nil from an older host.
    public var watermark: String?

    public var date: Date { Date(milliseconds: updatedAt) }

    /// The line under its title in the viewer: "Follows Terminal · OpenDesign acme".
    public var provenanceLine: String? { provenance?.line }

    /// Whether it is waiting for the user's look (a draft or in review).
    public var needsReview: Bool { approval != .approved }

    /// A deck's slides; a page (or an artifact from an older host) has none.
    public var deckSlides: [ArtifactSlide] { kind == .deck ? slides : [] }

    /// The message its bot gets when the user asks to implement the design: which artifact it is, where its HTML is,
    /// and what to do with it. Its own tools make the branch and the PR; the app only carries the spec into its chat.
    public var implementationPrompt: String {
        let html = path.map { "Read its HTML at \($0)" } ?? "Read its HTML with list_artifacts"
        return "Implement the artifact \"\(title)\" (id \(id)) as real code in this workspace. \(html), create a branch, make the smallest set of changes, run the project's checks, and open a PR if a remote is configured; otherwise summarize the diff."
    }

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
        turn = try c.decodeIfPresent(Int64.self, forKey: .turn)
        pinned = try c.decodeIfPresent(Bool.self, forKey: .pinned) ?? false
        kind = try c.decodeIfPresent(ArtifactKind.self, forKey: .kind) ?? .page
        slides = try c.decodeIfPresent([ArtifactSlide].self, forKey: .slides) ?? []
        slideApproval = try c.decodeIfPresent([ArtifactSlideApproval].self, forKey: .slideApproval) ?? []
        approval = try c.decodeIfPresent(ArtifactApproval.self, forKey: .approval) ?? .approved
        path = try c.decodeIfPresent(String.self, forKey: .path)
        provenance = try c.decodeIfPresent(ArtifactProvenance.self, forKey: .provenance)
        signature = try c.decodeIfPresent(ArtifactSignature.self, forKey: .signature)
        watermark = try c.decodeIfPresent(String.self, forKey: .watermark)
    }
}

/// A signature made with this computer's identity (`signArtifact`) over one artifact version.
public struct ArtifactSignature: Codable, Hashable, Sendable {
    /// `ed25519`, or `sha256` where this computer had no signing key.
    public var algorithm: String
    /// The public key that verifies it, or the computer id for the fallback.
    public var keyId: String
    public var sha256: String
    public var signature: String
    public var signedAt: Int64
}

/// JSON of any shape, as a host answer or a template's sample carries it.
public enum JSONSample: Codable, Hashable, Sendable {
    case string(String)
    case int(Int)
    case double(Double)
    case bool(Bool)
    case null
    indirect case array([JSONSample])
    indirect case object([String: JSONSample])

    public init(from decoder: Decoder) throws {
        let value = try decoder.singleValueContainer()
        if value.decodeNil() { self = .null; return }
        if let flag = try? value.decode(Bool.self) { self = .bool(flag); return }
        if let whole = try? value.decode(Int.self) { self = .int(whole); return }
        if let number = try? value.decode(Double.self) { self = .double(number); return }
        if let text = try? value.decode(String.self) { self = .string(text); return }
        if let list = try? value.decode([JSONSample].self) { self = .array(list); return }
        if let fields = try? value.decode([String: JSONSample].self) { self = .object(fields); return }
        throw DecodingError.dataCorruptedError(in: value, debugDescription: "Unsupported JSON value")
    }

    public func encode(to encoder: Encoder) throws {
        var value = encoder.singleValueContainer()
        switch self {
        case .string(let text): try value.encode(text)
        case .int(let number): try value.encode(number)
        case .double(let number): try value.encode(number)
        case .bool(let flag): try value.encode(flag)
        case .null: try value.encodeNil()
        case .array(let list): try value.encode(list)
        case .object(let fields): try value.encode(fields)
        }
    }

    /// The value as Foundation writes it, for a script message or a template prompt.
    public var json: Any {
        switch self {
        case .string(let text): text
        case .int(let number): number
        case .double(let number): number
        case .bool(let flag): flag
        case .null: NSNull()
        case .array(let list): list.map(\.json)
        case .object(let fields): fields.mapValues(\.json)
        }
    }

    /// The value as compact JSON text.
    public var jsonText: String {
        guard let data = try? JSONSerialization.data(withJSONObject: json, options: [.sortedKeys]),
              let text = String(data: data, encoding: .utf8) else { return "{}" }
        return text
    }

    /// A JavaScript value as this app keeps it; nil for what a form may not carry.
    public init?(any value: Any) {
        switch value {
        case let text as String: self = .string(text)
        case let flag as Bool: self = .bool(flag)
        case let number as Int: self = .int(number)
        case let number as Double: self = .double(number)
        case is NSNull: self = .null
        case let fields as [String: Any]:
            var kept: [String: JSONSample] = [:]
            for (name, field) in fields {
                guard let field = JSONSample(any: field) else { return nil }
                kept[name] = field
            }
            self = .object(kept)
        case let list as [Any]:
            var kept: [JSONSample] = []
            for item in list {
                guard let item = JSONSample(any: item) else { return nil }
                kept.append(item)
            }
            self = .array(kept)
        default: return nil
        }
    }
}

/// What an artifact follows (`host/src/chat/artifacts.rs`), recorded when that version was published:
/// its bot's design system and OpenDesign project, and the template it was started from.
public struct ArtifactProvenance: Codable, Hashable, Sendable {
    /// The design system's name, as the user picked it ("Terminal").
    public var designSystem: String?
    /// The OpenDesign project id ("acme").
    public var designProject: String?
    /// The render template's name ("Landing page").
    public var template: String?
    /// When that version was published (epoch ms).
    public var at: Int64

    public init(designSystem: String? = nil, designProject: String? = nil, template: String? = nil, at: Int64 = 0) {
        self.designSystem = designSystem
        self.designProject = designProject
        self.template = template
        self.at = at
    }

    /// Lenient: a newer host may add fields this app doesn't know.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        designSystem = try c.decodeIfPresent(String.self, forKey: .designSystem)
        designProject = try c.decodeIfPresent(String.self, forKey: .designProject)
        template = try c.decodeIfPresent(String.self, forKey: .template)
        at = try c.decodeIfPresent(Int64.self, forKey: .at) ?? 0
    }

    /// "Follows Terminal · OpenDesign acme"; nil when it follows none.
    var line: String? {
        var parts: [String] = []
        if let designSystem { parts.append(designSystem) }
        if let designProject { parts.append("OpenDesign \(designProject)") }
        if let template { parts.append(template) }
        guard !parts.isEmpty else { return nil }
        let text = parts.joined(separator: " · ")
        return designSystem == nil ? text : "Follows \(text)"
    }
}

/// The user's review of an artifact (`setArtifactApproval`): `inReview` asks for a look before it is approved, and
/// publishing a new version of an approved artifact sends it back to `draft`.
public enum ArtifactApproval: String, Codable, Hashable, Sendable {
    case draft
    case inReview = "in_review"
    case changesRequested = "changes_requested"
    case approved

    /// What the apps call it.
    public var label: String {
        switch self {
        case .draft: "Draft"
        case .inReview: "In review"
        case .changesRequested: "Changes requested"
        case .approved: "Approved"
        }
    }
}

/// One artifact in the review inbox (`reviewItems`).
public struct ArtifactReviewItem: Codable, Hashable, Sendable, Identifiable {
    public var botId: String
    public var artifactId: String
    public var title: String
    public var approval: ArtifactApproval
    /// The design project its version belongs to, when it names one.
    public var projectId: String?
    /// The bot that made it, as the user sees it.
    public var author: String
    /// When it was last published (epoch ms).
    public var at: Int64
    /// How long ago that was, in ms.
    public var age: Int64

    public var id: String { "\(botId)/\(artifactId)" }
    public var date: Date { Date(milliseconds: at) }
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

/// One slide's place in its deck's review (`setSlideApproval`), by its position in `slides` (0-based).
public struct ArtifactSlideApproval: Codable, Hashable, Sendable {
    public var index: Int
    public var status: ArtifactApproval

    public init(index: Int, status: ArtifactApproval) {
        self.index = index
        self.status = status
    }
}

public extension Artifact {
    /// Whether the slide at `index` (0-based, as `slides` is) is approved; the deck is approved once all are.
    func isSlideApproved(_ index: Int) -> Bool {
        slideApproval.contains { $0.index == index && $0.status == .approved }
    }
}

/// Where a public link is in its life (`artifactLinks`): live, past its expiry, or revoked.
public enum ArtifactPublicLinkState: String, Codable, Hashable, Sendable {
    case active
    case expired
    case revoked

    /// What the apps call it.
    public var label: String {
        switch self {
        case .active: "Active"
        case .expired: "Expired"
        case .revoked: "Revoked"
        }
    }
}

/// One "Anyone with the link" link (`artifactLinks`). `url` is the capability and comes only while the link is active;
/// an expired or revoked link is history without a token.
public struct ArtifactPublicLink: Decodable, Hashable, Sendable, Identifiable {
    public var id: String
    public var createdAt: Int64
    public var expiresAt: Int64
    public var state: ArtifactPublicLinkState
    public var url: String?

    public var date: Date { Date(milliseconds: expiresAt) }

    /// Lenient: a newer host may name a state this app doesn't know, which it treats as no longer working.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        createdAt = try c.decodeIfPresent(Int64.self, forKey: .createdAt) ?? 0
        expiresAt = try c.decodeIfPresent(Int64.self, forKey: .expiresAt) ?? 0
        let raw = try c.decodeIfPresent(String.self, forKey: .state)
        state = raw.flatMap(ArtifactPublicLinkState.init(rawValue:)) ?? .expired
        url = try c.decodeIfPresent(String.self, forKey: .url)
    }
}

/// A new public link (`publishArtifactLink`): its URL is the capability, so copy it and keep it safe.
public struct ArtifactPublicLinkCreated: Decodable, Hashable, Sendable, Identifiable {
    public var id: String
    public var url: String
    public var expiresAt: Int64
}

/// One saved version's HTML (`readArtifactVersion`), for a diff.
public struct ArtifactVersionHTML: Decodable, Sendable {
    public var data: String
    public var size: Int64
    public var at: Int64

    /// The version's text.
    public var text: String? { String(data: Data(base64Encoded: data) ?? Data(), encoding: .utf8) }
}

/// One artifact a Library search found (`searchArtifacts`): where the words are, and a line around them.
public struct ArtifactSearchItem: Decodable, Hashable, Sendable, Identifiable {
    public var artifactId: String
    public var botId: String
    public var title: String
    /// Words around the match in the artifact's own text; empty when only its title matched.
    public var snippet: String
    public var at: Int64

    public var id: String { artifactId }
}

/// A named group of a bot's artifacts (`collections`), newest change first in the list.
public struct ArtifactCollection: Decodable, Hashable, Sendable, Identifiable {
    public var rules: String?
    public var name: String
    public var artifactIds: [String]
    public var at: Int64

    public var id: String { name }
}

/// The artifact a `codync://artifact/<id>` link inside an artifact names, when it is one.
public func artifactLinkId(_ url: URL) -> String? {
    guard url.scheme?.lowercased() == "codync", url.host?.lowercased() == "artifact" else { return nil }
    let id = url.path.trimmingCharacters(in: CharacterSet(charactersIn: "/")).lowercased()
    return id.count == 36 ? id : nil
}

/// What an artifact card in the chat carries (`data.artifact`): the artifact and the version it announced.
public struct ArtifactRef: Codable, Hashable, Sendable {
    public var id: String
    public var title: String
    public var updatedAt: Int64
    /// A deck's kind and slides, so its card counts them before the details arrive.
    public var kind: ArtifactKind?
    public var slides: [ArtifactSlide]?
    /// Its approval when the card was posted; an older host leaves it out (approved).
    public var approval: ArtifactApproval?

    public init(id: String, title: String, updatedAt: Int64, kind: ArtifactKind? = nil, slides: [ArtifactSlide]? = nil,
                approval: ArtifactApproval? = nil) {
        self.id = id
        self.title = title
        self.updatedAt = updatedAt
        self.kind = kind
        self.slides = slides
        self.approval = approval
    }
}
