import Foundation

/// The address of a service the person runs themselves. A phone can't open one that answers on the
/// computer's own loopback: `127.0.0.1` there is the phone itself.
public enum ServiceAddress {
    /// Whether the address is this device's own loopback rather than the network.
    public static func isLoopback(_ address: String?) -> Bool {
        guard let host = address.flatMap({ URL(string: $0)?.host?.lowercased() }) else { return false }
        return host == "127.0.0.1" || host == "localhost" || host == "::1" || host == "[::1]"
    }
}
