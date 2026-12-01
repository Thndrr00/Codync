import Foundation

// The extension health center: connector health, credential references, the plugin review queue and
// the ACP adapters. Every call is additive; an older host answers unknown method and the client hides
// the section.

public extension HostClient {
    func connectorHealth() async throws -> ConnectorHealthOverview {
        try await call("connectorHealth", timeout: 30)
    }

    func testConnector(_ id: String) async throws -> ConnectorTestAnswer {
        struct Body: Encodable { var id: String }
        return try await call("connectorTest", Body(id: id), timeout: 120)
    }

    func setConnectorEnabled(_ id: String, enabled: Bool) async throws -> ConnectorHealthOverview {
        struct Body: Encodable { var id: String; var enabled: Bool }
        return try await call("setConnectorEnabled", Body(id: id, enabled: enabled), timeout: 60)
    }

    func reinstallConnector(_ id: String) async throws -> ConnectorTestAnswer {
        struct Body: Encodable { var id: String }
        struct Answer: Decodable { var reinstalled: Bool; var test: ConnectorTestAnswer }
        let answer: Answer = try await call("reinstallConnector", Body(id: id), timeout: 180)
        return answer.test
    }

    func credentialVault() async throws -> CredentialVault {
        try await call("credentialVault", timeout: 60)
    }

    func rotateCredential(_ id: String, value: String?) async throws -> CredentialVault {
        struct Body: Encodable { var id: String; var value: String? }
        return try await call("credentialRotate", Body(id: id, value: value), timeout: 120)
    }

    func testCredential(_ id: String) async throws -> CredentialTestAnswer {
        struct Body: Encodable { var id: String }
        return try await call("credentialTest", Body(id: id), timeout: 120)
    }

    func credentialAudit() async throws -> CredentialAudit {
        try await call("credentialAudit", timeout: 30)
    }

    func pluginReviewQueue() async throws -> PluginReviewQueue {
        try await call("pluginReviewQueue", timeout: 30)
    }

    func pluginReview(id: String, version: String) async throws -> PluginReview {
        struct Body: Encodable { var id: String; var version: String }
        return try await call("pluginReview", Body(id: id, version: version), timeout: 60)
    }

    func pluginDiff(id: String, from: String, to: String) async throws -> PluginReviewDiff {
        struct Body: Encodable { var id: String; var from: String; var to: String }
        return try await call("pluginDiff", Body(id: id, from: from, to: to), timeout: 60)
    }

    func acpAdapters() async throws -> AcpAdapterOverview {
        try await call("acpAdapters", timeout: 30)
    }
}
