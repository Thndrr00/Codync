import Foundation

// The image prompt catalog (`designPrompts`): attribution-free briefs a person starts from. A
// prompt is only ever text, put on the clipboard for a bot's image generation.

/// One brief a person can start from.
public struct DesignPrompt: Decodable, Sendable, Hashable, Identifiable {
    public var id: String
    public var name: String
    /// One of the catalog's categories.
    public var category: String
    /// The shape to ask the image model for, as `width:height`.
    public var aspect: String
    /// The brief itself; `[subject]` is the part the person replaces.
    public var prompt: String
}

public struct DesignPromptCatalog: Decodable, Sendable {
    public var prompts: [DesignPrompt]
    public var categories: [String]
}

/// The catalog's first host; an older one has no method, so Settings leaves the gallery out.
public enum DesignPrompts {
    public static let firstHost = "2.39.0"

    /// A category's name; one this app doesn't know shows as it came.
    public static func label(_ id: String) -> String {
        switch id {
        case "editorial": "Editorial"
        case "cinematic": "Cinematic"
        case "product": "Product"
        case "portrait": "Portrait"
        case "infographic": "Infographic"
        case "3d": "3D"
        default: id.prefix(1).uppercased() + String(id.dropFirst())
        }
    }
}
