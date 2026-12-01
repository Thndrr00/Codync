import Foundation

public struct SecurityCenter: Codable, Sendable {
    public let signKey: String
    public let boxKey: String
    public let devices: [Device]
    public let activity: [Activity]
    public let revocationNotice: String
    public let activityNotice: String
    public struct Device: Codable, Sendable, Identifiable {
        public var id: String { key }
        public let key: String
        public let name: String
        public let platform: String
        public let source: String
        public let scopes: [String]
        public let createdAt: Int64
        public let lastSeenAt: Int64?
        public let leaseUntil: Int64?
        public let connected: Bool
        public let isCurrent: Bool
        public let canRevoke: Bool
        public let alerts: [String]
    }
    public struct Activity: Codable, Sendable {
        public let at: Int64
        public let action: String
    }
}
