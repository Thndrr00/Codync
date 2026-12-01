import Foundation

/// What a problem report will carry, built by the host so the app can show it before the person confirms.
public struct ProblemReportPreview: Codable, Sendable {
    public struct Versions: Codable, Sendable {
        public var host: String
        public var app: String
    }

    public var versions: Versions
    public var platform: String
    /// Only identifiers and categories: the bot, entry, turn, agent and session, never text.
    public var correlation: [String: JSONSample]?
    public var diagnostics: JSONSample?
    /// The error payloads PostHog would have received: types and frames, never messages.
    public var errors: [JSONSample]?

    public var logLines: Int {
        guard case let .object(fields)? = diagnostics, case let .array(lines)? = fields["log"] else { return 0 }
        return lines.count
    }
}

/// One report kept on the computer, for the app's own status list.
public struct ProblemReport: Codable, Identifiable, Sendable {
    public var id: String
    public var at: Int64
    /// `sending`, `sent` once the channel accepted it, or `failed` while it waits for a retry.
    public var state: String
    public var attempts: Int?
    /// When the next automatic retry runs; nil when none is scheduled.
    public var nextAttemptAt: Int64?
    public var lastError: String?
    /// When the channel accepted it.
    public var deliveredAt: Int64?
    public var kind: String
    public var description: String
    public var appVersion: String?
    public var hostVersion: String?
    public var platform: String?
    public var screenshot: Screenshot?

    public struct Screenshot: Codable, Sendable {
        public var format: String
        public var bytes: Int
    }
}
