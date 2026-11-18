import Foundation

// The audio provider Settings shows (`audioProvider`): an OpenAI-compatible `audio/speech`
// endpoint, its model and voice, and whether a key is saved on the computer. The key never comes
// back; a phone changes the fields, never the secret.

public struct AudioProvider: Codable, Sendable, Equatable {
    /// The fields are saved and a key is in the computer's vault (its own, or the image provider's).
    public var configured: Bool
    public var url: String
    public var model: String
    public var voice: String

    public init(configured: Bool, url: String, model: String, voice: String) {
        self.configured = configured
        self.url = url
        self.model = model
        self.voice = voice
    }

    /// What the host uses until Settings saves another endpoint.
    public static let defaultURL = "https://api.openai.com/v1"
    /// What the host asks for until Settings saves another model.
    public static let defaultModel = "gpt-4o-mini-tts"
    /// The voice the host uses until Settings saves another one.
    public static let defaultVoice = "alloy"

    /// The first host with `audioProvider`; an older one has no method, so Settings leaves Audio out.
    public static let firstHost = "2.39.0"
}
