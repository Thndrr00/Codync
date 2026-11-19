import Foundation

/// A bot's own image endpoint and model (`imageProvider` in `updateBot`). The key stays the computer's, so one saved
/// secret serves every bot; a field the bot leaves empty keeps the computer's value.
public struct BotImageProvider: Codable, Hashable, Sendable {
    public var url: String?
    public var model: String?

    public init(url: String? = nil, model: String? = nil) {
        self.url = url
        self.model = model
    }
}

/// A bot's own audio endpoint, model and voice (`audioProvider` in `updateBot`); anything left out falls back to the
/// computer's audio provider, then its image provider. The key stays the computer's.
public struct BotAudioProvider: Codable, Hashable, Sendable {
    public var url: String?
    public var model: String?
    public var voice: String?

    public init(url: String? = nil, model: String? = nil, voice: String? = nil) {
        self.url = url
        self.model = model
        self.voice = voice
    }
}
