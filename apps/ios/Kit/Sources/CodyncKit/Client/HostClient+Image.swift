import Foundation

public extension HostClient {
    /// What Settings shows for image generation: the endpoint, the model, and whether a key is saved.
    func imageProvider() async throws -> ImageProvider {
        try await call("imageProvider")
    }

    /// Saves the endpoint and model, and the key when one is given; an empty key keeps the saved one.
    func setImageProvider(url: String, model: String, key: String?) async throws -> ImageProvider {
        struct Body: Encodable {
            var url: String
            var model: String
            var key: String?
        }
        return try await call("setImageProvider", Body(url: url, model: model, key: key))
    }

    /// Saves the endpoint and model from a phone, which never carries the key.
    func setImageProvider(url: String, model: String) async throws -> ImageProvider {
        try await setImageProvider(url: url, model: model, key: nil)
    }

    /// What Settings shows for audio generation: the endpoint, model, voice, and whether a key is
    /// saved for it or for the image provider.
    func audioProvider() async throws -> AudioProvider {
        try await call("audioProvider")
    }

    /// Saves the endpoint, model and voice, and the key when one is given; an empty key keeps the
    /// saved one. A phone never sends a key.
    func setAudioProvider(url: String, model: String, voice: String, key: String?) async throws -> AudioProvider {
        struct Body: Encodable {
            var url: String
            var model: String
            var voice: String
            var key: String?
        }
        return try await call("setAudioProvider", Body(url: url, model: model, voice: voice, key: key))
    }

    /// Saves the endpoint, model and voice from a phone, which never carries the key.
    func setAudioProvider(url: String, model: String, voice: String) async throws -> AudioProvider {
        try await setAudioProvider(url: url, model: model, voice: voice, key: nil)
    }
}
