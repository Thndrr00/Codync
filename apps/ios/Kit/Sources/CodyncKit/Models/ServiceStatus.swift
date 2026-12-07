import Foundation

/// One service this computer runs (`servicesOverview`): n8n, OpenDesign or ComfyUI. The answer
/// carries no `path`, log or loopback address; actions stay on the desktop.
public struct ServiceStatus: Codable, Hashable, Identifiable, Sendable {
    public var id: String
    public var name: String
    public var enabled: Bool
    public var state: String
    public var port: Int?
    public var version: String?
    /// ComfyUI's queue, when the host reports one.
    public var queue: ServiceQueue?
    /// ComfyUI's first-run install: needed, its phase and the last error. Absent on older hosts.
    public var bootstrap: ServiceBootstrap?

    public var stateLabel: String {
        switch state {
        case "running": "Running"
        case "starting": "Starting…"
        case "missing": "Not installed"
        case "error": "Not running"
        default: "Stopped"
        }
    }
}

/// Where ComfyUI's first-run install stands (`comfyBootstrap*`); the install itself is a desktop
/// action, since it writes this computer's folders.
public struct ServiceBootstrap: Codable, Hashable, Sendable {
    public var phase: String
    public var error: String?
    public var needed: Bool

    /// One sentence for a phone: whether the computer still has to download ComfyUI, or what the
    /// last attempt ran into.
    public var summary: String? {
        if let error, !error.isEmpty { return error }
        guard needed else { return nil }
        return L10n.tr("No checkout yet. Set it up from Settings on the computer.")
    }
}

/// What a service is doing now; only ComfyUI reports a queue today.
public struct ServiceQueue: Codable, Hashable, Sendable {
    public var available: Bool
    public var running: Int
    public var pending: Int

    public var summary: String {
        guard available else { return L10n.tr("Queue unavailable") }
        if running + pending == 0 { return L10n.tr("Queue empty") }
        return L10n.tr("{running} running · {pending} waiting")
            .replacingOccurrences(of: "{running}", with: String(running))
            .replacingOccurrences(of: "{pending}", with: String(pending))
    }
}

public struct ServicesOverview: Codable, Sendable {
    public var services: [ServiceStatus]

    public static func decode(in data: Data) -> ServicesOverview? {
        try? JSONDecoder().decode(ServicesOverview.self, from: data)
    }
}
