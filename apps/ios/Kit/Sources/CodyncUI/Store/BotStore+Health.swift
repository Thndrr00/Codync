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

    /// Tests every installed connector in turn; each is retried with backoff on the computer.
    public func testAllConnectors() async throws -> ConnectorTestAll {
        try await ready().testAllConnectors()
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

    /// The vault's references and what is expired or due soon, read together.
    public func loadCredentialVaultAndReminders() async -> (CredentialVault?, CredentialReminders?) {
        guard let client else { return (nil, nil) }
        async let vault = client.credentialVault()
        async let reminders = client.credentialReminders()
        return ((try? await vault), (try? await reminders))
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

    /// Sets or clears a credential's expiry; `nil` clears it.
    public func setCredentialExpiry(_ id: String, expiresAt: Int64?, note: String? = nil) async throws -> CredentialVault {
        try await ready().setCredentialExpiry(id, expiresAt: expiresAt, note: note)
    }

    /// The credentials expired or expiring soon.
    public func credentialReminders() async -> CredentialReminders? {
        guard let client else { return nil }
        return try? await client.credentialReminders()
    }

    /// One file from two versions, for a side-by-side comparison.
    public func pluginFilePair(id: String, path: String, from: String?, to: String) async throws -> PluginFilePair {
        try await ready().pluginFilePair(id: id, path: path, from: from, to: to)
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

    /// Re-detects the CLIs and fetches the ACP registry, then reads the panel again.
    public func refreshAcpAdapters() async -> AcpAdapterOverview? {
        guard let client else { return nil }
        return try? await client.acpAdapters(refresh: true)
    }
}
