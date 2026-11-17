import Foundation

// A render template as codync-host sends it (`designTemplates`): the shape a bot starts from when
// it makes a page, a deck, an email or a video. Picking one only sets the message a chat begins with.

public struct DesignTemplate: Decodable, Sendable, Identifiable {
    public var id: String
    public var name: String
    /// `page`, `deck`, `email` or `video`: how the result renders.
    public var mode: String
    /// `design`, `marketing`, `operation`, `engineering`, `product`, `finance`, `hr`, `sale` or `personal`.
    public var scenario: String
    /// What the bot makes from it, in one sentence.
    public var description: String
    /// The sections the bot should produce, in order.
    public var outline: [String]
    /// Video templates only: the frame it is shot for (`16:9`, `9:16`, `1:1`).
    public var aspect: String?
    /// Video templates only: how long the clip runs.
    public var duration: DesignTemplateDuration?

    /// The first host with `designTemplates`; an older one has no method, so Extensions leaves Templates out.
    public static let firstHost = "2.39.0"

    /// The message the template puts in the bot's composer.
    public var prompt: String {
        let sentence = description.trimmingCharacters(in: .whitespacesAndNewlines)
        let end = sentence.hasSuffix(".") || sentence.hasSuffix("!") || sentence.hasSuffix("?") ? "" : "."
        return "Use the \(name) template (\(id)) and make \(sentence)\(end)"
    }
}

/// How long a video template's clip runs, in seconds.
public struct DesignTemplateDuration: Decodable, Sendable, Hashable {
    public var min: Int
    public var max: Int

    public init(min: Int, max: Int) {
        self.min = min
        self.max = max
    }
}

/// The scenarios the host groups by, in its order.
public enum TemplateScenario {
    public static let ids = ["design", "marketing", "operation", "engineering", "product", "finance", "hr", "sale", "personal"]

    /// A scenario's name; one this app doesn't know shows as it came.
    public static func label(_ id: String) -> String {
        switch id {
        case "design": "Design"
        case "marketing": "Marketing"
        case "operation": "Operations"
        case "engineering": "Engineering"
        case "product": "Product"
        case "finance": "Finance"
        case "hr": "HR"
        case "sale": "Sales"
        case "personal": "Personal"
        default: id.prefix(1).uppercased() + String(id.dropFirst())
        }
    }
}

/// How a template renders: a page, a deck or an email.
public enum TemplateMode {
    public static func label(_ mode: String) -> String {
        switch mode {
        case "page": "Page"
        case "deck": "Deck"
        case "email": "Email"
        case "video": "Video"
        default: mode
        }
    }
}
