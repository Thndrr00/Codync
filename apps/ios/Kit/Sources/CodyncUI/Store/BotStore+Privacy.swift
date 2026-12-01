import CodyncKit

extension BotStore {
    public func privacyDataMap() async throws -> PrivacyDataMap {
        try await ready().call("privacyDataMap")
    }
}
