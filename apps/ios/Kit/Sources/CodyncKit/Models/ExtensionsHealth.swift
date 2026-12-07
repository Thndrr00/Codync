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
    /// How many tries the last test took, including its retries.
    public var attempts: Int?
}

public struct ConnectorTestAnswer: Codable, Sendable {
    public var status: String?
    public var toolCount: Int?
    public var test: ConnectorTest?
    /// What one connector answered from `connectorTestAll`.
    public var ok: Bool?
    public var message: String?
}

/// `connectorTestAll`: every installed connector tested in turn, each with its own retries.
public struct ConnectorTestAll: Codable, Sendable {
    public var tested: Int
    public var passed: Int
    public var failed: Int
    public var results: [ConnectorTestOne]

    public var summary: String {
        failed == 0
            ? L10n.tr("Every connector answered.")
            : L10n.tr("{passed} passed · {failed} failed")
                .replacingOccurrences(of: "{passed}", with: String(passed))
                .replacingOccurrences(of: "{failed}", with: String(failed))
    }
}

public struct ConnectorTestOne: Codable, Hashable, Sendable {
    public var id: String
    public var name: String
    public var ok: Bool
    public var test: ConnectorTest?
    public var message: String?
}

public struct CredentialVault: Codable, Sendable {
    public var items: [CredentialReference]
    public var count: Int
    /// Credentials expired or expiring soon.
    public var due: Int?
    /// Days before its date that a credential counts as expiring soon.
    public var soonDays: Int?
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
    /// The date it stops working, when the person set one.
    public var expiry: CredentialExpiry?

    /// "expires in 9 days", "3 days over", or nil without a date.
    public var expiryLine: String? {
        guard let expiry else { return nil }
        if expiry.state == "expired" {
            return L10n.tr("{days} days over").replacingOccurrences(of: "{days}", with: String(abs(expiry.daysLeft)))
        }
        return L10n.tr("{days} days left").replacingOccurrences(of: "{days}", with: String(expiry.daysLeft))
    }
}

public struct CredentialExpiry: Codable, Hashable, Sendable {
    public var expiresAt: Int64
    /// `expired`, `soon` (inside the soon window) or `fine`.
    public var state: String
    public var daysLeft: Int
    public var note: String?
}

public struct CredentialReminders: Codable, Sendable {
    public var items: [CredentialReference]
    public var expired: Int
    public var soon: Int
    public var soonDays: Int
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
    /// How much approving grants, in plain terms.
    public var risk: PluginRisk?

    public var key: String { "\(id)@\(version)" }
    public var identity: String { key }
}

/// What approval grants: `low`, `medium` or `high`, with the reasons.
public struct PluginRisk: Codable, Hashable, Sendable {
    public var level: String
    public var reasons: [String]

    public var label: String {
        switch level {
        case "high": L10n.tr("High risk")
        case "medium": L10n.tr("Medium risk")
        default: L10n.tr("Low risk")
        }
    }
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
    public var risk: PluginRisk?
}

public struct PluginReviewFile: Codable, Hashable, Sendable {
    public var path: String
    public var size: Int64
    public var sha256: String
}

public struct PluginReviewDiff: Codable, Hashable, Sendable {
    public var files: PluginFileDiff?
    public var manifest: PluginManifestDiff?
    public var permissions: PluginPermissionDiff?
    public var risk: PluginRiskDiff?
}

public struct PluginPermissionDiff: Codable, Hashable, Sendable {
    public var from: PluginPermissions
    public var to: PluginPermissions
}

public struct PluginRiskDiff: Codable, Hashable, Sendable {
    public var from: PluginRisk
    public var to: PluginRisk
}

/// `pluginFilePair`: the same file in two versions, for a side-by-side comparison.
public struct PluginFilePair: Codable, Sendable {
    public var id: String
    public var path: String
    public var from: String?
    public var to: String
    public var left: PluginFileSide?
    public var right: PluginFileSide?
}

public struct PluginFileSide: Codable, Hashable, Sendable {
    public var size: Int64
    public var text: String?
    public var truncated: Bool?
    public var binary: Bool?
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
    /// Every issue the workaround table cites, once each, with the adapters it belongs to.
    public var upstreamIssues: [AcpIssueGroup]?
}

public struct AcpIssueGroup: Codable, Hashable, Sendable {
    public var url: String
    public var adapters: [String]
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
    /// The addresses the label stands for; empty when the row has no issue.
    public var links: [String]?
    public var dropWhen: String
}

public struct AcpIssue: Codable, Hashable, Identifiable, Sendable {
    public var label: String
    public var url: String?
    public var links: [String]?
    public var id: String { "\(label)-\(url ?? "")" }
}

public struct AcpFailure: Codable, Identifiable, Hashable, Sendable {
    public var botId: String
    public var botName: String
    public var at: Int64
    public var text: String
    public var id: String { "\(botId)-\(at)-\(text)" }
}
