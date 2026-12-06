import Testing
@testable import CodyncKit

@Test func aServiceOnThisComputersLoopbackIsNotOpenedFromAPhone() {
    #expect(ServiceAddress.isLoopback("http://127.0.0.1:20128/"))
    #expect(ServiceAddress.isLoopback("http://localhost:8384"))
    #expect(ServiceAddress.isLoopback("http://[::1]:8080/"))
    #expect(!ServiceAddress.isLoopback("http://192.168.1.10:8080/"))
    #expect(!ServiceAddress.isLoopback("https://git.example.com"))
    #expect(!ServiceAddress.isLoopback(nil))
    #expect(!ServiceAddress.isLoopback("not an address"))
}

@Test func aServiceAddressShowsItsHostAndPortCompactly() {
    #expect(ServiceAddress.displayHost("http://127.0.0.1:20128/") == "127.0.0.1:20128")
    #expect(ServiceAddress.displayHost("https://git.example.com/gitea") == "git.example.com")
    #expect(ServiceAddress.displayHost("http://192.168.1.10:8080/") == "192.168.1.10:8080")
    #expect(ServiceAddress.displayHost("http://[::1]:8080/") == "[::1]:8080")
    #expect(ServiceAddress.displayHost(nil) == nil)
    #expect(ServiceAddress.displayHost("not an address") == nil)
}
