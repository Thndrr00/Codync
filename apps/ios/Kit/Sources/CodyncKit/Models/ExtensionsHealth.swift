import Foundation

// The extension health center: MCP connectors, the credential vault's references, the plugin review
// queue and the ACP adapter panel. Values never appear in any of these answers.

public struct ConnectorHealthOverview: Codable, Sendable {
    public var items: [ConnectorHealth]
}

public struct ConnectorHealth: Codable, Identifiable, Sendable {
    public var id: String
    public var name: String
    public var description: String
    public var kind: String
    public var auth: String
    public var url: String?
    public var keys: [String]
    public var enabled: Bool
    public var bots: [ConnectorUser]
    public var tools: [ConnectorTool]
    public var toolCount: Int
    public var lastFailure: ConnectorFailure?
    public var lastTest: ConnectorTest?

    public var authLabel: String {
        switch auth {
        case "signedIn": L10n.tr("Signed in")
        case "signedOut": L10n.tr("Needs sign-in")
        default: L10n.tr("No sign-in")
        }
    }

    public var failureLine: String? {
        guard let lastFailure else { return nil }
        return L10n.tr("{kind}: {message}")
            .replacingOccurrences(of: "{kind}", with: lastFailure.kind)
            .replacingOccurrences(of: "{message}", with: lastFailure.message)
    }
}

public struct ConnectorUser: Codable, Hashable, Sendable {
    public var id: String
    public var name: String
}

public struct ConnectorTool: Codable, Hashable, Sendable {
    public var tool: String
    public var mode: String
    public var explicit: Bool

    public var label: String { "\(tool) · \(mode)" }
}

public struct ConnectorFailure: Codable, Hashable, Sendable {
    public var kind: String
    public var message: String
    public var at: Int64
}

public struct ConnectorTest: Codable, Hashable, Sendable {
    public var at: Int64?
    public var ok: Bool?
    public var status: String?
    public var toolCount: Int?
    public var message: String?
}

public struct ConnectorTestAnswer: Codable, Sendable {
    public var status: String?
    public var toolCount: Int?
    public var test: ConnectorTest?
}

public struct CredentialVault: Codable, Sendable {
    public var items: [CredentialReference]
    public var count: Int
}

public struct CredentialReference: Codable, Identifiable, Hashable, Sendable {
    public var id: String
    public var label: String
    public var service: String
    public var serviceName: String
    public var kind: String
    public var slot: String
    public var connectorId: String?
    public var field: String?
    public var updatedAt: Int64?
    public var fingerprint: String?
    public var rotatable: Bool
    public var requiresValue: Bool
    public var testable: Bool
}

public struct CredentialTestAnswer: Codable, Sendable {
    public var ok: Bool
    public var message: String
    public var toolCount: Int?
    public var testedAt: Int64?
}

public struct CredentialAudit: Codable, Sendable {
    public var lines: [CredentialAuditLine]
}

public struct CredentialAuditLine: Codable, Identifiable, Hashable, Sendable {
    public var at: Int64
    public var action: String
    public var detail: String
    public var id: String { "\(at)-\(action)-\(detail)" }
}

public struct PluginReviewQueue: Codable, Sendable {
    public var items: [PluginReviewSummary]
    public var count: Int
}

public struct PluginReviewSummary: Codable, Identifiable, Hashable, Sendable {
    public var id: String
    public var version: String
    public var title: String
    public var description: String
    public var kind: String
    public var capabilities: [String]
    public var fileCount: Int
    public var permissions: PluginPermissions
    public var approved: Bool

    public var key: String { "\(id)@\(version)" }
    public var identity: String { key }
}

public struct PluginPermissions: Codable, Hashable, Sendable {
    public var capabilities: [String]
    public var actions: [String]
    public var files: String
}

public struct PluginReview: Codable, Identifiable, Sendable {
    public var id: String
    public var version: String
    public var title: String
    public var description: String
    public var kind: String
    public var capabilities: [String]
    public var fileCount: Int
    public var permissions: PluginPermissions
    public var approved: Bool
    public var files: [PluginReviewFile]
    public var diff: PluginReviewDiff?
    public var diffFrom: String?
    public var sha256: String?
    public var signature: String?
}

public struct PluginReviewFile: Codable, Hashable, Sendable {
    public var path: String
    public var size: Int64
    public var sha256: String
}

public struct PluginReviewDiff: Codable, Hashable, Sendable {
    public var files: PluginFileDiff?
    public var manifest: PluginManifestDiff?
}

public struct PluginFileDiff: Codable, Hashable, Sendable {
    public var added: [String]
    public var removed: [String]
    public var changed: [String]
}

public struct PluginManifestDiff: Codable, Hashable, Sendable {
    public var capabilitiesAdded: [String]
    public var capabilitiesRemoved: [String]
}

public struct AcpAdapterOverview: Codable, Sendable {
    public var adapters: [AcpAdapter]
    public var checked: String
    public var workaroundsPath: String
}

public struct AcpAdapter: Codable, Identifiable, Sendable {
    public var id: String
    public var name: String
    public var description: String
    public var version: String?
    public var installed: Bool
    public var available: Bool
    public var signedIn: Bool
    public var health: AcpAdapterHealth
    public var workarounds: [AcpWorkaround]
    public var upstreamIssues: [AcpIssue]
    public var failures: [AcpFailure]

    public var versionLine: String { version ?? L10n.tr("Version unknown") }
}

public struct AcpAdapterHealth: Codable, Hashable, Sendable {
    public var state: String
    public var message: String
}

public struct AcpWorkaround: Codable, Hashable, Sendable {
    public var defect: String
    public var patch: String
    public var upstream: String
    public var dropWhen: String
}

public struct AcpIssue: Codable, Hashable, Sendable {
    public var label: String
    public var url: String?
}

public struct AcpFailure: Codable, Identifiable, Hashable, Sendable {
    public var botId: String
    public var botName: String
    public var at: Int64
    public var text: String
    public var id: String { "\(botId)-\(at)-\(text)" }
}
