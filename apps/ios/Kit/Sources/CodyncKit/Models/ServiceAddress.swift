import Foundation

/// The address of a service the person runs themselves. A phone can't open one that answers on the
/// computer's own loopback: `127.0.0.1` there is the phone itself.
public enum ServiceAddress {
    /// Whether the address is this device's own loopback rather than the network.
    public static func isLoopback(_ address: String?) -> Bool {
        guard let host = address.flatMap({ URL(string: $0)?.host?.lowercased() }) else { return false }
        return host == "127.0.0.1" || host == "localhost" || host == "::1" || host == "[::1]"
    }

    /// The address without its scheme or path, as `host[:port]`, short enough for a row.
    public static func displayHost(_ address: String?) -> String? {
        guard let url = address.flatMap({ URL(string: $0) }), let host = url.host else { return nil }
        // An IPv6 host keeps its brackets so the port stays apart from the address; some
        // Foundation versions already hand it with them.
        let shown = host.contains(":") && !host.hasPrefix("[") ? "[\(host)]" : host
        return url.port.map { "\(shown):\($0)" } ?? shown
    }
}
