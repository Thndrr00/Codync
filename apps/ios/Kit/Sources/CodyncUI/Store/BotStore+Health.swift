import CodyncKit
import Foundation

extension BotStore {
    /// The installed connectors' health (`connectorHealth`); nil from an older host.
    public func loadConnectorHealth() async -> ConnectorHealthOverview? {
        guard let client else { return nil }
        return try? await client.connectorHealth()
    }

    public func testConnector(_ id: String) async throws -> ConnectorTestAnswer {
        try await ready().testConnector(id)
    }

    public func setConnectorEnabled(_ id: String, enabled: Bool) async throws -> ConnectorHealthOverview {
        try await ready().setConnectorEnabled(id, enabled: enabled)
    }

    public func reinstallConnector(_ id: String) async throws -> ConnectorTestAnswer {
        try await ready().reinstallConnector(id)
    }

    /// The vault's references (`credentialVault`); values stay on the computer.
    public func loadCredentialVault() async -> CredentialVault? {
        guard let client else { return nil }
        return try? await client.credentialVault()
    }

    public func rotateCredential(_ id: String, value: String? = nil) async throws -> CredentialVault {
        try await ready().rotateCredential(id, value: value)
    }

    public func testCredential(_ id: String) async throws -> CredentialTestAnswer {
        try await ready().testCredential(id)
    }

    public func credentialAudit() async throws -> CredentialAudit {
        try await ready().credentialAudit()
    }

    public func loadPluginReviewQueue() async -> PluginReviewQueue? {
        guard let client else { return nil }
        return try? await client.pluginReviewQueue()
    }

    public func pluginReview(id: String, version: String) async throws -> PluginReview {
        try await ready().pluginReview(id: id, version: version)
    }

    public func approvePluginReview(_ item: PluginReviewSummary) async throws {
        _ = try await ready().approvePlugin(id: item.id, version: item.version)
        await refreshPlugins()
    }

    public func revokePluginReview(_ item: PluginReviewSummary) async throws {
        _ = try await ready().revokePlugin(id: item.id, version: item.version)
        await refreshPlugins()
    }

    public func loadAcpAdapters() async -> AcpAdapterOverview? {
        guard let client else { return nil }
        return try? await client.acpAdapters()
    }

    /// Re-detects adapters and then reads the panel again.
    public func refreshAcpAdapters() async -> AcpAdapterOverview? {
        await refreshBackends()
        return await loadAcpAdapters()
    }
}
