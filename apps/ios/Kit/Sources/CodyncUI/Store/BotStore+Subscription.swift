import CodyncKit

extension BotStore {
    public func subscriptionStatus() async throws -> SubscriptionStatus {
        try await ready().call("subscriptionStatus")
    }

    /// Asks the configured provider to try creating the cloud computer again.
    public func retrySubscriptionProvisioning() async throws -> SubscriptionStatus {
        try await ready().call("retrySubscriptionProvisioning")
    }
}
