import Foundation
import Testing
@testable import CodyncKit

/// One row of the Services tab and of Extensions → Programs, decided by the host's answer alone, so
/// the phone shows the same thing as the desktop about what is reachable and what is not.

private let answer = Data(#"""
{"services":{
  "gitea":{"name":"Gitea","url":"https://git.example.com/","defaultUrl":null,"auth":"own","autoUpdate":true,
    "version":"1.22.0","latest":"1.23.0","checkedAt":1700000000000,"error":null,"updateAvailable":true},
  "omniroute":{"name":"OmniRoute","url":"http://127.0.0.1:20128/","defaultUrl":"http://127.0.0.1:20128/",
    "auth":"own","autoUpdate":true,"version":null,"latest":null,"checkedAt":null,"error":null,"updateAvailable":false},
  "penpot":{"name":"Penpot","url":null,"defaultUrl":null,"auth":"own","autoUpdate":true,
    "version":null,"latest":null,"checkedAt":null,"error":null,"updateAvailable":false}
}}
"""#.utf8)

@Test func theSummaryCountsOnlyWhatThePhoneCanActOn() throws {
    let catalog = try JSONDecoder().decode(ServiceCatalog.self, from: answer)
    let listed = catalog.services.filter { $0.url != nil || $0.defaultUrl != nil }
    // The unconfigured service is not a row at all.
    #expect(listed.map(\.name) == ["Gitea", "OmniRoute"])
    #expect(listed.filter(\.updateAvailable).count == 1)
    #expect(listed.filter { $0.error != nil }.count == 0)
}

@Test func aServiceOnTheComputersLoopbackIsMarkedAndNotOpened() throws {
    let catalog = try JSONDecoder().decode(ServiceCatalog.self, from: answer)
    let omniroute = try #require(catalog.services.first { $0.id == "omniroute" })
    #expect(ServiceAddress.isLoopback(omniroute.url))
    #expect(ServiceAddress.displayHost(omniroute.url) == "127.0.0.1:20128")
    let gitea = try #require(catalog.services.first { $0.id == "gitea" })
    #expect(!ServiceAddress.isLoopback(gitea.url))
}
