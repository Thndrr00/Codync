import Foundation

// The image provider Settings shows (`imageProvider`): an OpenAI-compatible endpoint, its model, and
// whether a key is saved on the computer. The key itself never comes back.

public struct ImageProvider: Codable, Sendable, Equatable {
    /// The endpoint and model are saved and a key is in the computer's vault.
    public var configured: Bool
    public var url: String
    public var model: String

    public init(configured: Bool, url: String, model: String) {
        self.configured = configured
        self.url = url
        self.model = model
    }

    /// What the host uses until Settings saves another endpoint.
    public static let defaultURL = "https://api.openai.com/v1"
    /// What the host asks for until Settings saves another model.
    public static let defaultModel = "gpt-image-1"
}
