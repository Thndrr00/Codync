import Foundation

// A brand kit as this computer stores it (`brandKits`): logos, fonts, colors and rules in one
// place. Its id is also the design system bots follow. iPhone and Android show the list read-only;
// the desktop edits it.

public struct BrandKitLogo: Codable, Hashable, Sendable, Identifiable {
    public var kind: String
    public var url: String

    public var id: String { "\(kind)-\(url)" }

    public init(kind: String, url: String) {
        self.kind = kind
        self.url = url
    }

    /// Lenient: an older or newer host may leave a field out.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        url = try c.decodeIfPresent(String.self, forKey: .url) ?? ""
        kind = try c.decodeIfPresent(String.self, forKey: .kind) ?? "logo"
    }

    /// "Icon", "Wordmark".
    public var kindLabel: String {
        kind.isEmpty ? "Logo" : kind.prefix(1).uppercased() + String(kind.dropFirst())
    }
}

public struct BrandKitFont: Codable, Hashable, Sendable, Identifiable {
    public var family: String
    /// `heading` or `body`.
    public var role: String
    /// Whether this computer has the family; only the host can know.
    public var available: Bool?
    public var fallback: String?

    public var id: String { "\(family)-\(role)" }

    public init(family: String, role: String, available: Bool? = nil, fallback: String? = nil) {
        self.family = family
        self.role = role
        self.available = available
        self.fallback = fallback
    }

    /// Lenient: an older host reports only the family and its role.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        family = try c.decodeIfPresent(String.self, forKey: .family) ?? ""
        role = try c.decodeIfPresent(String.self, forKey: .role) ?? "body"
        available = try c.decodeIfPresent(Bool.self, forKey: .available)
        fallback = try c.decodeIfPresent(String.self, forKey: .fallback)
    }

    /// "heading · installed" or "body · not installed; use Georgia, serif".
    public var detail: String {
        guard let available else { return role }
        if available { return "\(role) · installed" }
        return "\(role) · not installed; use \(fallback ?? "a fallback")"
    }
}

public struct BrandKitBot: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var name: String
    /// `bot`, or `group` for a group chat that follows the kit.
    public var kind: String?

    public init(id: String, name: String, kind: String? = nil) {
        self.id = id
        self.name = name
        self.kind = kind
    }

    /// Lenient: a newer host may add fields this app doesn't know.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        name = try c.decodeIfPresent(String.self, forKey: .name) ?? id
        kind = try c.decodeIfPresent(String.self, forKey: .kind)
    }
}

public struct BrandKitSwatch: Codable, Hashable, Sendable {
    public var background: String
    public var surface: String
    public var text: String
    public var accent: String

    public init(background: String, surface: String, text: String, accent: String) {
        self.background = background
        self.surface = surface
        self.text = text
        self.accent = accent
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        background = try c.decodeIfPresent(String.self, forKey: .background) ?? "#ffffff"
        surface = try c.decodeIfPresent(String.self, forKey: .surface) ?? "#f4f4f4"
        text = try c.decodeIfPresent(String.self, forKey: .text) ?? "#141414"
        accent = try c.decodeIfPresent(String.self, forKey: .accent) ?? "#000000"
    }
}

public struct BrandKit: Codable, Hashable, Sendable, Identifiable {
    public var id: String
    public var name: String
    public var description: String
    public var sourceUrl: String?
    public var base: String
    public var rules: [String]
    public var logos: [BrandKitLogo]
    public var fonts: [BrandKitFont]
    /// The bots and groups that follow it.
    public var bots: [BrandKitBot]
    /// Equal to `id`; the design system bots follow.
    public var systemId: String
    public var swatch: BrandKitSwatch
    public var createdAt: Int64
    public var updatedAt: Int64
    public var licenseWarning: String?

    /// Who follows it, as its row says it.
    public var botsLine: String {
        bots.isEmpty ? "No bot follows it yet" : bots.map(\.name).joined(separator: ", ")
    }

    /// "1 logo" or "3 logos".
    public var logosLine: String {
        logos.count == 1 ? "1 logo" : "\(logos.count) logos"
    }

    /// "Inter (heading), Source Serif (body)".
    public var fontsLine: String {
        fonts.isEmpty ? "No font listed" : fonts.map { "\($0.family) (\($0.role))" }.joined(separator: ", ")
    }

    /// Lenient: an older host's row may be missing fields this app doesn't need.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        id = try c.decode(String.self, forKey: .id)
        name = try c.decodeIfPresent(String.self, forKey: .name) ?? id
        description = try c.decodeIfPresent(String.self, forKey: .description) ?? ""
        sourceUrl = try c.decodeIfPresent(String.self, forKey: .sourceUrl)
        base = try c.decodeIfPresent(String.self, forKey: .base) ?? "neutral"
        rules = try c.decodeIfPresent([String].self, forKey: .rules) ?? []
        logos = try c.decodeIfPresent([BrandKitLogo].self, forKey: .logos) ?? []
        fonts = try c.decodeIfPresent([BrandKitFont].self, forKey: .fonts) ?? []
        bots = try c.decodeIfPresent([BrandKitBot].self, forKey: .bots) ?? []
        systemId = try c.decodeIfPresent(String.self, forKey: .systemId) ?? id
        swatch = try c.decodeIfPresent(BrandKitSwatch.self, forKey: .swatch)
            ?? BrandKitSwatch(background: "#ffffff", surface: "#f4f4f4", text: "#141414", accent: "#000000")
        createdAt = try c.decodeIfPresent(Int64.self, forKey: .createdAt) ?? 0
        updatedAt = try c.decodeIfPresent(Int64.self, forKey: .updatedAt) ?? 0
        licenseWarning = try c.decodeIfPresent(String.self, forKey: .licenseWarning)
    }
}

public extension BrandKit {
    /// The kits in one `brandKits` answer; an older host has no method, so there are none.
    static func list(in data: Data) -> [BrandKit] {
        struct Answer: Decodable { var kits: [BrandKit] }
        return (try? JSONDecoder().decode(Answer.self, from: data))?.kits ?? []
    }
}
