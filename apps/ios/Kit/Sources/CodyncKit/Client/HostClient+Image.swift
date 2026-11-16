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
}
