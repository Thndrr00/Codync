import CodyncKit

extension BotStore {
    public func securityCenter() async throws -> SecurityCenter {
        try await ready().call("securityCenter")
    }
    public func revokeSecurityDevice(_ key: String) async throws {
        struct Request: Encodable { let key: String }
        let _: Empty = try await ready().call("revokeSecurityDevice", Request(key: key))
    }
}
