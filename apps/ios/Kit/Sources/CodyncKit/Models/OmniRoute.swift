import Foundation

/// How a bot uses the local OmniRoute gateway: never, from the first turn, or after its account's limit.
public enum OmniRouteMode: String, Codable, Hashable, Sendable {
    case off
    case now
    case onQuota
}

/// A bot's OmniRoute route. The key is not part of it: it lives in the host's vault.
public struct OmniRouteSettings: Codable, Hashable, Sendable {
    /// The agents the host can point at OmniRoute (`agent::omniroute::supports`).
    public static let agents: Set<String> = ["claude", "codex", "opencode"]
    public static func supported(_ backend: String) -> Bool { agents.contains(backend) }

    public var mode: OmniRouteMode
    /// The model or combo OmniRoute routes to; nil or empty lets OmniRoute choose (`auto`).
    public var model: String?
    /// The host starts the local engine when a routed turn needs it.
    public var autostart: Bool

    public init(mode: OmniRouteMode = .off, model: String? = nil, autostart: Bool = true) {
        self.mode = mode
        self.model = model
        self.autostart = autostart
    }
}

/// What the host knows about its local OmniRoute, never its key.
public struct OmniRouteStatus: Codable, Hashable, Sendable {
    public var installed: Bool
    /// Something answers on the port, even before it identifies itself (a dashboard behind a password).
    /// Optional: a host that predates the field doesn't send it.
    public var answering: Bool?
    public var running: Bool
    /// A start was asked and the port hasn't opened yet.
    public var starting: Bool
    /// Already running before the host started it (a person's own instance).
    public var external: Bool
    public var port: Int
    public var url: String
    public var keySaved: Bool
    /// Nil until the engine answers a check.
    public var keyWorks: Bool?
    public var error: String?
}

/// The model ids the local OmniRoute offers, for a bot's picker; never its key.
public struct OmniRouteModels: Codable, Hashable, Sendable {
    public var models: [String]
    /// Why there is no list (no key, gateway down); the card keeps its text field. An older host
    /// doesn't send it, so decoding treats a missing value as nil.
    public var error: String?

    public init(models: [String], error: String? = nil) {
        self.models = models
        self.error = error
    }
}
