import Foundation

public struct PrivacyDataMap: Codable, Sendable {
    public let policyUrl: String
    public let entries: [Entry]
    public struct Entry: Codable, Sendable, Identifiable {
        public let id: String
        public let title: String
        public let location: String
        public let retention: String
        public let egress: String
        public let manageUrl: String
    }
}
