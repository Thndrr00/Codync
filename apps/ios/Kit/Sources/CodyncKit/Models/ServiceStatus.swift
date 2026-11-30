import Foundation

/// One service this computer runs (`servicesOverview`): n8n or OpenDesign. The answer carries no
/// `path`, log or loopback address; actions stay on the desktop.
public struct ServiceStatus: Codable, Hashable, Identifiable, Sendable {
    public var id: String
    public var name: String
    public var enabled: Bool
    public var state: String
    public var port: Int?
    public var version: String?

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

public struct ServicesOverview: Codable, Sendable {
    public var services: [ServiceStatus]

    public static func decode(in data: Data) -> ServicesOverview? {
        try? JSONDecoder().decode(ServicesOverview.self, from: data)
    }
}
