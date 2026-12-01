import Foundation

public extension HostClient {
    /// The computer's local OmniRoute: installed, running and whether its saved key was accepted.
    func omnirouteStatus() async throws -> OmniRouteStatus {
        try await call("omnirouteStatus", timeout: 30)
    }

    /// Saves the gateway key in this computer's vault. Only the computer may do this.
    func setOmniRouteKey(_ key: String) async throws -> OmniRouteStatus {
        try await call("setOmniRouteKey", ["key": key], timeout: 30)
    }

    func clearOmniRouteKey() async throws -> OmniRouteStatus {
        try await call("clearOmniRouteKey", timeout: 30)
    }
}
